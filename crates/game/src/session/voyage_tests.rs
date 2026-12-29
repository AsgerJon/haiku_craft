//! The voyage of an End ship as whole stories, each with the tick of the
//! session (docs/end_ship_design.md, 4 and 9, unit 6; R605): a save under
//! way at every stage, the awakening, the letting go, who falls off and who
//! comes aboard, land that is late, the quay, and the way home. What needs
//! no tick is tested in `sailing.rs` and `fleet.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::Path;

use haiku_content::{
  ArmorPiece, BlockKind, BlockStateId, Content, FoodKind, ItemKind, MobKind,
  PropertyKey, RockKind, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionId, DimensionType, Drift, EntityId, Vec3,
  DOCKS_SHIFT,
};
use haiku_gen::{GreatShip, ShipPlan};
use haiku_items::{
  BlockEntity, BookId, CompassReading, CompassTarget, Hand, ItemStack,
  MenuKind, WingLoom, LOOM_TICKS,
};
use haiku_mobs::{EntityKind, MobBrain, SpawnReason};
use haiku_player::PlayerInput;
use haiku_save::{Voyage, VoyageStage, CLOCK_PER_TICK, WAKING_TICKS};
use haiku_world::SetBlockFlags;

use super::ship_cmd::yaw_to;
use super::stronghold_fixture::{
  aboard, dock_point, docks_full, reopen, run, run_until, scratch, settled,
  stand, step_to, wait_ring,
};
use super::{block_centre, block_feet, Session};
use crate::command::Command;
use crate::debug_overlay::DebugOverlay;
use crate::land_order::square;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of the eyes over the feet of a player who stands, in blocks
/// (L3932).
const EYE: f64 = 1.62;

/// The render distance of the tests at full speed, in chunks. With that of
/// the fixture the land ahead comes only just in time.
const WIDE_VIEW: u32 = 6;

/// A command that takes the player out of the range of every ship of the
/// tests.
const FAR_AWAY: &str = "tp 0 100 -200000";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Runs the command `line` and returns its answer.
///
/// # Panics
///
/// When the command fails.
fn command(session: &mut Session, line: &str) -> Vec<String> {
  Command::parse(line, Content::get())
    .unwrap_or_else(|e| panic!("{line}: {e}"))
    .execute(session)
    .unwrap_or_else(|e| panic!("{line}: {e}"))
    .lines
}

/// The voyage under way.
///
/// # Panics
///
/// When every ship lies at her pier.
fn voyage(session: &Session) -> Voyage {
  session.level.end.voyage.expect("a ship is away")
}

/// Makes the voyage that of `ship` at `clock` of `stage`, with her drift.
fn set_voyage(
  session: &mut Session,
  ship: &GreatShip,
  stage: VoyageStage,
  clock: u32,
) {
  session.level.end.voyage = Some(Voyage {
    ship: ship.id(),
    stage,
    clock,
  });
  session.fleet.settle(&session.level.end);
}

/// Puts every ship back to her pier.
fn moor_all(session: &mut Session) {
  session.level.end.voyage = None;
  session.fleet.settle(&session.level.end);
}

/// Puts `ship`, which the player is aboard, `ticks` ticks on her way, and
/// holds her there until the land round her is there.
fn sail(session: &mut Session, ship: &GreatShip, ticks: u32) {
  assert_eq!(session.aboard(), Some(ship.id()), "he is aboard");
  let feet = session.player.body.pos;
  command(session, &format!("ship sail {ticks}"));
  session.curtain = true;
  run_until(session, "the land on her way", Some(feet), settled);
  session.curtain = false;
  stand(session, feet);
}

/// Lets `ship` sail from the middle of her way until she makes full speed,
/// with a wide view, and returns the ticks of the whole way.
fn at_full_speed(session: &mut Session, ship: &GreatShip) -> u32 {
  let whole = session.generator.ship_route(ship).ticks();
  session.render_distance = WIDE_VIEW;
  sail(session, ship, whole / 2);
  full_pace(session);
  whole
}

/// Runs `session` until the ship under way makes full pace.
fn full_pace(session: &mut Session) {
  run_until(session, "her full pace", None, |s| {
    s.fleet.pace == CLOCK_PER_TICK
  });
}

/// Puts a loom with the fruit of one pair into its cell aboard `ship`.
fn feed(session: &mut Session, ship: &GreatShip) {
  let fruit = ItemKind::Food(FoodKind::ChorusFruit);
  let loom = WingLoom {
    fruit: Some(ItemStack::of(fruit, 32, Content::get())),
    ..WingLoom::new()
  };
  let entity = BlockEntity::WingLoom(Box::new(loom));
  let at = ship.dock_cell(ShipPlan::LOOM);
  session.block_entities.insert(at, entity);
}

/// The loom of `ship`.
///
/// # Panics
///
/// When its chunk is not loaded, or when nobody has used it.
fn loom_of<'a>(session: &'a Session, ship: &GreatShip) -> &'a WingLoom {
  let at = ship.dock_cell(ShipPlan::LOOM);
  match session.block_entities.get(at) {
    Some(BlockEntity::WingLoom(loom)) => loom,
    other => panic!("no loom at {at:?}, but {other:?}"),
  }
}

/// Drops one Stick at rest at `at`.
fn drop_stick(session: &mut Session, at: Vec3) -> EntityId {
  let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
  session.entities.throw_item(stick, at, Vec3::ZERO, None)
}

/// The feet of every Stick that lies in the loaded world.
fn sticks(session: &Session) -> Vec<Vec3> {
  let c = Content::get();
  let ids = session.entities.ids().into_iter();
  ids
    .filter_map(|id| {
      let entity = session.entities.get(id)?;
      let EntityKind::Item(item) = &entity.kind else {
        return None;
      };
      let is_stick = item.stack.def(c).kind == ItemKind::Stick;
      is_stick.then_some(entity.body.pos)
    })
    .collect()
}

/// The cells of `ship` that hold a block of the plan, and how many of them
/// hold any block now.
fn cells_of(session: &Session, ship: &GreatShip) -> (usize, usize) {
  let c = Content::get();
  let (mut planned, mut there) = (0, 0);
  for pos in ship.chunks().positions() {
    for (at, state, _) in ship.cells_in(pos, c) {
      if state == BlockStateId::AIR {
        continue;
      }
      planned += 1;
      let now = session.world.block(at);
      there += usize::from(now.is_some_and(|s| s != BlockStateId::AIR));
    }
  }
  (planned, there)
}

/// The block entities aboard `ship`.
fn stores_of(session: &Session, ship: &GreatShip) -> usize {
  let positions = session.block_entities.positions().into_iter();
  positions.filter(|at| ship.hull().contains(*at)).count()
}

/// The distance of the dock point `at` from the rail of `ship`, below 0 on
/// the gangway: the third number of `dock_point`.
fn row_of(ship: &GreatShip, at: Vec3) -> f64 {
  let from = at - dock_point(ship, [0.0, 0.0, 0.0]);
  from.dot(step_to(ship.heading().rotate_cw()))
}

/// The look from `eye` to `target`: yaw and pitch, in degrees.
fn look_at(eye: Vec3, target: Vec3) -> (f32, f32) {
  let way = target - eye;
  let yaw = (-way.x).atan2(way.z).to_degrees() as f32;
  let pitch = (-way.y).atan2(way.horizontal_length()).to_degrees() as f32;
  (yaw, pitch)
}

/// Sets the player down at `feet`, has him look at `target` for a tick, and
/// presses the use button in the next one.
fn press(session: &mut Session, feet: Vec3, target: Vec3) {
  stand(session, feet);
  let eye = feet + Vec3::new(0.0, EYE, 0.0);
  let (yaw, pitch) = look_at(eye, target);
  let look = PlayerInput {
    yaw,
    pitch,
    ..PlayerInput::default()
  };
  session.tick(&look).expect("ticks");
  let used = PlayerInput {
    use_item: true,
    use_held: true,
    ..look
  };
  session.tick(&used).expect("ticks");
}

/// Copies the folder `from` with all that is in it into the folder `to`.
pub(super) fn copy_folder(from: &Path, to: &Path) {
  fs::create_dir_all(to).expect("the folder of the copy");
  for entry in fs::read_dir(from).expect("the folder is there") {
    let entry = entry.expect("an entry of the folder");
    let target = to.join(entry.file_name());
    if entry.path().is_dir() {
      copy_folder(&entry.path(), &target);
    } else {
      fs::copy(entry.path(), target).expect("a file is copied");
    }
  }
}

/// Opens the world that a crash leaves which had written the chunks of the
/// world under `chunks`, the level of that under `level`, and the player of
/// that under `player`.
pub(super) fn after_crash(
  tag: &str,
  chunks: &Path,
  level: &Path,
  player: &Path,
) -> Session {
  let dir = scratch(tag);
  copy_folder(chunks, &dir);
  let world = |of: &Path| of.join("saves").join("world");
  for (of, file) in [(level, "level.dat"), (player, "players/player.dat")] {
    fs::copy(world(of).join(file), world(&dir).join(file))
      .unwrap_or_else(|e| panic!("{file}: {e}"));
  }
  reopen(&dir)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r605_a_save_aboard_opens_at_her_stage_her_clock_and_her_place() {
  let dir = scratch("r605_load");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let whole = session.generator.ship_route(&ship).ticks();
  let on_her_way = 2_000_u32.min(whole - 200);
  for (stage, clock) in [
    (VoyageStage::Waking, 300 * CLOCK_PER_TICK),
    // Five sixteenths of a tick, as a slow pace leaves the clock.
    (VoyageStage::Sailing, on_her_way * CLOCK_PER_TICK + 5),
    (VoyageStage::Sailing, (whole - 1) * CLOCK_PER_TICK),
    (VoyageStage::Docked, 0),
  ] {
    set_voyage(&mut session, &ship, stage, clock);
    let away = voyage(&session);
    let (feet, place) = (session.player.body.pos, session.place());
    let drift = session.eye_drift();
    session.close().expect("closes");
    session = reopen(&dir);
    assert_eq!(session.level.end.voyage, Some(away));
    assert_eq!(session.eye_drift(), drift, "before any tick, {away:?}");
    // As after every load the loading screen is up, and her clock stands.
    session.curtain = true;
    for tick in 0..3 {
      run(&mut session, 1);
      let what = format!("tick {tick} of {away:?}");
      assert_eq!(session.level.end.voyage, Some(away), "{what}");
      assert_eq!(session.eye_drift(), drift, "{what}");
      assert_eq!(session.aboard(), Some(ship.id()), "{what}");
      assert_eq!(session.fleet.pace, 0, "{what}");
      let own = session.player.body.pos;
      assert!((own - feet).length() < 1e-6, "{what}: {own:?}");
      assert!((session.place() - place).length() < 1e-6, "{what}");
    }
  }
  // At the quay she stays also when the screen is gone.
  session.curtain = false;
  run(&mut session, 5);
  assert_eq!(voyage(&session).stage, VoyageStage::Docked);
  session.close().expect("closes");
}

#[test]
fn r605_every_mixture_that_a_crash_leaves_opens_with_a_whole_ship() {
  let dir = scratch("r605_crash");
  let shots: Vec<_> =
    (0..5).map(|n| scratch(&format!("r605_shot_{n}"))).collect();
  // 0: at her pier with a full loom, and a stick on her deck.
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let whole = session.generator.ship_route(&ship).ticks();
  let half = whole / 2;
  feed(&mut session, &ship);
  drop_stick(&mut session, dock_point(&ship, [30.5, 21.0, 8.5]));
  let stores = stores_of(&session, &ship);
  session.close().expect("closes");
  copy_folder(&dir, &shots[0]);
  // 1: her loom at work for 150 ticks.
  let mut session = reopen(&dir);
  let left = LOOM_TICKS - 150;
  run_until(&mut session, "the work of the loom", None, |s| {
    let at = ship.dock_cell(ShipPlan::LOOM);
    let entity = s.block_entities.get(at);
    matches!(entity, Some(BlockEntity::WingLoom(l)) if l.work_left == left)
  });
  let waking = voyage(&session);
  assert_eq!(waking.clock, 149 * CLOCK_PER_TICK, "as of her last tick");
  session.close().expect("closes");
  copy_folder(&dir, &shots[1]);
  // 2: half way.
  let mut session = reopen(&dir);
  run_until(&mut session, "her docks", None, docks_full);
  sail(&mut session, &ship, half);
  session.close().expect("closes");
  copy_folder(&dir, &shots[2]);
  // 3: further on, and he stands on another plank.
  let mut session = reopen(&dir);
  run_until(&mut session, "her docks", None, docks_full);
  let feet = block_feet(ship.dock_cell([41, 21, 8]));
  stand(&mut session, feet);
  sail(&mut session, &ship, half + 40);
  session.close().expect("closes");
  copy_folder(&dir, &shots[3]);
  // 4: she lies at the quay, and he has gone ashore.
  let mut session = reopen(&dir);
  run_until(&mut session, "her docks", None, docks_full);
  sail(&mut session, &ship, whole - 1);
  let ashore =
    dock_point(&ship, [36.5, 21.0, -10.0]) + session.eye_drift().now;
  stand(&mut session, ashore);
  run(&mut session, 1);
  assert_eq!(voyage(&session).stage, VoyageStage::Docked);
  session.close().expect("closes");
  copy_folder(&dir, &shots[4]);
  let deck = block_feet(ship.dock_cell(ShipPlan::DECK_START));
  // The chunks are new, and then the level or not. The player is as old as
  // he was, for he is written last.
  let (wakes, sails) = (VoyageStage::Waking, VoyageStage::Sailing);
  let second = half * CLOCK_PER_TICK;
  let third = second + 40 * CLOCK_PER_TICK;
  for (tag, new, level, player, own, want) in [
    // The loom wakes her at the right tick, though no level said so.
    ("a", 1, 0, 0, deck, (wakes, 150 * CLOCK_PER_TICK)),
    ("b", 1, 1, 0, deck, (wakes, waking.clock)),
    ("c", 3, 2, 2, deck, (sails, second)),
    ("d", 3, 3, 2, deck, (sails, third)),
    ("e", 4, 3, 3, feet, (sails, third)),
    // He stands on her at the quay, and can walk to the house.
    ("f", 4, 4, 3, feet, (VoyageStage::Docked, 0)),
  ] {
    let tag = format!("r605_crash_{tag}");
    let mut again =
      after_crash(&tag, &shots[new], &shots[level], &shots[player]);
    again.curtain = true;
    run(&mut again, 3);
    let now = voyage(&again);
    assert_eq!((now.ship, (now.stage, now.clock)), (ship.id(), want));
    assert_eq!(again.aboard(), Some(ship.id()), "{tag}");
    let body = &again.player.body;
    assert!((body.pos - own).length() < 1e-6, "{tag}: {:?}", body.pos);
    assert!(body.on_ground, "{tag}: he stands on his plank");
    // Nothing of the ship is lost or there twice.
    let (planned, there) = cells_of(&again, &ship);
    assert_eq!(there, planned, "{tag}: a hole in her");
    assert_eq!(stores_of(&again, &ship), stores, "{tag}");
    let near = ship.dock_cell([30, 21, 8]);
    let lie = sticks(&again);
    assert_eq!(lie.len(), 1, "{tag}: {lie:?}");
    assert_eq!(BlockPos::containing(lie[0]), near, "{tag}");
    let loom = loom_of(&again, &ship);
    let at_work = loom.work_left > 0;
    assert_ne!(at_work, loom.wings.is_some(), "{tag}: one pair of wings");
    assert!(loom.fruit.is_none(), "{tag}: its fruit is used up");
    drop(again);
  }
}

#[test]
fn r605_the_loom_wakes_her_and_after_540_ticks_she_lets_go() {
  let dir = scratch("r605_awakening");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  // Nothing grows aboard, so whatever changes is the work of the scene.
  session.world.rules.random_tick_speed = 0;
  let route = session.generator.ship_route(&ship);
  let feet = session.player.body.pos;
  feed(&mut session, &ship);
  run(&mut session, 1);
  assert_eq!(session.level.end.voyage, None, "she looks in the next tick");
  assert_eq!(loom_of(&session, &ship).work_left, LOOM_TICKS);
  for tick in 0..WAKING_TICKS {
    run(&mut session, 1);
    let now = voyage(&session);
    assert_eq!((now.ship, now.stage), (ship.id(), VoyageStage::Waking));
    assert_eq!(now.clock, tick * CLOCK_PER_TICK);
    let left = LOOM_TICKS.saturating_sub(tick + 1);
    assert_eq!(loom_of(&session, &ship).work_left, left, "tick {tick}");
    assert_eq!(session.eye_drift(), Drift::MOORED, "tick {tick}");
  }
  assert!(loom_of(&session, &ship).wings.is_some(), "he has new wings");
  for change in ShipPlan::get().changes() {
    let at = ship.dock_cell(change.cell);
    let awake = ship.change_state(change, true, Content::get());
    assert_eq!(session.world.block(at), Some(awake), "{change:?}");
  }
  // In the tick in which she lets go no block of the ship or of her pier
  // changes, so no mesh is built, and nobody changes his space.
  let changes = |s: &Session| -> Vec<u64> {
    let pier = ship.pier();
    let first = BlockPos::new(pier.lo[0], pier.lo[1], pier.lo[2]).chunk();
    let docks = ship.chunks().positions().chain([first]);
    docks
      .map(|pos| s.world.chunk(pos).map_or(0, |chunk| chunk.changes()))
      .collect()
  };
  let (before, place) = (changes(&session), session.place());
  run(&mut session, 1);
  let now = voyage(&session);
  assert_eq!((now.stage, now.clock), (VoyageStage::Sailing, 0));
  assert_eq!(changes(&session), before);
  assert_eq!(session.eye_drift(), Drift::MOORED);
  assert!((session.place() - place).length() < 1e-6);
  // Then she goes, at full pace from the first tick on, and he stands on
  // his plank as in a house.
  for tick in 1..=30 {
    run(&mut session, 1);
    assert_eq!(voyage(&session).clock, tick * CLOCK_PER_TICK);
    let way = route.at(f64::from(tick));
    assert_eq!(session.eye_drift().now, Drift::MOORED.now + way);
    let body = &session.player.body;
    assert!((body.pos - feet).length() < 1e-6, "tick {tick}");
    assert!(body.on_ground, "tick {tick}");
  }
  assert_eq!(session.voyage_ticks(), Some((30, route.ticks())));
  session.close().expect("closes");
}

#[test]
fn r605_who_walks_against_the_closed_gate_sails_on_the_gangway() {
  let dir = scratch("r605_gate");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let floor = f64::from(ship.mooring().y);
  let on = PlayerInput {
    forward: 1.0,
    yaw: yaw_to(ship.heading().rotate_cw()),
    ..PlayerInput::default()
  };
  for sixteenth in 0..16 {
    // She lies at her pier and sleeps, and her gate stands open.
    moor_all(&mut session);
    let row = -8.0 - f64::from(sixteenth) / 16.0;
    let start = dock_point(&ship, [36.5, 21.0, row]) + Drift::MOORED.now;
    stand(&mut session, start);
    run(&mut session, 22);
    assert!(!session.in_docks(), "he stands on the pier");
    let clock = 500 * CLOCK_PER_TICK;
    set_voyage(&mut session, &ship, VoyageStage::Waking, clock);
    for tick in 501..=600 {
      session.tick(&on).expect("ticks");
      let feet = session.player.body.pos;
      let what = format!("start {row}, tick {tick}");
      assert!((feet.y - floor).abs() < 1e-6, "{what}: he is at {feet:?}");
    }
    let now = voyage(&session);
    let sixty = 60 * CLOCK_PER_TICK;
    assert_eq!((now.stage, now.clock), (VoyageStage::Sailing, sixty));
    assert_eq!(session.aboard(), Some(ship.id()), "start {row}");
    let end = row_of(&ship, session.player.body.pos);
    assert!((-1.0..0.0).contains(&end), "start {row}: he got to {end}");
  }
  session.close().expect("closes");
}

#[test]
fn r605_at_6_blocks_he_sails_and_at_6_5_he_stays_on_the_pier() {
  let dir = scratch("r605_let_go");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  for (row, sails) in [(-6.0, true), (-6.5, false)] {
    moor_all(&mut session);
    let plank = dock_point(&ship, [36.5, 21.0, row]);
    let feet = if sails {
      plank
    } else {
      plank + Drift::MOORED.now
    };
    stand(&mut session, feet);
    let clock = (WAKING_TICKS - 2) * CLOCK_PER_TICK;
    set_voyage(&mut session, &ship, VoyageStage::Waking, clock);
    for tick in 0..40 {
      run(&mut session, 1);
      let body = &session.player.body;
      let what = format!("row {row}, tick {tick}");
      assert!((body.pos - feet).length() < 1e-6, "{what}: {:?}", body.pos);
      assert_eq!(session.in_docks(), sails, "{what}");
    }
    assert!(session.player.body.on_ground, "row {row}");
    assert_eq!(voyage(&session).stage, VoyageStage::Sailing);
    let near = session.fleet.ship(ship.id()).expect("she is in view");
    assert_ne!(near.drift, Drift::MOORED, "she has gone");
    assert_eq!(session.eye_drift() == near.drift, sails, "row {row}");
  }
  session.close().expect("closes");
}

#[test]
fn r605_who_goes_aboard_as_she_leaves_or_comes_in_stands_on_the_plank() {
  let dir = scratch("r605_plank");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let floor = f64::from(ship.mooring().y);
  let aside = step_to(ship.heading().rotate_cw());
  let pier = |x: f64, row: f64| {
    dock_point(&ship, [x, 21.0, row]) + Drift::MOORED.now
  };
  // She is a block off her pier and this much over it, as in the first ticks
  // of her way and in the last ones. The player, a stick and a boat are at
  // the end of the pier, less than 4 blocks from her hull.
  for (rise, goes) in
    [(0.0001, true), (0.15, true), (0.55, true), (0.96, false)]
  {
    moor_all(&mut session);
    stand(&mut session, pier(36.5, -2.95));
    let stick = drop_stick(&mut session, pier(34.0, -2.95));
    let store = &mut session.entities;
    let boat = store.set_boat(WoodType::Oak, pier(38.4, -2.95), 0.0);
    let now = Drift::MOORED.now + aside + Vec3::new(0.0, rise, 0.0);
    let mut ships = session.fleet.near.iter_mut();
    let near = ships.find(|near| near.id() == ship.id());
    near.expect("she is in range").drift = Drift { prev: now, now };
    session.cross_airs();
    let feet = |session: &Session| {
      let of = |id: EntityId| {
        session.entities.get(id).expect("it is there").body.pos
      };
      [session.player.body.pos, of(stick), of(boat)]
    };
    for at in feet(&session) {
      assert_eq!(session.fleet.holds(at), goes, "{rise}: {at:?}");
      assert!((at.y - floor).abs() < 1e-9, "{rise}: {at:?}");
    }
    let body = &session.player.body;
    assert_eq!(body.prev_pos, body.pos, "{rise}: he gets no speed");
    assert_eq!(body.velocity, Vec3::ZERO, "{rise}");
    // She lies at her pier again, and all three stand on her plank.
    for tick in 0..5 {
      run(&mut session, 1);
      for at in feet(&session) {
        assert!(session.fleet.holds(at), "{rise}, tick {tick}: {at:?}");
        assert!((at.y - floor).abs() < 1e-3, "{rise}, {tick}: {at:?}");
      }
    }
    for id in [stick, boat] {
      session.entities.remove(id).expect("it is there");
    }
  }
  // The whole of it: she has let go, and he runs after her.
  moor_all(&mut session);
  stand(&mut session, pier(36.5, -4.3));
  let clock = 11 * CLOCK_PER_TICK;
  set_voyage(&mut session, &ship, VoyageStage::Sailing, clock);
  let on = PlayerInput {
    forward: 1.0,
    yaw: yaw_to(ship.heading().rotate_cw()),
    ..PlayerInput::default()
  };
  for tick in 0..30 {
    session.tick(&on).expect("ticks");
    let feet = session.player.body.pos;
    assert!(feet.y > floor - 1e-6, "tick {tick}: he sinks, {feet:?}");
  }
  assert_eq!(session.aboard(), Some(ship.id()));
  let body = &session.player.body;
  assert!(body.on_ground, "he is at {:?}", body.pos);
  assert!((body.pos.y - floor).abs() < 1e-6, "he is at {:?}", body.pos);
  session.close().expect("closes");
}

#[test]
fn r626_he_waits_for_the_plank_at_the_top_of_a_jump_too() {
  let dir = scratch("r626_plank");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  // How high a jump leads in the End, tick by tick as `Body` does it.
  let (mut top, mut speed) = (0.0, 0.42);
  while speed > 0.0 {
    top += speed;
    speed = (speed - DimensionType::END.pull(0.08)) * 0.98;
  }
  assert!(top > 1.3, "a jump rises {top}, as in the Overworld");
  // She is a block off her pier and 2.3 over it: no step leads up there. He
  // has the pier under him all the while, so he does not go over into the
  // plank.
  let aside = step_to(ship.heading().rotate_cw());
  let foot = dock_point(&ship, [36.5, 21.0, -2.95]) + Drift::MOORED.now;
  let now = Drift::MOORED.now + aside + Vec3::new(0.0, 2.3, 0.0);
  for up in [0.0, 0.7, top] {
    stand(&mut session, foot + Vec3::new(0.0, up, 0.0));
    let mut ships = session.fleet.near.iter_mut();
    let near = ships.find(|near| near.id() == ship.id());
    near.expect("she is in range").drift = Drift { prev: now, now };
    session.cross_airs();
    assert!(!session.in_docks(), "{up} over the pier he went aboard");
  }
  moor_all(&mut session);
  session.close().expect("closes");
}

#[test]
fn r605_land_that_is_late_slows_her_and_drops_nobody() {
  let dir = scratch("r605_late");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let feet = session.player.body.pos;
  at_full_speed(&mut session, &ship);
  let top = session.eye_drift().speed().length();
  assert!(top > 1.0, "she makes {top}");
  // From here on no land comes that was not asked for.
  let land = session.land_chunk();
  let late: Vec<ChunkPos> =
    square(land, 40).filter(|pos| session.is_missing(*pos)).collect();
  session.pending.extend(late.iter().copied());
  let mut last = top;
  let mut full = session.place();
  for tick in 0..400 {
    run(&mut session, 1);
    let speed = session.eye_drift().speed().length();
    let jolt = (speed - last).abs();
    assert!(jolt < top / 16.0 + 0.02, "a jolt of {jolt} in tick {tick}");
    last = speed;
    if session.fleet.pace == CLOCK_PER_TICK {
      full = session.place();
    }
    let here = session.land_chunk();
    assert!(session.is_full(here), "no land under him in tick {tick}");
    let own = session.player.body.pos;
    assert!((own - feet).length() < 1e-6, "tick {tick}: {own:?}");
  }
  assert_eq!(session.fleet.pace, 0, "she waits");
  assert_eq!(voyage(&session).stage, VoyageStage::Sailing);
  assert_eq!(session.eye_drift().speed(), Vec3::ZERO);
  // 15 + 14 + .. + 1 sixteenths of her speed: some 11 blocks.
  let gone = (session.place() - full).length();
  assert!(gone < 7.5 * top + 0.5, "she came to rest after {gone} blocks");
  // The land comes, and she gathers way.
  for pos in &late {
    session.pending.remove(pos);
  }
  session.work.view = None;
  full_pace(&mut session);
  assert!((session.player.body.pos - feet).length() < 1e-6);
  session.close().expect("closes");
}

#[test]
fn r605_she_waits_at_the_quay_while_he_is_aboard_and_docks_without_him() {
  let dir = scratch("r605_quay");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let feet = session.player.body.pos;
  let route = session.generator.ship_route(&ship);
  let whole = route.ticks();
  let quay = Drift::resting(route.end());
  sail(&mut session, &ship, whole - 40);
  let last = (whole - 1) * CLOCK_PER_TICK;
  run_until(&mut session, "the quay", None, |s| voyage(s).clock == last);
  run(&mut session, 50);
  let now = voyage(&session);
  assert_eq!((now.stage, now.clock), (VoyageStage::Sailing, last));
  assert_eq!(session.voyage_ticks(), Some((whole - 1, whole)));
  let drift = session.eye_drift();
  assert_eq!(drift.speed(), Vec3::ZERO, "she lies still");
  assert!((drift.now - quay.now).length() < 0.01, "{drift:?}");
  assert!((session.player.body.pos - feet).length() < 1e-6);
  // He goes ashore, and she docks: her drift is whole.
  let ashore = dock_point(&ship, [36.5, 21.0, -10.0]) + drift.now;
  for tick in 0..10 {
    stand(&mut session, ashore);
    run(&mut session, 1);
    let near = session.fleet.sailing(&voyage(&session));
    assert_eq!(near.drift.now, quay.now, "tick {tick}");
    assert_eq!(voyage(&session).stage, VoyageStage::Docked);
  }
  assert_eq!(session.voyage_ticks(), None);
  // A dead man aboard holds nobody up.
  stand(&mut session, feet);
  sail(&mut session, &ship, whole - 2);
  command(&mut session, "kill");
  run(&mut session, 40);
  assert_eq!(voyage(&session).stage, VoyageStage::Docked);
  session.close().expect("closes");
}

#[test]
fn r605_a_ship_that_the_sleep_docks_in_mid_voyage_lies_at_the_quay() {
  let dir = scratch("r605_docked");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let route = session.generator.ship_route(&ship);
  sail(&mut session, &ship, route.ticks() / 2);
  run(&mut session, 3);
  // As the sleep does it at the end of a tick (R604): the level says that
  // she is docked, he is at the harbour, and nobody has moved her there.
  session.level.end.voyage = Some(Voyage {
    ship: ship.id(),
    stage: VoyageStage::Docked,
    clock: 0,
  });
  let ashore = Drift::resting(route.end());
  let quay = dock_point(&ship, [36.5, 21.0, -10.0]) + ashore.now;
  for tick in 0..3 {
    stand(&mut session, quay);
    run(&mut session, 1);
    let now = voyage(&session);
    assert_eq!((now.ship, now.stage), (ship.id(), VoyageStage::Docked));
    let near = session.fleet.sailing(&now);
    assert_eq!(near.drift, ashore, "tick {tick}");
    assert!(near.shown, "tick {tick}: her docks stay loaded");
    assert!(session.kept_rects().contains(&near.docks()), "tick {tick}");
  }
  session.close().expect("closes");
}

#[test]
fn r605_she_is_home_when_he_leaves_her_range_or_the_end() {
  let dir = scratch("r605_home");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let deck = session.player.body.pos;
  let half = session.generator.ship_route(&ship).ticks() / 2;
  // Far away from her and from her pier.
  sail(&mut session, &ship, half);
  run(&mut session, 5);
  assert_eq!(voyage(&session).stage, VoyageStage::Sailing);
  command(&mut session, FAR_AWAY);
  assert!(!session.in_docks(), "the numbers are places of the land");
  run(&mut session, 1);
  assert_eq!(session.level.end.voyage, None);
  // Aboard again, at her pier. Now he leaves the End, and the portal is
  // one like any other.
  wait_ring(&mut session, deck);
  assert_eq!(session.eye_drift(), Drift::MOORED);
  sail(&mut session, &ship, half);
  run(&mut session, 5);
  let portal =
    Content::get().blocks.default_state(BlockKind::EndPortal);
  session
    .world
    .set_block(BlockPos::containing(deck), portal, SetBlockFlags::RAW)
    .expect("the deck is loaded");
  run_until(&mut session, "the way out", None, |s| {
    s.dimension() == DimensionId::Overworld
  });
  assert_eq!(session.level.end.voyage, None);
  assert!(!session.in_docks() && session.fleet.near.is_empty());
  // The trip waits for its land, so the files are those of its start: he
  // is aboard, and she lies at her pier.
  assert!(session.arriving());
  session.close().expect("closes");
  let again = reopen(&dir);
  assert_eq!(again.level.end.voyage, None);
  assert_eq!(again.dimension(), DimensionId::End);
  assert_eq!(again.eye_drift(), Drift::MOORED);
  let place = again.place();
  let want = deck + Drift::MOORED.now;
  assert!((place - want).length() < 1e-6, "he is at {place:?}");
  again.close().expect("closes");
}

#[test]
fn r605_a_death_aboard_names_her_pier_and_she_goes_back_with_his_things() {
  let dir = scratch("r605_death");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let c = Content::get();
  let half = session.generator.ship_route(&ship).ticks() / 2;
  let stick = ItemStack::of(ItemKind::Stick, 1, c);
  assert_eq!(session.player.inventory.insert(stick, c), None);
  sail(&mut session, &ship, half);
  command(&mut session, "kill");
  let lines = session.tick(&PlayerInput::default()).expect("ticks");
  let m = ship.mooring();
  let want = format!(
    "Your things lie aboard the ship. She has gone back to her pier at \
{}, {}.",
    m.x, m.z
  );
  assert!(lines.contains(&want), "{lines:?}");
  let died = ship.land_cell(ShipPlan::DECK_START);
  assert_eq!(session.player.last_death, Some(died), "at her pier");
  let lie = sticks(&session);
  assert_eq!(lie.len(), 1);
  assert!(ship.plan_cell(BlockPos::containing(lie[0])).is_some());
  // The way back to life leads out of the End.
  session.respawn();
  run_until(&mut session, "his new life", None, |s| !s.player.dead);
  assert_eq!(session.dimension(), DimensionId::Overworld);
  assert_eq!(session.level.end.voyage, None);
  // He finds his things where the line said.
  session
    .switch_dimension(DimensionId::End)
    .expect("the End opens");
  wait_ring(&mut session, block_feet(ship.dock_cell([30, 21, 8])));
  assert_eq!(session.eye_drift(), Drift::MOORED);
  assert_eq!(sticks(&session).len(), 1);
  // A death in the land is told as before.
  stand(&mut session, block_feet(ship.mooring()));
  command(&mut session, "kill");
  let lines = session.tick(&PlayerInput::default()).expect("ticks");
  assert!(!lines.contains(&want), "{lines:?}");
  assert_eq!(session.player.last_death, Some(ship.mooring()));
  session.close().expect("closes");
}

#[test]
fn r605_she_does_not_come_back_while_he_waits_at_her_pier() {
  let dir = scratch("r605_pier_waits");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let head = block_feet(ship.mooring());
  wait_ring(&mut session, head);
  let clock = (WAKING_TICKS - 2) * CLOCK_PER_TICK;
  set_voyage(&mut session, &ship, VoyageStage::Waking, clock);
  // The hull is gone from the sky after a while, and does not return.
  let mut out_of_sight = None;
  for tick in 0..2_000 {
    run(&mut session, 1);
    let away = voyage(&session);
    let near = session.fleet.sailing(&away);
    if tick > 200 {
      let far = (near.drift.now - Drift::MOORED.now).length();
      assert!(far > 5.0, "she is back in tick {tick}");
    }
    if !near.shown {
      out_of_sight.get_or_insert(tick);
    }
    assert_eq!(near.shown, out_of_sight.is_none(), "tick {tick}");
  }
  assert!(out_of_sight.is_some(), "she sailed out of sight");
  let feet = session.player.body.pos;
  assert!((feet - head).length() < 1e-6, "he stands at {feet:?}");
  // He comes back another day, and there she lies.
  command(&mut session, FAR_AWAY);
  run(&mut session, 1);
  assert_eq!(session.level.end.voyage, None);
  wait_ring(&mut session, head);
  run_until(&mut session, "her docks", Some(head), docks_full);
  let near = session.fleet.ship(ship.id()).expect("she is in range");
  assert!(near.shown);
  assert_eq!(near.drift, Drift::MOORED);
  session.close().expect("closes");
}

#[test]
fn r605_a_loom_left_at_work_makes_wings_and_wakes_nobody() {
  let dir = scratch("r605_left_loom");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  feed(&mut session, &ship);
  run(&mut session, 201);
  assert_eq!(loom_of(&session, &ship).work_left, LOOM_TICKS - 200);
  assert_eq!(voyage(&session).stage, VoyageStage::Waking);
  for to in [DimensionId::Overworld, DimensionId::End] {
    session.switch_dimension(to).expect("it opens");
    assert_eq!(session.level.end.voyage, None);
  }
  // He stands on her pier, and she lies there. Her loom goes on with its
  // work, and as nobody is aboard she does not stir.
  let head = block_feet(ship.mooring());
  wait_ring(&mut session, head);
  run_until(&mut session, "her docks", Some(head), docks_full);
  assert!(loom_of(&session, &ship).work_left > 0, "half of it is done");
  for _ in 0..LOOM_TICKS {
    run(&mut session, 1);
    assert_eq!(session.level.end.voyage, None);
  }
  let loom = loom_of(&session, &ship);
  assert!(loom.wings.is_some() && loom.work_left == 0);
  let near = session.fleet.ship(ship.id()).expect("she is in range");
  assert_eq!(near.drift, Drift::MOORED);
  session.close().expect("closes");
}

#[test]
fn r605_a_thing_on_deck_is_there_once_after_a_save_and_a_voyage() {
  let dir = scratch("r605_stick");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let deck = session.player.body.pos;
  let half = session.generator.ship_route(&ship).ticks() / 2;
  let at = dock_point(&ship, [30.5, 21.0, 8.5]);
  drop_stick(&mut session, at);
  let check = |session: &Session, when: &str| {
    let lie = sticks(session);
    assert_eq!(lie.len(), 1, "{when}: {lie:?}");
    assert!((lie[0] - at).length() < 1e-3, "{when}: {lie:?}");
  };
  sail(&mut session, &ship, half);
  run(&mut session, 40);
  check(&session, "under way");
  session.close().expect("closes");
  let mut session = reopen(&dir);
  run_until(&mut session, "her docks", None, docks_full);
  run(&mut session, 40);
  check(&session, "after a load");
  // Her docks go out of the world, and she goes home.
  command(&mut session, FAR_AWAY);
  let far = session.player.body.pos;
  run_until(&mut session, "her docks to go", Some(far), |s| {
    s.world.chunk(BlockPos::containing(at).chunk()).is_none()
  });
  assert_eq!(session.level.end.voyage, None);
  assert!(sticks(&session).is_empty());
  wait_ring(&mut session, deck);
  check(&session, "at her pier");
  session.close().expect("closes");
}

#[test]
fn r605_who_falls_off_has_her_speed_and_land_under_him() {
  let dir = scratch("r605_overboard");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  at_full_speed(&mut session, &ship);
  // Beside her port side, high over the void, at the rim of her air.
  let from = dock_point(&ship, [60.5, 30.0, -6.2]);
  stand(&mut session, from);
  let out = step_to(ship.heading().rotate_cw().opposite());
  session.player.body.velocity = out * 0.3;
  let seen = session.place();
  run(&mut session, 1);
  assert!(!session.in_docks(), "he is off her");
  let near = session.fleet.ship(ship.id()).expect("she is in view");
  let ahead = step_to(ship.heading());
  let hers = near.drift.speed().dot(ahead);
  let body = &session.player.body;
  let his = body.velocity.dot(ahead);
  assert!(hers > 0.7, "she makes {hers}");
  assert!((his - hers).abs() < 1e-6, "he makes {his}, and she {hers}");
  assert!((body.prev_pos - seen).length() < 1e-6, "no jump on the screen");
  assert!(session.is_full(session.land_chunk()), "over land that is there");
  // He falls behind her, and she sails on by the clock alone.
  let clock = voyage(&session).clock;
  let mut last = session.place();
  for tick in 0..6 {
    run(&mut session, 1);
    let now = session.place();
    assert!(now.y < last.y, "tick {tick}: he hangs at {now:?}");
    last = now;
  }
  assert_eq!(session.aboard(), None);
  assert_eq!(voyage(&session).clock, clock + 6 * CLOCK_PER_TICK);
  session.close().expect("closes");
}

#[test]
fn r605_a_glider_comes_down_on_her_deck_unhurt() {
  let dir = scratch("r605_glider");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  at_full_speed(&mut session, &ship);
  let wings = ItemStack::of(ItemKind::Elytra, 1, Content::get());
  *session.player.inventory.worn_mut(ArmorPiece::Chestplate) = Some(wings);
  // In the land off her port side, as fast as she is, and a little nearer
  // to her in every tick.
  let aside = step_to(ship.heading().rotate_cw());
  // The gravity of the End lets him glide on for long: from higher up he
  // would meet the coil of rope in row 11 (R626).
  let from = dock_point(&ship, [42.5, 24.7, -5.2]);
  let beside = |session: &mut Session| {
    let near = session.fleet.ship(ship.id()).expect("she is in view");
    let drift = near.drift;
    stand(session, from + drift.now);
    session.player.body.velocity = drift.speed() + aside * 0.25;
  };
  for jump in [false, true] {
    beside(&mut session);
    let input = PlayerInput {
      jump,
      ..PlayerInput::default()
    };
    session.tick(&input).expect("ticks");
  }
  assert!(session.player.is_gliding(), "the wings carry him");
  assert!(!session.in_docks());
  beside(&mut session);
  let health = session.player.health;
  let mut ticks = 0;
  while !session.player.body.on_ground {
    // He looks along his way, and to her once he is aboard.
    let way = if session.in_docks() {
      aside
    } else {
      session.player.body.velocity
    };
    let (yaw, _) = look_at(Vec3::ZERO, Vec3::new(way.x, 0.0, way.z));
    let input = PlayerInput {
      yaw,
      ..PlayerInput::default()
    };
    session.tick(&input).expect("ticks");
    ticks += 1;
    assert!(ticks < 200, "he is at {:?}", session.player.body.pos);
  }
  run(&mut session, 5);
  assert_eq!(session.aboard(), Some(ship.id()));
  let row = row_of(&ship, session.player.body.pos);
  assert!((0.0..33.0).contains(&row), "he came down in row {row}");
  assert!(session.player.body.on_ground);
  assert!(session.player.health >= health, "he is hurt");
  session.close().expect("closes");
}

#[test]
fn r605_a_pearl_sets_him_on_a_floor_ashore_and_aboard() {
  let dir = scratch("r605_pearl");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let floor = f64::from(ship.mooring().y);
  let into = ship.heading().rotate_cw();
  // From the deck over the end of the gangway to the last rows of the pier,
  // and from the pier to the deck. A pearl comes down in every row between.
  for (from, side) in [(4.5, into.opposite()), (-14.5, into)] {
    let (mut docked, mut ashore) = (0, 0);
    for pitch in -4..=20_i16 {
      let what = format!("from row {from} at {pitch} degrees");
      let start = dock_point(&ship, [36.5, 21.0, from]);
      let start = if from > 0.0 {
        start
      } else {
        start + Drift::MOORED.now
      };
      stand(&mut session, start);
      session.player.health = session.player.max_health();
      let look = Vec3::from_angles(yaw_to(side), f32::from(pitch));
      let eye = start + Vec3::new(0.0, EYE, 0.0);
      let pearl = session.entities.shoot_pearl(eye, look * 1.5);
      run_until(&mut session, "the pearl to land", None, |s| {
        s.entities.get(pearl).is_none()
      });
      run(&mut session, 10);
      let (body, place) = (&session.player.body, session.place());
      assert!(body.on_ground, "{what}: he falls at {place:?}");
      assert!((place.y - floor).abs() < 1e-6, "{what}: at {place:?}");
      let row = row_of(&ship, place - Drift::MOORED.now);
      assert!((-24.0..12.0).contains(&row), "{what}: in row {row}");
      assert!((row - from).abs() > 2.0, "{what}: the pearl took him");
      if session.in_docks() {
        docked += 1;
      } else {
        ashore += 1;
      }
    }
    assert!(docked > 2 && ashore > 2, "{docked} aboard, {ashore} ashore");
  }
  session.close().expect("closes");
}

/// The dock cell of the first block of `ship`, from her stern on, whose
/// kind `wanted` picks.
///
/// # Panics
///
/// When the plan has none.
fn first_cell(
  ship: &GreatShip,
  wanted: impl Fn(BlockKind) -> bool,
) -> BlockPos {
  let c = Content::get();
  let cells =
    ship.chunks().positions().flat_map(|pos| ship.cells_in(pos, c));
  cells
    .filter(|(_, state, _)| wanted(c.blocks.kind_of(*state)))
    .map(|(at, _, _)| at)
    .min_by_key(|at| ship.plan_cell(*at))
    .expect("the plan has such a block")
}

#[test]
fn r605_chest_loom_lectern_and_door_work_at_full_speed() {
  let dir = scratch("r605_uses");
  let [x, y, z] = ShipPlan::LOOM;
  let (mut session, ship) = aboard(&dir, [x + 1, y, z]);
  at_full_speed(&mut session, &ship);
  let point = |cell: [i32; 3], from: [f64; 3]| {
    let along = |a: usize| f64::from(cell[a]) + from[a];
    dock_point(&ship, [along(0), along(1), along(2)])
  };
  let plan = |at: BlockPos| ship.plan_cell(at).expect("a cell of hers");
  let shown = |session: &Session| {
    let menu = session.player.menu.as_ref().expect("a screen is open");
    (menu.kind, menu.targets.clone())
  };
  // The chest on the right of the loom, and the loom.
  let loom = [x, y, z];
  let dais = point(loom, [1.5, 0.0, 0.5]);
  press(&mut session, dais, point(loom, [0.95, 0.4, 2.5]));
  let (kind, targets) = shown(&session);
  assert!(matches!(kind, MenuKind::Chest { rows: 3 }), "{kind:?}");
  assert_eq!(targets, [ship.dock_cell([x, y, z + 2])]);
  session.close_menu();
  press(&mut session, dais, point(loom, [0.95, 0.3, 0.5]));
  let (kind, targets) = shown(&session);
  assert!(matches!(kind, MenuKind::WingLoom), "{kind:?}");
  assert_eq!(targets, [ship.dock_cell(loom)]);
  session.close_menu();
  // The book in the master's cabin.
  let stand_at = first_cell(&ship, |kind| kind == BlockKind::Lectern);
  let cell = plan(stand_at);
  let feet = point(cell, [1.5, 0.0, 0.5]);
  press(&mut session, feet, point(cell, [0.5, 0.7, 0.5]));
  let book = Some((BookId::ToSteerHer, Some(stand_at)));
  assert_eq!(session.reading, book);
  session.reading = None;
  // The wooden door that is the nearest one to her stern.
  let door = first_cell(&ship, |k| matches!(k, BlockKind::WoodDoor(_)));
  let is_open = |session: &Session| {
    let state = session.world.block(door).expect("it is loaded");
    let blocks = &Content::get().blocks;
    blocks.value(state, PropertyKey::Open).expect("a door") == 1
  };
  assert!(!is_open(&session));
  let cell = plan(door);
  let feet = point(cell, [2.5, 0.0, 0.5]);
  press(&mut session, feet, point(cell, [-0.5, 0.5, 0.5]));
  assert!(is_open(&session));
  let speed = session.eye_drift().speed().length();
  assert!(speed > 0.7, "she makes {speed}");
  session.close().expect("closes");
}

#[test]
fn r605_commands_mean_the_ship_where_she_is_seen() {
  let c = Content::get();
  let dir = scratch("r605_commands");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let deck = session.player.body.pos;
  let other =
    c.blocks.default_state(BlockKind::Rock(RockKind::Cobblestone));
  let block = |session: &Session, at: BlockPos| session.world.block(at);
  // At rest: a cell of the hull is hers, whatever is under it.
  let plan = [36, 23, 8];
  let BlockPos { x, y, z } = ship.land_cell(plan);
  let line = format!("setblock {x} {y} {z} cobblestone");
  let lines = command(&mut session, &line);
  assert!(lines[0].contains(&format!(" {x} {y} {z} ")), "{lines:?}");
  assert_eq!(block(&session, ship.dock_cell(plan)), Some(other));
  assert_ne!(block(&session, ship.land_cell(plan)), Some(other));
  // A row from her air out over the pier: each cell in the space of what is
  // seen there.
  let (a, b) = (ship.land_cell([36, 25, -1]), ship.land_cell([36, 25, -8]));
  let line = format!(
    "fill {} {} {} {} {} {} cobblestone",
    a.x, a.y, a.z, b.x, b.y, b.z
  );
  command(&mut session, &line);
  for row in -8..=-1 {
    let (dock, land) =
      (ship.dock_cell([36, 25, row]), ship.land_cell([36, 25, row]));
    let hers = row >= -4;
    assert_eq!(block(&session, dock) == Some(other), hers, "row {row}");
    assert_eq!(block(&session, land) == Some(other), !hers, "row {row}");
  }
  // He goes into her, and off her, by the numbers of the land.
  let feet = |plan: [i32; 3]| block_feet(ship.land_cell(plan));
  let to = |session: &mut Session, at: Vec3| {
    command(session, &format!("tp {} {} {}", at.x, at.y, at.z));
  };
  to(&mut session, feet([30, 21, 8]));
  let own = session.player.body.pos;
  let want = block_feet(ship.dock_cell([30, 21, 8]));
  assert!((own - want).length() < 1e-5, "he is at {own:?}");
  assert_eq!(session.aboard(), Some(ship.id()));
  to(&mut session, feet([36, 21, -9]));
  assert_eq!(session.player.body.pos, feet([36, 21, -9]));
  assert_eq!(session.aboard(), None);
  // Under way, parts of a block beside the cells of the land.
  stand(&mut session, deck);
  run(&mut session, 1);
  let half = session.generator.ship_route(&ship).ticks() / 2;
  sail(&mut session, &ship, half);
  run(&mut session, 7);
  let under = ship.dock_cell([36, 20, 4]);
  assert_ne!(block(&session, under), Some(other));
  command(&mut session, "setblock ~ ~-1 ~ cobblestone");
  assert_eq!(block(&session, under), Some(other), "what he stands on");
  command(&mut session, "fill ~-1 ~2 ~ ~1 ~2 ~ cobblestone");
  let over = BlockPos::containing(deck).add(0, 2, 0);
  for dx in -2..=2_i32 {
    let there = block(&session, over.add(dx, 0, 0)) == Some(other);
    assert_eq!(there, dx.abs() <= 1, "{dx} beside him");
  }
  command(&mut session, "tp ~ ~ ~");
  run(&mut session, 2);
  let body = &session.player.body;
  assert!((body.pos - deck).length() < 1e-5, "he is at {:?}", body.pos);
  assert!(body.on_ground, "he stands on her deck");
  command(&mut session, "summon pig ~2 ~ ~");
  let pigs: Vec<Vec3> = session
    .entities
    .ids()
    .into_iter()
    .filter_map(|id| session.entities.get(id))
    .filter(|e| matches!(e.kind, EntityKind::Mob(_)))
    .map(|e| e.body.pos)
    .collect();
  assert_eq!(pigs.len(), 1);
  assert!(session.fleet.holds(pigs[0]), "it stands at {:?}", pigs[0]);
  session.close().expect("closes");
}

#[test]
fn r605_the_screen_the_compass_and_the_ear_go_by_where_he_is_seen() {
  let dir = scratch("r605_readout");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let half = session.generator.ship_route(&ship).ticks() / 2;
  sail(&mut session, &ship, half);
  run(&mut session, 7);
  let place = session.place();
  assert!(place.x < f64::from(DOCKS_SHIFT / 2), "a place of the land");
  let overlay = DebugOverlay::new(false);
  let (lines, _) = overlay.lines(60.0, 20.0, Some(&session));
  let xyz =
    format!("XYZ {:.3} / {:.3} / {:.3}", place.x, place.y, place.z);
  assert!(lines.contains(&xyz), "{lines:?}");
  let step = session.eye_drift().speed().horizontal_length();
  let speed = format!("Speed {:.2} blocks/s", step * 20.0);
  assert!(lines.contains(&speed), "{lines:?}");
  // The light and the biome are those of the deck that he stands on.
  assert!(lines.iter().all(|line| !line.contains("not loaded")));
  // A compass that is bound to a door in the End.
  let door = BlockPos::containing(place).add(100, 0, 0);
  let target = CompassTarget {
    door,
    dimension: DimensionId::End,
  };
  let c = Content::get();
  let bound =
    ItemStack::of(ItemKind::EnderCompass, 1, c).with_compass(target, c);
  *session.player.inventory.hand_mut(Hand::Main) = Some(bound);
  match session.held_compass_reading(Hand::Main) {
    Some(CompassReading::Bearing { cells, .. }) => {
      assert!((cells - 100.0).abs() < 1.0, "{cells} cells");
    }
    other => panic!("the needle does not point: {other:?}"),
  }
  // What sounds aboard is near to him, and not on the island that she left.
  let loom = block_centre(ship.dock_cell(ShipPlan::LOOM));
  let ear = session.player.eye_pos();
  let heard = session.fleet.between(loom, ear, 1.0);
  assert!((heard - loom).length() < 1e-6, "{heard:?}");
  let island = ship.mooring().center();
  let heard = session.fleet.between(loom, island, 1.0);
  assert!((heard - island).length() > 500.0, "at {heard:?}");
  // A sound beside her in the land reaches him from there.
  let bell = place + Vec3::new(0.0, 3.0, 12.0);
  let heard = session.fleet.between(bell, ear, 1.0);
  let heard = heard - session.player.body.pos;
  assert!((heard - Vec3::new(0.0, 3.0, 12.0)).length() < 1e-6);
  session.close().expect("closes");
}

#[test]
fn r605_no_creature_of_the_land_sees_who_is_aboard() {
  let dir = scratch("r605_unseen");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  let deck = session.player.body.pos;
  let half = session.generator.ship_route(&ship).ticks() / 2;
  sail(&mut session, &ship, half);
  // The curtain holds her beside a floor in the land, 7 blocks off her
  // rail and as high as her deck. A zombie stands on it.
  session.curtain = true;
  run(&mut session, 1);
  let drift = session.eye_drift().now;
  let floor =
    Content::get().blocks.default_state(BlockKind::Rock(RockKind::Stone));
  for x in 24..=48 {
    for z in -26..=-8 {
      let plan = [f64::from(x) + 0.5, 20.5, f64::from(z) + 0.5];
      let at = BlockPos::containing(dock_point(&ship, plan) + drift);
      session
        .world
        .set_block(at, floor, SetBlockFlags::DEFAULT)
        .expect("the land beside her is loaded");
    }
  }
  let on = |x: f64, z: f64| {
    let at = dock_point(&ship, [x, 20.5, z]) + drift;
    let top = BlockPos::containing(at).y + 1;
    Vec3::new(at.x, f64::from(top), at.z)
  };
  let zombie = session
    .entities
    .summon(
      MobKind::Zombie,
      on(36.5, -14.5),
      SpawnReason::Command,
      &session.world,
      &mut session.rng,
    )
    .expect("the floor is free");
  let hunts = |session: &Session| {
    let entity = session.entities.get(zombie).expect("it is there");
    match &entity.kind {
      EntityKind::Mob(mob) => matches!(mob.brain, MobBrain::Hunt { .. }),
      other => panic!("no creature, but {other:?}"),
    }
  };
  let health = session.player.health;
  for tick in 0..40 {
    run(&mut session, 1);
    assert!(!hunts(&session), "it sees him in tick {tick}");
  }
  assert!((session.player.body.pos - deck).length() < 1e-6);
  assert!(session.player.health >= health);
  // It would have hunted him in the land.
  let beside = on(42.5, -14.5);
  run_until(&mut session, "the zombie to hunt", Some(beside), hunts);
  session.close().expect("closes");
}

#[test]
fn r605_a_stone_of_the_road_that_he_jumped_to_stays_under_him() {
  let dir = scratch("r605_stone");
  let (mut session, ship) = aboard(&dir, ShipPlan::DECK_START);
  session.render_distance = WIDE_VIEW;
  let route = session.generator.ship_route(&ship);
  let stone = &route.stones()[route.stones().len() / 2];
  // She comes to where he is abreast of it, and it lies there by then.
  let ahead = step_to(ship.heading());
  let way = (stone.lamp.center() - ship.mooring().center()).dot(ahead);
  let abreast = (0..route.ticks())
    .find(|tick| route.at(f64::from(*tick)).dot(ahead) >= way)
    .expect("she passes every stone of her road");
  sail(&mut session, &ship, abreast);
  session.curtain = true;
  let c = Content::get();
  let cells = stone.cells(c);
  run_until(&mut session, "the stone", None, |s| {
    cells.iter().all(|(at, want)| s.world.block(*at) == Some(*want))
  });
  session.curtain = false;
  // He stands beside its lamp, and she sails on without him.
  let feet = block_feet(stone.lamp.add(1, 0, 0));
  stand(&mut session, feet);
  for tick in 0..400 {
    run(&mut session, 1);
    let now = session.player.body.pos;
    assert!((now - feet).length() < 1e-6, "tick {tick}: he is at {now:?}");
  }
  assert!(session.player.body.on_ground);
  for (at, want) in &cells {
    assert_eq!(session.world.block(*at), Some(*want), "{at:?}");
  }
  session.close().expect("closes");
}
