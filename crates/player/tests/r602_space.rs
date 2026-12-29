//! The two spaces of the End (R602): the land, and the docks in which an
//! End ship keeps her blocks. A body changes from the one to the other
//! where the pier of the land and the gangway of the ship lie at the same
//! place, and nothing on the screen moves by it. And the bed of the house,
//! in which a player wakes who slept the whole way.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BedPart, BlockKind, BlockStateId, Content, DamageSource, DamageType,
  DyeColor, PropertyKey, RockKind,
};
use haiku_core::{
  in_docks, BlockPos, ChunkPos, DimensionHeights, DimensionType, Drift, Rng,
  Vec3, CHUNK_WIDTH, DOCKS_SHIFT,
};
use haiku_items::BlockEntities;
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext, SleepState,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The layer of every floor; the feet stand one higher.
const FLOOR: i32 = 70;

/// The height of the feet on a floor.
const FEET: f64 = 71.0;

/// The columns of the pier, the gangway and the deck along x.
const WIDTH: i32 = 7;

/// The last row of the pier of the land along z.
const PIER_END: i32 = -4;

/// The rows of the ship along z: from the end of her gangway to her far
/// side. Her hull begins at row 0.
const SHIP: (i32, i32) = (-6, 25);

/// How near the hull a body goes aboard, and how far from it one goes
/// ashore, in blocks (design 2).
const AIR: (f64, f64) = (4.0, 6.3);

/// How far east of the pier the floor without a seam lies.
const ASIDE: i32 = 32;

/// How much a corner may move on the screen when the eye changes over, in
/// blocks.
const STILL: f64 = 1e-7;

/// The head half of the bed, south of its foot.
const HEAD: BlockPos = BlockPos::new(3, 71, -20);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Two rafts that overlap in three rows, as pier and gangway do, with a
/// walker, and a floor without a seam with his double.
struct Rafts {
  /// The world, with all three floors in it.
  world: World,
  /// Who walks from the one raft to the other.
  walker: Player,
  /// Who does the same on the floor without a seam.
  double: Player,
  /// The drift of the ship.
  drift: Drift,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Rafts {
  /// The rafts with a ship at rest, and the walker in the land at `z`.
  fn new(z: f64) -> Rafts {
    let c = Content::get();
    let mut world =
      World::new_in(DimensionType::END, 602, Rng::new(602), c);
    let dock = DOCKS_SHIFT / CHUNK_WIDTH;
    for x in [0, ASIDE / CHUNK_WIDTH, dock] {
      for z in -3..=1 {
        let pos = ChunkPos::new(x, z);
        world.insert_chunk(Chunk::new(pos, DimensionHeights::END));
      }
    }
    floor(&mut world, 0, (-40, PIER_END));
    floor(&mut world, DOCKS_SHIFT, SHIP);
    floor(&mut world, ASIDE, (-40, SHIP.1));
    let mode = GameMode::Survival;
    let aside = f64::from(ASIDE) + 3.5;
    let mut rafts = Rafts {
      world,
      walker: Player::new(Vec3::new(3.5, FEET, z), mode, c),
      double: Player::new(Vec3::new(aside, FEET, z), mode, c),
      drift: Drift::MOORED,
    };
    // A new body stands on nothing before its second tick.
    for _ in 0..3 {
      rafts.tick(PlayerInput::default());
    }
    rafts
  }

  /// One tick of both, with the change over at its end. Returns whether
  /// the walker changed over.
  fn tick(&mut self, input: PlayerInput) -> bool {
    tick(&mut self.walker, &mut self.world, &input);
    tick(&mut self.double, &mut self.world, &input);
    let at = self.walker.body.pos;
    let Drift { prev, now } = self.drift;
    if in_docks(at) {
      if to_hull(at) > AIR.1 {
        self.walker.cross(now, prev);
        return true;
      }
    } else if to_hull(at - now) <= AIR.0 {
      self.walker.cross(-now, -prev);
      return true;
    }
    false
  }

  /// Checks that the walker stands on a floor and in no block, and that
  /// the last frame of this tick and the first of the next show him just
  /// where his double is.
  fn check(&self) {
    let body = &self.walker.body;
    let double = &self.double.body;
    assert!(body.on_ground, "the floor is missing at {:?}", body.pos);
    assert_eq!(body.fall_distance, 0.0);
    let inside = self.world.collisions(body.aabb());
    assert!(inside.is_empty(), "in a block at {:?}", body.pos);
    assert_eq!((body.pos.y, body.pos.z), (FEET, double.pos.z));
    assert_eq!(body.prev_pos.z, double.prev_pos.z);
    assert_eq!(body.velocity.z, double.velocity.z);
  }
}

/// Lays a stone floor over the rows `rows` along z, from the column `x` on.
fn floor(w: &mut World, x: i32, rows: (i32, i32)) {
  let blocks = &Content::get().blocks;
  let stone = blocks.default_state(BlockKind::Rock(RockKind::Stone));
  for dx in 0..WIDTH {
    for z in rows.0..=rows.1 {
      put(w, BlockPos::new(x + dx, FLOOR, z), stone);
    }
  }
}

/// Writes `state` at `at`.
fn put(w: &mut World, at: BlockPos, state: BlockStateId) {
  w.set_block(at, state, SetBlockFlags::RAW)
    .expect("the chunk is loaded");
}

/// The distance of the dock place `at` from the hull, whose box begins at
/// row 0 and stands on the floor.
fn to_hull(at: Vec3) -> f64 {
  let from = f64::from(DOCKS_SHIFT);
  let near = Vec3::new(
    at.x.clamp(from, from + f64::from(WIDTH)),
    at.y.clamp(FEET, FEET + 30.0),
    at.z.clamp(0.0, f64::from(SHIP.1 + 1)),
  );
  (at - near).length()
}

/// Runs one tick of `player`.
fn tick(
  player: &mut Player,
  world: &mut World,
  input: &PlayerInput,
) -> Vec<PlayerEvent> {
  let mut blocks = BlockEntities::new();
  let mut rng = Rng::new(602);
  let mut ctx = PlayerTickContext {
    world,
    block_entities: &mut blocks,
    target: None,
    entity_boxes: &[],
    rng: &mut rng,
    enchant_seed: 0,
  };
  player.tick(input, &mut ctx)
}

/// A walk with the forward key held by `forward`, along `yaw`.
fn walk(forward: f32, yaw: f32) -> PlayerInput {
  PlayerInput {
    forward,
    yaw,
    ..PlayerInput::default()
  }
}

/// A point whose parts are uniform within `reach` of 0.
fn within(rng: &mut Rng, reach: f64) -> Vec3 {
  let mut part = || (rng.next_f64() * 2.0 - 1.0) * reach;
  Vec3::new(part(), part(), part())
}

/// The largest part of `v`.
fn largest(v: Vec3) -> f64 {
  v.x.abs().max(v.y.abs()).max(v.z.abs())
}

/// The rafts, with a bed on the pier whose head is at `HEAD`.
fn bedroom() -> Rafts {
  let mut rafts = Rafts::new(-24.5);
  let blocks = &Content::get().blocks;
  let bed = blocks.default_state(BlockKind::Bed(DyeColor::Red));
  // Member 2 of `Direction::HORIZONTAL` is south.
  let bed = blocks.with_value(bed, PropertyKey::HorizontalFacing, 2);
  let foot = HEAD.add(0, 0, -1);
  for (cell, part) in [(foot, BedPart::Foot), (HEAD, BedPart::Head)] {
    let half = blocks.with_value(bed, PropertyKey::BedPart, part.index());
    put(&mut rafts.world, cell, half);
  }
  rafts
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r602_a_crossing_moves_nothing_on_the_screen() {
  // The eye at a part of a tick is `lerp_pos`. From the land a ship is
  // drawn at her dock place plus her drift, and from the docks the land at
  // its place less the drift, both at the same part of the tick.
  let mut rng = Rng::new(602);
  let still =
    Player::new(Vec3::ZERO, GameMode::Survival, Content::get()).body;
  for _ in 0..20_000 {
    let away = within(&mut rng, 6000.0);
    let start = Drift::MOORED.now + away;
    let drift = Drift {
      prev: start,
      now: start + within(&mut rng, 1.6),
    };
    let feet = within(&mut rng, 2000.0) + Vec3::new(0.0, 80.0, 0.0);
    let mut body = still.clone();
    body.pos = feet;
    body.prev_pos = feet - within(&mut rng, 3.3);
    body.velocity = within(&mut rng, 3.3);
    body.fall_distance = 5.0 * rng.next_f64();
    let before = body.clone();
    let part = rng.next_f32();
    let land = feet + within(&mut rng, 40.0);
    let ship = feet - drift.now + within(&mut rng, 40.0);
    let eye = body.lerp_pos(part);
    let (land_was, ship_was) =
      (land - eye, ship + drift.at(part) - eye);
    body.cross(-drift.now, -drift.prev);
    let eye = body.lerp_pos(part);
    let (land_is, ship_is) = (land - (eye + drift.at(part)), ship - eye);
    assert!(largest(land_is - land_was) < STILL, "{land_was:?}");
    assert!(largest(ship_is - ship_was) < STILL, "{ship_was:?}");
    // His speed is now the one against the ship.
    let against = before.velocity - drift.speed();
    assert!(largest(body.velocity - against) < STILL);
    assert_eq!(body.fall_distance, before.fall_distance);
    // And back again.
    body.cross(drift.now, drift.prev);
    assert!(largest(body.pos - before.pos) < STILL);
    assert!(largest(body.prev_pos - before.prev_pos) < STILL);
    assert!(largest(body.velocity - before.velocity) < STILL);
  }
}

#[test]
fn r602_a_walker_goes_aboard_and_ashore_without_a_fall_or_a_hitch() {
  // The forward key alone, from a crawl to a sprint, from eight places
  // within a block.
  let gaits =
    [(0.1, false), (0.3, false), (0.6, false), (1.0, false), (1.0, true)];
  for (forward, sprint) in gaits {
    for start in 0..8 {
      let mut rafts = Rafts::new(-9.0 - f64::from(start) / 8.0);
      let mut changes = Vec::new();
      for (yaw, end) in [(0.0, 3.0), (180.0, -10.0)] {
        let input = PlayerInput {
          sprint,
          ..walk(forward, yaw)
        };
        let ahead = if yaw == 0.0 { 1.0 } else { -1.0 };
        let mut ticks = 0;
        while (end - rafts.walker.body.pos.z) * ahead > 0.0 {
          let z = rafts.walker.body.pos.z;
          if rafts.tick(input) {
            changes.push((z, rafts.walker.body.pos.z));
          }
          rafts.check();
          ticks += 1;
          assert!(ticks < 2_000, "he got to {z} and no further");
        }
        let aboard = in_docks(rafts.walker.body.pos);
        assert_eq!(aboard, yaw == 0.0, "at the end of the way");
      }
      // Once each way: as he passes the border, and at no other place.
      let [(before, after), (back, ashore)] = changes[..] else {
        panic!("he changed over at {changes:?}");
      };
      assert!(before < -AIR.0 && after >= -AIR.0, "{before} to {after}");
      assert!(back >= -AIR.1 && ashore < -AIR.1, "{back} to {ashore}");
    }
  }
}

#[test]
fn r602_one_who_sneaks_at_the_end_of_the_plank_stays_aboard() {
  // She is under way, and nothing lies behind the plank any more.
  let mut rafts = Rafts::new(-20.0);
  let start = f64::from(DOCKS_SHIFT) + 3.5;
  rafts.walker.body.pos = Vec3::new(start, FEET, -3.0);
  rafts.drift = Drift::resting(BlockPos::new(-900, 25, 300));
  let sail = Vec3::new(-1.5, 0.02, 0.25);
  let sneak = PlayerInput {
    sneak: true,
    ..walk(1.0, 180.0)
  };
  for _ in 0..400 {
    rafts.drift = rafts.drift.step(rafts.drift.now + sail);
    assert!(!rafts.tick(sneak), "he let go");
    assert!(rafts.walker.body.on_ground);
  }
  let at = rafts.walker.body.pos;
  assert_eq!(at.y, FEET);
  assert!(at.z > -AIR.1 && at.z < -AIR.1 + 0.1, "he stands at {}", at.z);
  // One who walks on goes overboard, with her speed.
  let mut ticks = 0;
  loop {
    rafts.drift = rafts.drift.step(rafts.drift.now + sail);
    if rafts.tick(walk(1.0, 180.0)) {
      break;
    }
    ticks += 1;
    assert!(ticks < 100, "he is still aboard");
  }
  let body = &rafts.walker.body;
  assert!(!in_docks(body.pos));
  assert!((body.velocity.x - sail.x).abs() < 1e-6);
  let seen = body.pos.x - (start + rafts.drift.now.x);
  assert!(seen.abs() < 1e-6, "he is where the plank was");
}

#[test]
fn r602_wake_in_holds_him_in_the_bed_and_lets_him_rise_by_himself() {
  let mut rafts = bedroom();
  // The middle of the head, on the mattress (L1564: 9/16 high).
  let bed = Vec3::new(3.5, FEET + 9.0 / 16.0, -19.5);
  let input = walk(1.0, 0.0);
  let Rafts { world, walker, .. } = &mut rafts;
  walker.vehicle = Some(haiku_core::EntityId(7));
  for _ in 0..40 {
    let events = tick(walker, world, &input);
    walker.wake_in(HEAD);
    assert!(events.is_empty(), "{events:?}");
    let body = &walker.body;
    assert_eq!((body.pos, body.prev_pos), (bed, bed));
    let inside = world.collisions(body.aabb());
    assert!(inside.is_empty(), "he lies in the bed and not on it");
    assert_eq!(walker.sleep, SleepState::Waking { ticks: 0 });
    assert!(!walker.is_deeply_asleep());
  }
  // So the room is what he sees, and not the inside of the bed.
  assert!(walker.eye_pos().y > bed.y + 0.1);
  assert_eq!(walker.vehicle, None);
  assert_eq!(walker.respawn, None, "the bed sets no point");
  let blocks = &Content::get().blocks;
  let head = world.block(HEAD).expect("loaded");
  assert_eq!(blocks.value(head, PropertyKey::Occupied), Some(0));
  assert_eq!(walker.health, 20.0);
  // The calls stop: he rises, and then he walks.
  for ticks in 1..10 {
    tick(walker, world, &input);
    assert_eq!(walker.sleep, SleepState::Waking { ticks });
    assert_eq!(walker.body.pos, bed);
  }
  tick(walker, world, &input);
  assert_eq!(walker.sleep, SleepState::Awake);
  assert!(walker.body.pos.z > bed.z);
  assert_eq!(walker.body.pos.y, bed.y, "he stands on the bed");
}

#[test]
fn r602_wake_in_leaves_a_dead_player_where_he_died() {
  let mut rafts = bedroom();
  let Rafts { world, walker, .. } = &mut rafts;
  let kill = DamageSource::new(DamageType::GenericKill);
  walker.hurt(&kill, f32::MAX, world, &mut Rng::new(1));
  assert!(walker.dead);
  let at = walker.body.pos;
  walker.wake_in(HEAD);
  assert_eq!((walker.body.pos, walker.sleep), (at, SleepState::Awake));
}

#[test]
#[should_panic(expected = "does not sleep in another bed")]
fn r602_wake_in_refuses_one_who_sleeps_in_a_bed_of_his_own() {
  let mut rafts = bedroom();
  let bed = BlockPos::new(400, 64, 400);
  rafts.walker.sleep = SleepState::Asleep { bed, ticks: 3 };
  rafts.walker.wake_in(HEAD);
}
