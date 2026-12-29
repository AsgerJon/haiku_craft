//! The gravity of the End, as it pulls at the player (R626): the owner
//! asked for a slightly lower one, and for falls that do not hurt there.
//! Everywhere else nothing changes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorPiece, BlockKind, BlockStateId, Content, ItemKind, PropertyKey,
  RockKind, StatusEffect, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionType, Rng, Vec3, CHUNK_WIDTH,
};
use haiku_items::{BlockEntities, ItemStack};
use haiku_player::{
  EffectInstance, GameMode, Player, PlayerEvent, PlayerInput,
  PlayerTickContext,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of the feet on the floor.
const GROUND: f64 = 1.0;

/// How much two heights or speeds may differ that are worked out in two
/// ways, in blocks and in blocks per tick.
const SAME: f64 = 1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One chunk of a dimension with a stone floor at layer 0, and a survival
/// player over the middle of it, who looks along +z.
struct Place {
  /// The world.
  world: World,
  /// The player.
  player: Player,
  /// The random stream.
  rng: Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Place {
  /// The place in `dimension`, with the player's feet at the height `y`.
  fn new(dimension: DimensionType, y: f64) -> Place {
    let c = Content::get();
    let heights = dimension.heights;
    let mut world = World::new_in(dimension, 626, Rng::new(626), c);
    world.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
    let mut place = Place {
      world,
      player: Player::new(Vec3::new(8.5, y, 8.5), GameMode::Survival, c),
      rng: Rng::new(626),
    };
    let stone = BlockKind::Rock(RockKind::Stone);
    place.fill(0..=0, c.blocks.default_state(stone));
    place
  }

  /// Fills the layers `layers` of the chunk with `state`.
  fn fill(
    &mut self,
    layers: std::ops::RangeInclusive<i32>,
    state: BlockStateId,
  ) {
    for y in layers {
      for x in 0..CHUNK_WIDTH {
        for z in 0..CHUNK_WIDTH {
          self.put(BlockPos::new(x, y, z), state);
        }
      }
    }
  }

  /// Writes `state` at `at`.
  fn put(&mut self, at: BlockPos, state: BlockStateId) {
    self
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// Runs `ticks` ticks of the player with `input`.
  fn run(&mut self, input: PlayerInput, ticks: u32) -> Vec<PlayerEvent> {
    let mut events = Vec::new();
    for _ in 0..ticks {
      let mut blocks = BlockEntities::new();
      let mut ctx = PlayerTickContext {
        world: &mut self.world,
        block_entities: &mut blocks,
        target: None,
        entity_boxes: &[],
        rng: &mut self.rng,
        enchant_seed: 0,
      };
      events.extend(self.player.tick(&input, &mut ctx));
    }
    events
  }

  /// Lets the player fall onto the floor. Returns the ticks it took and
  /// the points of the landings that were heard.
  fn land(&mut self) -> (u32, Vec<f32>) {
    let mut heard = Vec::new();
    for tick in 1..1_000 {
      for event in self.run(PlayerInput::default(), 1) {
        if let PlayerEvent::Fell { points } = event {
          heard.push(points);
        }
      }
      if self.player.body.on_ground {
        return (tick, heard);
      }
    }
    panic!("he is still at {:?}", self.player.body.pos);
  }
}

/// The input of a player who presses jump and nothing else.
fn jump() -> PlayerInput {
  PlayerInput {
    jump: true,
    ..PlayerInput::default()
  }
}

/// How high the feet rise in a jump from the floor of `dimension`.
fn jump_height(dimension: DimensionType) -> f64 {
  let mut place = Place::new(dimension, GROUND);
  // A new body stands on nothing before its second tick.
  place.run(PlayerInput::default(), 3);
  place.run(jump(), 1);
  let mut top = place.player.body.pos.y;
  for _ in 0..30 {
    place.run(PlayerInput::default(), 1);
    top = top.max(place.player.body.pos.y);
  }
  let body = &place.player.body;
  assert!(body.on_ground, "he is down again");
  assert!((body.pos.y - GROUND).abs() < SAME, "at {}", body.pos.y);
  // The share is the world's. His own figure, which is saved, stays.
  assert_eq!(body.params.gravity, 0.08);
  top - GROUND
}

/// The speed at which a player in `dimension` sinks after 100 ticks of a
/// glide from rest with a level look, under Slow Falling or not.
fn glide_sink(dimension: DimensionType, slow: bool) -> f64 {
  let mut place = Place::new(dimension, 200.0);
  let wings = ItemStack::of(ItemKind::Elytra, 1, Content::get());
  *place.player.inventory.worn_mut(ArmorPiece::Chestplate) = Some(wings);
  if slow {
    let effect = EffectInstance::timed(StatusEffect::SlowFalling, 0, 2_000);
    place.player.effects.add(effect);
  }
  place.run(jump(), 1);
  for _ in 0..99 {
    assert!(place.player.is_gliding(), "the wings carry him");
    // Held over the middle of the chunk, so that the flight goes on.
    place.player.body.pos = Vec3::new(8.5, 200.0, 8.5);
    place.run(PlayerInput::default(), 1);
  }
  -place.player.body.velocity.y
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r626_a_jump_rises_a_quarter_of_a_block_more_in_the_end() {
  let home = jump_height(DimensionType::OVERWORLD);
  assert!((home - 1.252).abs() < 1e-3, "{home} at home");
  let nether = jump_height(DimensionType::NETHER);
  assert_eq!(nether.to_bits(), home.to_bits(), "the Nether is as before");
  let end = jump_height(DimensionType::END);
  assert!((end - 1.495).abs() < 1e-3, "{end} in the End");
}

#[test]
fn r626_nobody_jumps_over_a_fence_in_the_end() {
  // A row of shut gates, 1.5 blocks high to a body as fences, walls and
  // the rails of the End ship are (L1555).
  let mut place = Place::new(DimensionType::END, GROUND);
  let blocks = &Content::get().blocks;
  let gate = blocks.default_state(BlockKind::FenceGate(WoodType::Oak));
  // Facing north, so that the leaf goes along x: member 0 of
  // `Direction::HORIZONTAL`.
  let gate = blocks.with_value(gate, PropertyKey::HorizontalFacing, 0);
  for x in 0..CHUNK_WIDTH {
    place.put(BlockPos::new(x, 1, 12), gate);
  }
  for sprint in [false, true] {
    place.player.body.pos = Vec3::new(8.5, GROUND, 8.5);
    let on = PlayerInput {
      forward: 1.0,
      sprint,
      ..jump()
    };
    let mut top = GROUND;
    for _ in 0..200 {
      place.run(on, 1);
      let at = place.player.body.pos;
      top = top.max(at.y);
      // The leaf begins at 12.375, and he is 0.6 wide.
      assert!(at.z < 12.075 + 1e-6, "he is over it at {at:?}");
    }
    assert!(top > GROUND + 1.4, "he jumped to {top} only");
    assert!(place.player.body.pos.z > 12.0, "he got to the gates");
  }
}

#[test]
fn r626_a_fall_takes_longer_in_the_end_and_does_not_hurt() {
  // A fall of 20 blocks costs 17 points (Spec 9.5).
  for dimension in [DimensionType::OVERWORLD, DimensionType::NETHER] {
    let mut place = Place::new(dimension, GROUND + 20.0);
    assert_eq!(place.land(), (25, vec![17.0]));
    assert_eq!(place.player.health, 3.0);
  }
  let mut place = Place::new(DimensionType::END, GROUND + 20.0);
  assert_eq!(place.land(), (28, vec![17.0]), "he is heard to land");
  assert_eq!(place.player.health, 20.0);
  // From high up, and a second time.
  for _ in 0..2 {
    place.player.body.pos.y = GROUND + 200.0;
    place.player.body.on_ground = false;
    place.land();
    assert_eq!(place.player.health, 20.0);
  }
  // A small drop is as quiet as ever.
  place.player.body.pos.y = GROUND + 2.0;
  place.player.body.on_ground = false;
  let (_, heard) = place.land();
  assert!(heard.is_empty(), "{heard:?}");
}

#[test]
fn r626_no_landing_is_heard_with_the_rule_of_fall_damage_off() {
  // The same fall as above: the rule spares him, not the dimension.
  for dimension in [
    DimensionType::OVERWORLD,
    DimensionType::NETHER,
    DimensionType::END,
  ] {
    let mut place = Place::new(dimension, GROUND + 20.0);
    place.world.rules.fall_damage = false;
    let (_, heard) = place.land();
    let share = place.world.dimension.gravity_share;
    assert!(heard.is_empty(), "{heard:?} at a share of {share}");
    assert_eq!(place.player.health, 20.0);
  }
}

#[test]
fn r626_the_fastest_fall_is_a_fifth_slower_in_the_end() {
  // The speed that a tick leaves as it is: 0.98 / 0.02 times the pull.
  for (dimension, speed) in [
    (DimensionType::OVERWORLD, 3.92),
    (DimensionType::NETHER, 3.92),
    (DimensionType::END, 3.136),
  ] {
    let mut place = Place::new(dimension, 200.0);
    place.player.body.velocity.y = -speed;
    place.run(PlayerInput::default(), 10);
    let body = &place.player.body;
    assert!((body.velocity.y + speed).abs() < SAME, "{:?}", body.velocity);
    let fallen = 200.0 - body.pos.y;
    assert!((fallen - 10.0 * speed).abs() < SAME, "he fell {fallen}");
  }
}

#[test]
fn r626_the_void_kills_in_the_end_as_before() {
  let mut place = Place::new(DimensionType::END, -63.5);
  let mut ticks = 0;
  while !place.player.dead {
    place.run(PlayerInput::default(), 1);
    ticks += 1;
    assert!(ticks < 100, "he lives on at {:?}", place.player.body.pos);
  }
}

#[test]
fn r626_a_glider_sinks_a_fifth_slower_in_the_end() {
  let home = glide_sink(DimensionType::OVERWORLD, false);
  assert!((home - 0.1495).abs() < 1e-3, "{home} at home");
  let nether = glide_sink(DimensionType::NETHER, false);
  assert_eq!(nether.to_bits(), home.to_bits(), "the Nether is as before");
  let end = glide_sink(DimensionType::END, false);
  assert!((end - 0.8 * home).abs() < SAME, "{end} in the End");
  // Slow Falling sets a limit under both, so it carries him as well there.
  let slow = glide_sink(DimensionType::OVERWORLD, true);
  assert!(slow < 0.2 * home, "{slow} under Slow Falling");
  let slow_end = glide_sink(DimensionType::END, true);
  assert_eq!(slow_end.to_bits(), slow.to_bits());
}

#[test]
fn r626_a_body_sinks_slower_in_the_water_of_the_end() {
  // He sinks by a sixteenth of the pull (L1949), and the drag of 0.8 holds
  // that at five times as much.
  for (dimension, speed) in [
    (DimensionType::OVERWORLD, 0.025),
    (DimensionType::NETHER, 0.025),
    (DimensionType::END, 0.02),
  ] {
    let mut place = Place::new(dimension, 8.0);
    let water = Content::get().blocks.default_state(BlockKind::Water);
    place.fill(1..=12, water);
    place.run(PlayerInput::default(), 80);
    let body = &place.player.body;
    assert!(body.in_water && !body.on_ground);
    assert!((body.velocity.y + speed).abs() < 1e-6, "{:?}", body.velocity);
  }
}
