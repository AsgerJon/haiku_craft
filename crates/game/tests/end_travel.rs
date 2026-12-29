//! A trip through an End Portal and back (Spec 1.3.6, R392): a ring of
//! twelve eyed frames lights its opening, which carries the player to the
//! End's arrival platform, and an End Portal there returns them to the
//! Overworld at its spawn point.
//!
//! While the dragon lives it leads to her stage instead, high over the
//! harbour (docs/dragon_design.md, 4.4; R644). The tests of the platform run
//! in a world in which the way of old is the only one left.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::{BlockKind, Content};
use haiku_core::{
  BlockPos, ChunkRect, DimensionId, DimensionType, DragonAct, Vec3,
};
use haiku_game::{CreateWorldOptions, Game, GameConfig, Session};
use haiku_player::PlayerInput;
use haiku_player::world_spawn_spot;
use haiku_world::{ChunkStatus, SetBlockFlags};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How long a wait for the game may take, in seconds.
const WAIT_SECS: u64 = 300;

/// The render distance of the test world, in chunks, kept small so that
/// the terrain loads quickly.
const TEST_RENDER_DISTANCE: u32 = 2;

/// The twelve frames of a ring as offsets from its centre: the cells of a
/// 5 by 5 square without its corners (Spec 1.3.6 (L163); APPROX, R392).
const RING: [(i32, i32); 12] = [
  (-2, -1),
  (-2, 0),
  (-2, 1),
  (2, -1),
  (2, 0),
  (2, 1),
  (-1, -2),
  (0, -2),
  (1, -2),
  (-1, 2),
  (0, 2),
  (1, 2),
];

/// How close a position must be to an exact one, in blocks.
const NEAR: f64 = 0.01;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_end_{tag}_{}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("the old scratch dir can be removed");
  }
  fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

fn open(tag: &str) -> Game {
  let config = GameConfig::in_game_dir(scratch(tag), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  game.settings.render_distance = TEST_RENDER_DISTANCE;
  game.settings.simulation_distance = TEST_RENDER_DISTANCE;
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  game.create_world(options).expect("world created");
  game
}

/// Ticks the game until `done` holds for the open session, or the time
/// limit passes.
fn wait_until(game: &mut Game, what: &str, done: impl Fn(&Session) -> bool) {
  let started = Instant::now();
  while !game.session().is_some_and(&done) {
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "gave up waiting for {what}"
    );
    game.tick().expect("the game ticks");
    thread::sleep(Duration::from_millis(2));
  }
}

/// Writes `kind` at `pos`, which is loaded.
fn put(session: &mut Session, pos: BlockPos, kind: BlockKind) {
  let s = session.world.content().blocks.default_state(kind);
  session
    .world
    .set_block(pos, s, SetBlockFlags::DEFAULT)
    .expect("the cell is loaded");
}

/// The kind of the block at `pos`, or None when its chunk is not loaded.
fn kind_at(session: &Session, pos: BlockPos) -> Option<BlockKind> {
  let content = session.world.content();
  session.world.block(pos).map(|s| content.blocks.kind_of(s))
}

/// Puts the player at `feet`, at rest.
fn place(session: &mut Session, feet: Vec3) {
  let body = &mut session.player.body;
  body.pos = feet;
  body.prev_pos = feet;
  body.velocity = Vec3::ZERO;
}

/// The block position of the ring cell `(dx, dz)` from `c`, on its floor
/// plane.
fn ring_cell(c: BlockPos, dx: i32, dz: i32) -> BlockPos {
  BlockPos::new(c.x + dx, c.y, c.z + dz)
}

/// Writes an empty ring of twelve frames around `c`, then puts an eye in
/// each frame. Returns whether the opening inside the ring lit.
fn light_ring(session: &mut Session, c: BlockPos) -> bool {
  for &(dx, dz) in &RING {
    put(session, ring_cell(c, dx, dz), BlockKind::EndPortalFrame);
  }
  for dz in -1..=1 {
    for dx in -1..=1 {
      put(session, ring_cell(c, dx, dz), BlockKind::Air);
    }
  }
  for &(dx, dz) in &RING {
    let frame = ring_cell(c, dx, dz);
    assert!(session.world.place_eye(frame), "{frame:?} takes an eye");
  }
  kind_at(session, c) == Some(BlockKind::EndPortal)
}

/// Whether two positions are within `NEAR` blocks of each other.
fn near(a: Vec3, b: Vec3) -> bool {
  (a.x - b.x).abs() < NEAR
    && (a.y - b.y).abs() < NEAR
    && (a.z - b.z).abs() < NEAR
}

/// Whether two feet stand over the same column, and their heights differ
/// by less than a block.
fn near_column(a: Vec3, b: Vec3) -> bool {
  (a.x - b.x).abs() < NEAR
    && (a.z - b.z).abs() < NEAR
    && (a.y - b.y).abs() < 1.0
}

/// Ends the story of the dragon in a world whose player had been in the End
/// before it, and whose harbour had no room for a gate. There an End Portal
/// leads to the platform of old (docs/dragon_design.md, 9.1; R644).
fn end_her_story(session: &mut Session) {
  let story = &mut session.level.dragon;
  story.act = DragonAct::Gone;
  story.old_way = Some(true);
  story.town.gates = [4, 4];
}

/// Steps the player into the End over the platform of old, and waits until
/// he stands on it.
fn travel_into_the_end(game: &mut Game) {
  wait_until(game, "the spawn to load", |s| s.spawn_ready());
  end_her_story(game.session_mut().expect("world"));
  step_into_a_ring(game);
  wait_until(game, "the arrival in the End", |s| {
    s.dimension() == DimensionId::End && !s.arriving() && s.spawn_ready()
  });
}

/// Lights a ring near the player, whose land is loaded, and steps him into
/// its opening.
fn step_into_a_ring(game: &mut Game) {
  let session = game.session_mut().expect("world");
  let feet = BlockPos::containing(session.player.body.pos);
  let c = BlockPos::new(feet.x + 2, feet.y, feet.z + 2);
  assert!(light_ring(session, c), "the twelfth eye lights the opening");
  let inside = Vec3::new(
    f64::from(c.x) + 0.5,
    f64::from(c.y),
    f64::from(c.z) + 0.5,
  );
  place(session, inside);
}

/// Steps the player into the End of a new world, and waits until he stands
/// on the stage of the dragon and no loading screen hides it.
fn travel_onto_the_stage(game: &mut Game) {
  wait_until(game, "the spawn to load", |s| s.spawn_ready());
  step_into_a_ring(game);
  wait_until(game, "the arrival on the stage", |s| {
    s.dimension() == DimensionId::End && !s.arriving() && s.spawn_ready()
  });
  // The loading screen goes, behind which no clock of the story runs.
  for _ in 0..5 {
    game.tick().expect("the game ticks");
  }
  let session = game.session_mut().expect("world");
  session.world.rules.spawn_mobs = false;
}

/// Whether the nine chunks round the one of `at` are ready.
fn land_is_there(session: &Session, at: BlockPos) -> bool {
  ChunkRect::around(at.chunk(), 1).positions().all(|pos| {
    let chunk = session.world.chunk(pos);
    chunk.is_some_and(|chunk| chunk.status == ChunkStatus::Full)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r392_an_end_portal_trip_lands_on_the_arrival_platform() {
  let mut game = open("into_end");
  travel_into_the_end(&mut game);
  let session = game.session().expect("world");
  assert_eq!(session.world.dimension, DimensionType::END);
  let arrival = Vec3::new(100.5, 50.0, 0.5);
  assert!(near(session.player.body.pos, arrival), "the End arrival point");
  let floor = kind_at(session, BlockPos::new(100, 49, 0));
  assert_eq!(floor, Some(BlockKind::Obsidian), "the platform floor");
}

#[test]
fn r392_an_end_portal_in_the_end_returns_the_player_to_the_overworld() {
  let mut game = open("back");
  travel_into_the_end(&mut game);
  {
    let session = game.session_mut().expect("world");
    put(session, BlockPos::new(100, 50, 2), BlockKind::EndPortal);
    place(session, Vec3::new(100.5, 50.0, 2.5));
  }
  // The arrival's cooldown holds the player while they stand in a portal,
  // so they step out, wait it down, and step back in.
  {
    let session = game.session_mut().expect("world");
    place(session, Vec3::new(100.5, 50.0, -1.5));
  }
  for _ in 0..15 {
    game.tick().expect("the game ticks");
  }
  {
    let session = game.session_mut().expect("world");
    place(session, Vec3::new(100.5, 50.0, 2.5));
  }
  wait_until(&mut game, "the return to the Overworld", |s| {
    s.dimension() == DimensionId::Overworld
      && !s.arriving()
      && s.spawn_ready()
  });
  let session = game.session().expect("world");
  assert_eq!(session.world.dimension, DimensionType::OVERWORLD);
  // R572: he lands on the safe spot nearest the world spawn point, as
  // after a death, since something may stand in the spawn cell itself.
  let feet = world_spawn_spot(&session.world).expect("a spot is near");
  assert!(
    near_column(session.player.body.pos, feet),
    "the player lands at the world spawn point"
  );
}

#[test]
fn r549_after_a_real_trip_the_player_walks_to_the_exit_and_leaves() {
  let mut game = open("causeway");
  travel_into_the_end(&mut game);
  // The session is ticked with its own input, the forward key alone at
  // a yaw that faces west, so that the walk does not depend on the keys
  // of the game. No creature may stand in the way.
  game.session_mut().expect("world").world.rules.spawn_mobs = false;
  let west = PlayerInput {
    forward: 1.0,
    yaw: 90.0,
    ..PlayerInput::default()
  };
  let started = Instant::now();
  let mut ticks = 0_u32;
  loop {
    let session = game.session_mut().expect("world");
    session.tick(&west).expect("the session ticks");
    ticks += 1;
    if session.dimension() != DimensionId::End {
      break;
    }
    let at = session.player.body.pos;
    assert!(at.y > 49.5, "he fell at {at:?} after {ticks} ticks");
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "the walk stalled at {at:?}"
    );
    thread::sleep(Duration::from_millis(2));
  }
  assert!(ticks > 300, "100 cells are not walked in {ticks} ticks");
  wait_until(&mut game, "the landing in the Overworld", |s| {
    s.dimension() == DimensionId::Overworld
      && !s.arriving()
      && s.spawn_ready()
  });
}

#[test]
fn r644_an_end_portal_leads_to_the_stage_and_the_first_step_is_a_drop() {
  let mut game = open("onto_the_stage");
  travel_onto_the_stage(&mut game);
  let session = game.session_mut().expect("world");
  let arrival = session.generator.stage_plan().arrival();
  let feet = arrival.center() - Vec3::new(0.0, 0.5, 0.0);
  assert!(near(session.player.body.pos, feet), "on the stump");
  let floor = kind_at(session, arrival.add(0, -1, 0));
  assert_eq!(floor, Some(BlockKind::Obsidian));
  assert_eq!(session.level.dragon.act, DragonAct::Unmet, "it is quiet");
  // He steps off it to the north, falls eight blocks, and is not hurt.
  let full = session.player.health;
  place(session, feet - Vec3::new(0.0, 0.0, 6.0));
  for _ in 0..60 {
    session.tick(&PlayerInput::default()).expect("the session ticks");
  }
  let at = session.player.body.pos;
  assert!((at.y - 200.0).abs() < NEAR, "on the ground, at {at:?}");
  assert_eq!(session.player.health, full);
  assert_eq!(session.level.dragon.act, DragonAct::Coming, "she comes");
}

#[test]
fn r644_when_she_is_gone_he_falls_from_the_stage_to_the_harbour() {
  let mut game = open("down_to_the_harbour");
  travel_onto_the_stage(&mut game);
  let session = game.session_mut().expect("world");
  let cloth = session.generator.harbour_town().cloth();
  let middle = session.generator.stage_plan().middle();
  // The cloth lies under the stage, whose land is kept loaded in every act.
  wait_until(&mut game, "the land of the cloth", |s| {
    land_is_there(s, cloth)
  });
  let session = game.session_mut().expect("world");
  let full = session.player.health;
  session.level.dragon.act = DragonAct::Falling;
  session.level.dragon.clock = 0;
  let started = Instant::now();
  let mut top = session.player.body.pos.y;
  loop {
    session.tick(&PlayerInput::default()).expect("the session ticks");
    let body = &session.player.body;
    top = top.max(body.pos.y);
    if body.on_ground && body.pos.y < 100.0 {
      break;
    }
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "he never comes down: he is at {:?}",
      body.pos
    );
    // He hangs in the air while the land under him is not there.
    thread::sleep(Duration::from_millis(1));
  }
  assert!(top > 250.0, "she has thrown him up, to {top}");
  let feet = cloth.center() - Vec3::new(0.0, 0.5, 0.0);
  let away = session.player.body.pos - feet;
  assert!(away.horizontal_length() < 4.0, "{away:?} from the cloth");
  assert!(away.y.abs() < NEAR, "{away:?} from the cloth");
  assert_eq!(session.player.health, full);
  for _ in 0..3 {
    session.tick(&PlayerInput::default()).expect("the session ticks");
  }
  assert_eq!(session.level.dragon.act, DragonAct::Gone);
  assert_eq!(session.dimension(), DimensionId::End);
  let island = kind_at(session, middle.add(0, -1, 0));
  assert!(
    matches!(island, None | Some(BlockKind::Air)),
    "{island:?} hangs in the sky"
  );
}
