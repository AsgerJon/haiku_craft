//! Test helpers: a session on a generated stronghold or aboard an End
//! ship, a player placed where a test needs him, and the waits (R534,
//! R605). Compiled for tests only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_core::{BlockPos, DimensionId, Direction, Rng, Vec3};
use haiku_gen::{
  GreatShip, PlanBox, PlanPart, StrongholdPlan, StrongholdSite,
};
use haiku_mobs::EntityKind;
use haiku_player::{GameMode, PlayerInput};
use haiku_save::{LevelData, SaveLayout, StrongholdRecord, WorldSave};
use haiku_world::{Clock, Difficulty, GameRules, Weather, WorldType};

use super::{block_feet, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of the test worlds. The stronghold nearest to the origin is
/// the one the tests use.
pub(super) const SEED: i64 = 5;

/// The longest a wait for the terrain may take, in seconds. Generation
/// of the chunks round a stronghold runs on worker threads.
const WAIT_SECS: u64 = 600;

/// The distance, in chunks, of the render and the simulation of a test
/// session. The ring of `Full` chunks round the player is this wide.
const DISTANCE: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A new folder for a test world, emptied first.
pub(super) fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_fights_{tag}_{}", std::process::id()));
  if dir.exists() {
    std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
  }
  std::fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

/// The level of a new test world, with commands allowed.
fn level() -> LevelData {
  LevelData {
    world_name: "fights".to_owned(),
    seed: SEED,
    game_time: 0,
    clock: Clock::new(),
    weather: Weather::new(&mut Rng::new(1)),
    spawn: BlockPos::new(0, 64, 0),
    spawn_angle: 0.0,
    default_game_mode: GameMode::Survival,
    difficulty: Difficulty::Normal,
    difficulty_locked: false,
    commands_allowed: true,
    rules: GameRules::new(),
    last_played_ms: 0,
    created_ms: None,
    version_history: Vec::new(),
    dimension: DimensionId::Overworld,
    portals: Vec::new(),
    strongholds: StrongholdRecord::new(),
    end: haiku_save::EndRecord::default(),
    dream: haiku_save::DreamRecord::default(),
    world_type: WorldType::Normal,
    dragon: haiku_core::DragonRecord::default(),
  }
}

/// Sets the distances of a session to those of the tests.
fn narrow(session: &mut Session) {
  session.render_distance = DISTANCE;
  session.simulation_distance = DISTANCE;
}

/// A session on a new world kept under `dir`.
pub(super) fn open(dir: &Path) -> Session {
  open_type(dir, WorldType::Normal)
}

/// A session on a new world of `world_type` kept under `dir` (R665).
pub(super) fn open_type(dir: &Path, world_type: WorldType) -> Session {
  let c = Content::get();
  let level = LevelData {
    world_type,
    ..level()
  };
  let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
  let save = WorldSave::create(&layout, "world", &level, c)
    .expect("the world folder is new");
  let audio = Rc::new(Audio::silent());
  let mut session =
    Session::create(save, level, c, 1, audio).expect("the session opens");
  narrow(&mut session);
  session
}

/// A session on the world that `open` made and `Session::close` saved.
pub(super) fn reopen(dir: &Path) -> Session {
  let c = Content::get();
  let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
  let (save, level, _) =
    WorldSave::open(&layout, "world", c).expect("the world opens");
  let audio = Rc::new(Audio::silent());
  let mut session =
    Session::create(save, level, c, 1, audio).expect("the session opens");
  narrow(&mut session);
  session
}

/// Puts the player's feet at `feet`, still, with no fall behind him.
pub(super) fn stand(session: &mut Session, feet: Vec3) {
  let body = &mut session.player.body;
  body.pos = feet;
  body.prev_pos = feet;
  body.velocity = Vec3::ZERO;
  body.fall_distance = 0.0;
}

/// The middle of a box at its feet level, as a point.
pub(super) fn middle(b: &PlanBox) -> Vec3 {
  let y = if b.feet > 0 { b.feet } else { b.area.lo[1] };
  Vec3::new(
    f64::from(b.area.lo[0] + b.area.hi[0]) / 2.0 + 0.5,
    f64::from(y.clamp(b.area.lo[1], b.area.hi[1])),
    f64::from(b.area.lo[2] + b.area.hi[2]) / 2.0 + 0.5,
  )
}

/// Ticks the session `n` times with no input.
pub(super) fn run(session: &mut Session, n: u32) {
  for _ in 0..n {
    session.tick(&PlayerInput::default()).expect("ticks");
  }
}

/// Ticks the session until `done` holds, or fails after `WAIT_SECS`.
/// The player is held at `hold` meanwhile, when given, so that he does
/// not fall through ground that is not loaded yet.
pub(super) fn run_until(
  session: &mut Session,
  what: &str,
  hold: Option<Vec3>,
  done: impl Fn(&Session) -> bool,
) {
  let started = Instant::now();
  while !done(session) {
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "gave up waiting for {what}"
    );
    if let Some(feet) = hold {
      stand(session, feet);
      // Ground that is not loaded is solid, and a player held in it
      // would suffocate before the chunks come.
      session.player.health = session.player.max_health();
    }
    session.tick(&PlayerInput::default()).expect("ticks");
    thread::sleep(Duration::from_millis(1));
  }
}

/// Ticks the session `n` times with no input and returns the chat lines
/// (R618).
pub(super) fn told_in(session: &mut Session, n: u32) -> Vec<String> {
  let mut lines = Vec::new();
  for _ in 0..n {
    lines.extend(session.tick(&PlayerInput::default()).expect("ticks"));
  }
  lines
}

/// Ticks the session until `done` holds, as `run_until` does, and returns
/// the chat lines (R618).
pub(super) fn told_until(
  session: &mut Session,
  what: &str,
  done: impl Fn(&Session) -> bool,
) -> Vec<String> {
  let started = Instant::now();
  let mut lines = Vec::new();
  while !done(session) {
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "gave up waiting for {what}"
    );
    lines.extend(told_in(session, 1));
    thread::sleep(Duration::from_millis(1));
  }
  lines
}

/// Places the player at `feet` and waits until the chunks round him are
/// `Full`, then ticks twice so that the watch, the block pass and the
/// fight have seen the place.
pub(super) fn go(session: &mut Session, feet: Vec3) {
  wait_ring(session, feet);
  run(session, 2);
}

/// Holds the player at `feet` until the chunks round him are `Full`, or for
/// a place aboard an End ship until all of her chunks are (R605). A
/// spectator starts no fight and suffocates in nothing, so the wait for
/// the chunks cannot be a fight; the game mode is put back after.
pub(super) fn wait_ring(session: &mut Session, feet: Vec3) {
  stand(session, feet);
  let centre = BlockPos::containing(feet).chunk();
  let docked = session.in_docks();
  let mode = session.player.game_mode;
  session.player.set_game_mode(GameMode::Spectator);
  run_until(session, "the chunks round the player", Some(feet), |s| {
    if docked {
      docks_full(s)
    } else {
      s.ring_full(centre, DISTANCE as i32)
    }
  });
  session.player.set_game_mode(mode);
  stand(session, feet);
}

/// Whether a ship is in range and the docks of all in range are `Full` as
/// far as they tick (R605).
pub(super) fn docks_full(session: &Session) -> bool {
  let mut docks = session.ticking_docks().peekable();
  docks.peek().is_some()
    && docks.all(|rect| rect.positions().all(|pos| session.is_full(pos)))
}

/// Whether the docks in range are `Full` as far as they tick, and so is
/// the land round the place where the player is seen (R605).
pub(super) fn settled(session: &Session) -> bool {
  docks_full(session)
    && session.ring_full(session.land_chunk(), DISTANCE as i32)
}

/// A session in the End without creatures, on a new world under `dir`, and
/// the ship nearest to the origin. The level knows that her site is free,
/// and the player stands in the cell `plan` of her plan. Her docks and the
/// land round the place where he is seen are there (R605).
pub(super) fn aboard(dir: &Path, plan: [i32; 3]) -> (Session, GreatShip) {
  let mut session = open(dir);
  session
    .switch_dimension(DimensionId::End)
    .expect("the End opens");
  session.world.rules.spawn_mobs = false;
  let ship = session
    .generator
    .great_ship_nearest(0, 0, &[])
    .expect("a ship within reach");
  session.level.end.sites.push((ship.id(), true));
  let feet = block_feet(ship.dock_cell(plan));
  let what = "her docks and the land round her";
  run_until(&mut session, what, Some(feet), settled);
  stand(&mut session, feet);
  (session, ship)
}

/// The step of one block toward `side`, as a vector.
pub(super) fn step_to(side: Direction) -> Vec3 {
  let (x, y, z) = side.offset();
  Vec3::new(f64::from(x), f64::from(y), f64::from(z))
}

/// The point of the docks that lies at `plan` in the plan of `ship`, where
/// the cell (x, y, z) reaches from its own numbers to the next ones. So
/// the third number is the distance from her rail: -6 is the end of the
/// gangway (R605).
pub(super) fn dock_point(ship: &GreatShip, plan: [f64; 3]) -> Vec3 {
  let [x, y, z] = plan.map(|v| v - 0.5);
  ship.dock_cell([0, 0, 0]).center()
    + step_to(ship.heading()) * x
    + Vec3::new(0.0, y, 0.0)
    + step_to(ship.heading().rotate_cw()) * z
}

/// The stronghold nearest to the origin and its plan.
pub(super) fn site_of(
  session: &Session,
) -> (StrongholdSite, Arc<StrongholdPlan>) {
  let site = session.generator.stronghold_site_nearest(0, 0);
  let plan = session.generator.stronghold_plan(&site);
  (site, plan)
}

/// The box of the part `part` of `level`.
///
/// # Panics
///
/// When the plan has no such box.
pub(super) fn room(
  plan: &StrongholdPlan,
  part: PlanPart,
  level: u8,
) -> PlanBox {
  *plan
    .boxes_of(part)
    .find(|b| b.level == level)
    .unwrap_or_else(|| panic!("no {part:?} on level {level}"))
}

/// The plan part of the arena `arena`.
pub(super) fn arena_part(arena: u8) -> PlanPart {
  [PlanPart::FirstRank, PlanPart::SecondRank, PlanPart::Champion]
    [usize::from(arena)]
}

/// The number of living defenders in the session.
pub(super) fn living(session: &Session) -> usize {
  session
    .entities
    .defenders()
    .iter()
    .filter(|(_, _, alive)| *alive)
    .count()
}

/// Kills every living defender, as a blow would: health to 0.
pub(super) fn kill_defenders(session: &mut Session) -> usize {
  let ids: Vec<_> = session
    .entities
    .defenders()
    .into_iter()
    .filter(|(_, _, alive)| *alive)
    .map(|(id, _, _)| id)
    .collect();
  for id in &ids {
    let entity = session.entities.get_mut(*id).expect("alive");
    match &mut entity.kind {
      EntityKind::Mob(mob) => mob.health = 0.0,
      _ => panic!("a defender is a mob"),
    }
  }
  ids.len()
}

/// The cells of `cells` that lie in a `Full` chunk, the only ones the
/// block pass writes.
pub(super) fn full_cells(
  session: &Session,
  cells: &[BlockPos],
) -> Vec<BlockPos> {
  cells
    .iter()
    .copied()
    .filter(|c| {
      session
        .world
        .chunk(c.chunk())
        .is_some_and(|ch| ch.status == haiku_world::ChunkStatus::Full)
    })
    .collect()
}

/// Whether the cell holds the block of `kind`.
pub(super) fn is_kind(
  session: &Session,
  cell: BlockPos,
  kind: haiku_content::BlockKind,
) -> bool {
  let state = session.world.block(cell).expect("the chunk is loaded");
  session.world.content().blocks.kind_of(state) == kind
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
