//! The thrown eye of ender (design 6.5, R536), run through the public API
//! of the mobs crate: it rises, drifts toward a door, ends as an item that
//! can be picked up again, and is never lost.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DecodeContext, ItemKind, RockKind, ThrownKind,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_mobs::{EntityKind, EntityStore, MobTickContext};
use haiku_player::{GameMode, Player};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks on each side of the origin that the arena loads.
const REACH: i32 = 3;

/// The y of the floor's top face: stone at y 63.
const FLOOR_Y: f64 = 64.0;

/// Where the eyes are thrown from, above the floor.
const HEIGHT: f64 = 80.0;

/// The most a drifting eye covers in a flight, in blocks: its speed times
/// its ticks (eye_flight.rs).
const REACHED: f64 = 18.0;

/// The ticks of a whole flight and its landing tick.
const FLIGHT: u32 = 61;

/// Ticks enough for the item of a landed eye to fall to the floor.
const FALL: u32 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A world of air over a stone floor, loaded `REACH` chunks around the
/// origin, with a player who stands far from every flight.
fn arena() -> (World, Player, Vec<ChunkPos>) {
  let c = Content::get();
  let mut world = World::new(1, Rng::new(1), c);
  let mut chunks = Vec::new();
  for x in -REACH..=REACH {
    for z in -REACH..=REACH {
      let pos = ChunkPos::new(x, z);
      world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      chunks.push(pos);
    }
  }
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  let edge = REACH * 16;
  for x in -edge..edge {
    for z in -edge..edge {
      world
        .set_block(BlockPos::new(x, 63, z), stone, SetBlockFlags::RAW)
        .expect("the floor lies in a loaded chunk");
    }
  }
  let player = Player::new(
    Vec3::new(f64::from(-edge) + 2.5, FLOOR_Y, f64::from(-edge) + 2.5),
    GameMode::Survival,
    c,
  );
  (world, player, chunks)
}

/// Runs `store` for `n` ticks.
fn run(
  store: &mut EntityStore,
  world: &mut World,
  player: &mut Player,
  chunks: &[ChunkPos],
  n: u32,
) {
  let mut rng = Rng::new(9);
  for _ in 0..n {
    let mut ctx = MobTickContext {
      world: &mut *world,
      player: &mut *player,
      ticking: chunks,
      live: chunks,
      rng: &mut rng,
    };
    store.tick(&mut ctx);
  }
}

/// The places of the eyes that lie as items in `store`.
fn eye_items(store: &EntityStore) -> Vec<Vec3> {
  let c = Content::get();
  store
    .ids()
    .into_iter()
    .filter_map(|id| store.get(id))
    .filter_map(|e| match &e.kind {
      EntityKind::Item(item)
        if item.stack.def(c).kind == ItemKind::EyeOfEnder =>
      {
        Some(e.body.pos)
      }
      _ => None,
    })
    .collect()
}

/// How many eyes lie as items in `store`, counting the eyes of a stack
/// that landed items merged into.
fn eyes_lying(store: &EntityStore) -> u32 {
  let c = Content::get();
  store
    .ids()
    .into_iter()
    .filter_map(|id| store.get(id))
    .map(|e| match &e.kind {
      EntityKind::Item(item)
        if item.stack.def(c).kind == ItemKind::EyeOfEnder =>
      {
        u32::from(item.stack.count)
      }
      _ => 0,
    })
    .sum()
}

/// How many eyes still fly in `store`.
fn flying(store: &EntityStore) -> usize {
  store
    .ids()
    .into_iter()
    .filter_map(|id| store.get(id))
    .filter(|e| {
      matches!(
        &e.kind,
        EntityKind::Thrown(t) if t.kind == ThrownKind::EyeOfEnder
      )
    })
    .count()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r536_the_eye_rises_and_drifts_toward_the_door_from_every_side() {
  for step in 0..8 {
    let angle = f64::from(step) * std::f64::consts::FRAC_PI_4;
    let (dx, dz) = (angle.cos(), angle.sin());
    let (mut world, mut player, chunks) = arena();
    let mut store = EntityStore::new(Content::get());
    let from = Vec3::new(0.5, HEIGHT, 0.5);
    // A door far beyond the reach of the flight, so it is a bearing.
    let door = BlockPos::new((dx * 400.0) as i32, 70, (dz * 400.0) as i32);
    store.shoot_eye(from, door);
    run(&mut store, &mut world, &mut player, &chunks, FLIGHT);
    assert_eq!(flying(&store), 0, "the flight is over (direction {step})");
    let landed = eye_items(&store);
    assert_eq!(landed.len(), 1, "one item (direction {step})");
    let (mx, mz) = (landed[0].x - from.x, landed[0].z - from.z);
    let covered = mx.hypot(mz);
    assert!(
      (REACHED - 2.0..=REACHED + 1.5).contains(&covered),
      "direction {step}: covered {covered}"
    );
    let toward = (mx * dx + mz * dz) / covered;
    assert!(toward > 0.99, "direction {step}: bearing {toward}");
    let rose = landed[0].y - from.y;
    assert!((2.0..=4.0).contains(&rose), "direction {step}: rose {rose}");
  }
}

#[test]
fn r536_a_door_closer_than_the_flight_is_not_overshot() {
  let (mut world, mut player, chunks) = arena();
  let mut store = EntityStore::new(Content::get());
  let from = Vec3::new(0.5, HEIGHT, 0.5);
  let door = BlockPos::new(6, 70, -5);
  store.shoot_eye(from, door);
  run(&mut store, &mut world, &mut player, &chunks, FLIGHT);
  let landed = eye_items(&store);
  assert_eq!(landed.len(), 1);
  let off = (landed[0].x - 6.5).hypot(landed[0].z + 4.5);
  assert!(off < 1.0, "it hovers over the door, {off} away");
}

#[test]
fn r536_the_eye_lands_as_an_item_that_lies_until_it_is_picked_up() {
  let (mut world, mut player, chunks) = arena();
  let mut store = EntityStore::new(Content::get());
  store.shoot_eye(Vec3::new(0.5, HEIGHT, 0.5), BlockPos::new(300, 70, 0));
  run(&mut store, &mut world, &mut player, &chunks, FLIGHT + FALL);
  let landed = eye_items(&store);
  assert_eq!(landed.len(), 1);
  assert!(
    (landed[0].y - FLOOR_Y).abs() < 0.2,
    "it lies on the floor: {}",
    landed[0].y
  );
  // It never expires: a long wait leaves it there (no_expire).
  run(&mut store, &mut world, &mut player, &chunks, 7_000);
  assert_eq!(eye_items(&store).len(), 1, "the item does not expire");
}

#[test]
fn r536_a_player_who_stands_there_picks_the_eye_up_again() {
  let (mut world, mut player, chunks) = arena();
  let c = Content::get();
  let mut store = EntityStore::new(c);
  store.shoot_eye(Vec3::new(0.5, HEIGHT, 0.5), BlockPos::new(300, 70, 0));
  run(&mut store, &mut world, &mut player, &chunks, FLIGHT);
  let at = eye_items(&store)[0];
  player.body.pos = Vec3::new(at.x, FLOOR_Y, at.z);
  run(&mut store, &mut world, &mut player, &chunks, FALL);
  assert!(eye_items(&store).is_empty(), "the item was taken");
  let eye = c.items.id(ItemKind::EyeOfEnder);
  assert_eq!(player.inventory.count(eye), 1, "the eye is in the pack");
}

#[test]
fn r536_a_block_in_the_way_stops_the_eye_short_of_it_and_it_is_kept() {
  let (mut world, mut player, chunks) = arena();
  let c = Content::get();
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  for y in 70..95 {
    for z in -4..20 {
      let at = BlockPos::new(12, y, z);
      world
        .set_block(at, stone, SetBlockFlags::RAW)
        .expect("the wall lies in a loaded chunk");
    }
  }
  let mut store = EntityStore::new(c);
  store.shoot_eye(Vec3::new(8.5, HEIGHT, 8.5), BlockPos::new(400, 70, 8));
  run(&mut store, &mut world, &mut player, &chunks, FLIGHT);
  assert_eq!(flying(&store), 0);
  let landed = eye_items(&store);
  assert_eq!(landed.len(), 1, "the eye became an item at the wall");
  assert!(landed[0].x < 12.0, "outside the wall: {}", landed[0].x);
  assert!(landed[0].x > 10.0, "close to it: {}", landed[0].x);
}

#[test]
fn r536_no_eye_is_lost_over_a_hundred_throws() {
  let (mut world, mut player, chunks) = arena();
  let mut store = EntityStore::new(Content::get());
  let mut rng = Rng::new(536);
  for i in 0..100_i32 {
    let from = Vec3::new(
      f64::from(rng.range_i32(-30, 30)) + 0.5,
      HEIGHT + f64::from(rng.range_i32(0, 5)),
      f64::from(rng.range_i32(-30, 30)) + 0.5,
    );
    let door = BlockPos::new(
      rng.range_i32(-3000, 3000),
      70,
      rng.range_i32(-3000, 3000),
    );
    store.shoot_eye(from, door);
    // Some are thrown together, some one after the other.
    if i % 4 == 3 {
      run(&mut store, &mut world, &mut player, &chunks, 13);
    }
  }
  run(&mut store, &mut world, &mut player, &chunks, FLIGHT + FALL);
  assert_eq!(flying(&store), 0, "every flight ended");
  assert_eq!(eyes_lying(&store), 100, "every thrown eye is an item again");
  for at in eye_items(&store) {
    assert!(at.y >= FLOOR_Y - 0.2, "above the floor: {at:?}");
  }
}

#[test]
fn r536_a_saved_eye_goes_on_flying_where_it_was() {
  let c = Content::get();
  let door = BlockPos::new(500, 70, 2);
  let from = Vec3::new(2.5, HEIGHT, 2.5);
  let (mut world, mut player, chunks) = arena();
  let mut whole = EntityStore::new(c);
  whole.shoot_eye(from, door);
  run(&mut whole, &mut world, &mut player, &chunks, FLIGHT);
  let expect = eye_items(&whole)[0];

  let (mut world, mut player, chunks) = arena();
  let mut first = EntityStore::new(c);
  first.shoot_eye(from, door);
  run(&mut first, &mut world, &mut player, &chunks, 20);
  let blob = first.encode_chunk(ChunkPos::new(0, 0));
  let mut second = EntityStore::new(c);
  let mut ctx = DecodeContext::new(c);
  second.load_chunk(&blob, &mut ctx).expect("the blob decodes");
  assert_eq!(flying(&second), 1, "the eye came back in flight");
  run(&mut second, &mut world, &mut player, &chunks, FLIGHT - 20);
  let got = eye_items(&second);
  assert_eq!(got.len(), 1);
  assert!((got[0].x - expect.x).abs() < 1e-9, "{got:?} {expect:?}");
  assert!((got[0].y - expect.y).abs() < 1e-9, "{got:?} {expect:?}");
  assert!((got[0].z - expect.z).abs() < 1e-9, "{got:?} {expect:?}");
}

#[test]
fn r536_the_older_thrown_kinds_are_saved_as_before() {
  let c = Content::get();
  let at = Vec3::new(1.5, HEIGHT, 1.5);
  let mut egg = EntityStore::new(c);
  egg.shoot_thrown(ThrownKind::Egg, at, Vec3::new(0.1, 0.0, 0.0));
  let mut eye = EntityStore::new(c);
  eye.shoot_eye(at, BlockPos::new(9, 70, 9));
  let (egg, eye) = (
    egg.encode_chunk(ChunkPos::new(0, 0)),
    eye.encode_chunk(ChunkPos::new(0, 0)),
  );
  // The eye adds only its flight, two f64 and a u32, after the kind.
  assert_eq!(eye.len(), egg.len() + 8 + 8 + 4);
  let mut back = EntityStore::new(c);
  let mut ctx = DecodeContext::new(c);
  back.load_chunk(&egg, &mut ctx).expect("an egg blob decodes");
  assert_eq!(back.len(), 1);
}
