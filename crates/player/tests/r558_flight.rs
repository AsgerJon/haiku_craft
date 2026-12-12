//! A flight on wings through the player's tick (the elytra spec of 12
//! December 2026; R558): how a glide starts and ends, what it wears, what
//! a crash costs, and what a rocket does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockKind, Content, Enchantment, ItemKind,
  RockKind, StatusEffect,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_items::{BlockEntities, EquipmentSlot, Hand, ItemStack};
use haiku_player::{
  EffectInstance, GameMode, Player, PlayerEvent, PlayerInput,
  PlayerTickContext, Pose,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks of the sky in each direction, the second along the flight.
const CHUNKS: (i32, i32) = (2, 24);

/// The slot that wings are worn in.
const CHEST: EquipmentSlot = EquipmentSlot::Chest;

/// The same slot, named by the armour that shares it.
const PIECE: ArmorPiece = ArmorPiece::Chestplate;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sky over a stone floor whose top is at y 1, with a player in it.
struct Sky {
  /// The world.
  world: World,
  /// The player, who wears new wings and looks along +z.
  player: Player,
  /// The random stream.
  rng: Rng,
  /// The look and the keys of the next tick.
  input: PlayerInput,
  /// The events of every tick so far.
  events: Vec<PlayerEvent>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Sky {
  /// The sky with a player in `mode` at height `y`, at rest.
  fn new(y: f64, mode: GameMode) -> Sky {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    for x in 0..CHUNKS.0 {
      for z in 0..CHUNKS.1 {
        let pos = ChunkPos::new(x, z);
        world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    let mut sky = Sky {
      world,
      player: Player::new(Vec3::new(16.5, y, 4.5), mode, c),
      rng: Rng::new(558),
      input: PlayerInput::default(),
      events: Vec::new(),
    };
    for x in 0..16 * CHUNKS.0 {
      for z in 0..16 * CHUNKS.1 {
        sky.set(x, 0, z, BlockKind::Rock(RockKind::Stone));
      }
    }
    let wings = ItemStack::of(ItemKind::Elytra, 1, c);
    sky.wear(Some(wings));
    sky
  }

  /// Sets the block at (`x`, `y`, `z`) to the default state of `kind`.
  fn set(&mut self, x: i32, y: i32, z: i32, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    self
      .world
      .set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// Puts `stack` in the chest slot.
  fn wear(&mut self, stack: Option<ItemStack>) {
    *self.player.inventory.worn_mut(PIECE) = stack;
  }

  /// The damage of the worn wings.
  fn worn(&self) -> u16 {
    let wings = self.player.inventory.equipment(CHEST);
    wings.expect("the wings are worn").damage
  }

  /// Runs `n` ticks with the input as it is.
  fn ticks(&mut self, n: usize) {
    for _ in 0..n {
      let mut blocks = BlockEntities::new();
      let mut ctx = PlayerTickContext {
        world: &mut self.world,
        block_entities: &mut blocks,
        target: None,
        entity_boxes: &[],
        rng: &mut self.rng,
        enchant_seed: 0,
      };
      self.events.extend(self.player.tick(&self.input, &mut ctx));
    }
  }

  /// Presses jump for one tick and lets it go.
  fn jump(&mut self) {
    self.input.jump = true;
    self.ticks(1);
    self.input.jump = false;
  }

  /// Starts a glide with the velocity `v`.
  fn glide(&mut self, v: Vec3) {
    self.jump();
    assert!(self.player.is_gliding(), "the glide starts");
    self.player.body.velocity = v;
  }

  /// Presses use for one tick with a rocket of `duration` in hand.
  fn fire(&mut self, duration: u8, count: u8) {
    let c = Content::get();
    let rocket = ItemStack::of(ItemKind::FireworkRocket(duration), count, c);
    *self.player.inventory.hand_mut(Hand::Main) = Some(rocket);
    (self.input.use_item, self.input.use_held) = (true, true);
    self.ticks(1);
    (self.input.use_item, self.input.use_held) = (false, false);
  }

  /// The points of the falls and crashes that hurt so far.
  fn falls(&self) -> Vec<f32> {
    let points = |event: &PlayerEvent| match event {
      PlayerEvent::Fell { points } => Some(*points),
      _ => None,
    };
    self.events.iter().filter_map(points).collect()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r558_a_press_in_the_air_starts_a_glide_and_the_ground_ends_it() {
  let mut sky = Sky::new(1.0, GameMode::Survival);
  // A key held from the ground does not count: the jump itself.
  sky.ticks(2);
  sky.input.jump = true;
  sky.ticks(4);
  assert!(!sky.player.body.on_ground && !sky.player.is_gliding());
  sky.input.jump = false;
  sky.ticks(1);
  sky.jump();
  assert!(sky.player.is_gliding());
  assert_eq!(sky.player.pose, Pose::Gliding);
  assert_eq!(sky.player.body.params.height, 0.6);
  sky.ticks(40);
  assert!(sky.player.body.on_ground && !sky.player.is_gliding());
  assert_eq!(sky.player.pose, Pose::Standing);
  assert_eq!(sky.falls(), Vec::<f32>::new(), "a low hop does not hurt");
}

#[test]
fn r558_no_glide_without_wings_that_carry() {
  let c = Content::get();
  let mut bare = Sky::new(60.0, GameMode::Survival);
  bare.wear(None);
  bare.jump();
  assert!(!bare.player.is_gliding(), "without wings");
  // 432 points: at 430 one point is left to use, at 431 none is.
  for (damage, glides) in [(430, true), (431, false)] {
    let mut sky = Sky::new(60.0, GameMode::Survival);
    let mut wings = ItemStack::of(ItemKind::Elytra, 1, c);
    wings.damage = damage;
    sky.wear(Some(wings));
    sky.jump();
    assert_eq!(sky.player.is_gliding(), glides, "at {damage}");
  }
}

#[test]
fn r558_a_second_of_gliding_costs_a_point_and_the_last_point_stays() {
  let mut sky = Sky::new(250.0, GameMode::Survival);
  sky.jump();
  sky.ticks(18);
  assert_eq!(sky.worn(), 0, "after 19 ticks");
  sky.ticks(1);
  assert_eq!(sky.worn(), 1, "after 20 ticks");
  sky.ticks(40);
  assert_eq!(sky.worn(), 3, "after 60 ticks");
  // From here the wings have one point to give.
  let wings = sky.player.inventory.worn_mut(PIECE);
  wings.as_mut().expect("worn").damage = 430;
  sky.ticks(20);
  assert_eq!(sky.worn(), 431);
  sky.ticks(1);
  assert!(!sky.player.is_gliding(), "worn out wings carry no more");
  sky.ticks(40);
  assert_eq!(sky.worn(), 431, "they never break");
}

#[test]
fn r558_unbreaking_spares_three_points_of_four() {
  let c = Content::get();
  let mut sky = Sky::new(250.0, GameMode::Survival);
  let mut wings = ItemStack::of(ItemKind::Elytra, 1, c);
  wings.enchants = vec![(Enchantment::Unbreaking, 3)];
  sky.wear(Some(wings));
  sky.jump();
  for _ in 0..8000 {
    // Held in the middle of the sky, so that the flight goes on.
    sky.player.body.pos = Vec3::new(16.5, 200.0, 100.5);
    sky.ticks(1);
  }
  let worn = sky.worn();
  assert!((70..130).contains(&worn), "{worn} points of 400");
}

#[test]
fn r558_a_creative_player_glides_for_free() {
  let mut sky = Sky::new(200.0, GameMode::Creative);
  sky.jump();
  sky.ticks(50);
  assert!(sky.player.is_gliding());
  assert_eq!(sky.worn(), 0);
  sky.fire(1, 5);
  let left = sky.player.inventory.hand(Hand::Main).map(|s| s.count);
  assert_eq!(left, Some(5), "the rocket is not used up");
  assert!(sky.player.is_boosted());
}

#[test]
fn r558_a_crash_into_a_wall_hurts_by_its_speed() {
  let mut sky = Sky::new(60.0, GameMode::Survival);
  for x in 10..24 {
    for y in 50..70 {
      sky.set(x, y, 20, BlockKind::Rock(RockKind::Stone));
    }
  }
  sky.glide(Vec3::new(0.0, 0.0, 1.5));
  while !sky.player.body.horizontal_collision {
    sky.ticks(1);
  }
  let falls = sky.falls();
  assert_eq!(falls.len(), 1, "{falls:?}");
  // The glide slows a little on its way: 10 times the speed, less 3.
  assert!((10.0..12.0).contains(&falls[0]), "{falls:?}");
  let lost = 20.0 - sky.player.health;
  assert!((lost - falls[0]).abs() < 1e-4, "lost {lost}, not {falls:?}");
  // A slow bump is free.
  let mut slow = Sky::new(60.0, GameMode::Survival);
  for y in 50..70 {
    slow.set(16, y, 5, BlockKind::Rock(RockKind::Stone));
  }
  slow.glide(Vec3::new(0.0, 0.0, 0.25));
  slow.ticks(30);
  assert!(slow.falls().is_empty(), "{:?}", slow.falls());
}

#[test]
fn r558_a_soft_landing_is_free_and_a_dive_into_the_ground_is_not() {
  let mut soft = Sky::new(12.0, GameMode::Survival);
  soft.glide(Vec3::new(0.0, 0.0, 1.2));
  while !soft.player.body.on_ground {
    soft.ticks(1);
  }
  assert_eq!(soft.falls(), Vec::<f32>::new());
  assert_eq!(soft.player.health, 20.0);
  let mut dive = Sky::new(60.0, GameMode::Survival);
  dive.input.pitch = 90.0;
  dive.glide(Vec3::ZERO);
  while !dive.player.body.on_ground {
    dive.ticks(1);
  }
  assert!(dive.player.dead, "health {}", dive.player.health);
}

#[test]
fn r558_a_glider_waits_unharmed_for_land_that_is_not_loaded() {
  let mut sky = Sky::new(60.0, GameMode::Survival);
  let edge = f64::from(16 * CHUNKS.1);
  sky.player.body.pos.z = edge - 30.0;
  sky.glide(Vec3::new(0.0, 0.0, 1.5));
  sky.ticks(80);
  assert!(sky.player.body.pos.z < edge, "left the loaded land");
  assert!(sky.falls().is_empty(), "{:?}", sky.falls());
  assert!(sky.player.is_gliding());
  // Once the land is there, the flight goes on at its old speed.
  for x in 0..CHUNKS.0 {
    for z in 0..4 {
      let pos = ChunkPos::new(x, CHUNKS.1 + z);
      let chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      sky.world.insert_chunk(chunk);
    }
  }
  sky.ticks(10);
  assert!(
    sky.player.body.pos.z > edge + 5.0,
    "{:?}",
    sky.player.body.pos
  );
}

#[test]
fn r558_a_rocket_lifts_a_glider_and_burns_out() {
  let mut sky = Sky::new(60.0, GameMode::Survival);
  sky.input.pitch = -45.0;
  sky.glide(Vec3::new(0.0, 0.0, 0.5));
  sky.fire(1, 2);
  let lit = |e: &&PlayerEvent| matches!(e, PlayerEvent::RocketLit { .. });
  assert_eq!(sky.events.iter().filter(lit).count(), 1);
  let left = sky.player.inventory.hand(Hand::Main).map(|s| s.count);
  assert_eq!(left, Some(1), "one rocket is used up");
  let mut burnt = 0;
  while sky.player.is_boosted() {
    sky.ticks(1);
    burnt += 1;
  }
  assert!((20..=31).contains(&burnt), "burnt for {burnt} ticks");
  let rise = sky.player.body.pos.y - 60.0;
  assert!(rise > 15.0, "rose only {rise}");
  let speed = sky.player.body.velocity.length();
  assert!((1.3..1.8).contains(&speed), "flies at {speed}");
}

#[test]
fn r558_a_rocket_on_foot_does_nothing() {
  let mut sky = Sky::new(1.0, GameMode::Survival);
  sky.ticks(2);
  sky.fire(3, 1);
  assert!(!sky.player.is_boosted());
  assert!(sky.player.inventory.hand(Hand::Main).is_some());
}

#[test]
fn r559_a_glider_leans_into_a_turn_and_levels_out_after_it() {
  let mut sky = Sky::new(250.0, GameMode::Survival);
  sky.glide(Vec3::new(0.0, 0.0, 1.2));
  sky.ticks(10);
  assert_eq!(sky.player.bank(1.0), 0.0, "level in straight flight");
  // To the left by 90 degrees in a second.
  let mut last = 0.0;
  for _ in 0..20 {
    sky.input.yaw -= 4.5;
    sky.ticks(1);
    let bank = sky.player.bank(1.0);
    assert!((bank - last).abs() < 8.0, "jumps from {last} to {bank}");
    assert_eq!(sky.player.bank(0.0), last);
    last = bank;
  }
  assert!((15.0..40.0).contains(&last), "leans by {last}");
  for _ in 0..60 {
    // Held in the middle of the sky, away from the edge of the land.
    sky.player.body.pos = Vec3::new(16.5, 200.0, 100.5);
    sky.ticks(1);
  }
  assert!(sky.player.bank(1.0).abs() < 1.0, "levels out");
  // And to the right, the other side goes down.
  for _ in 0..20 {
    sky.input.yaw += 4.5;
    sky.ticks(1);
  }
  assert!(sky.player.bank(1.0) < -15.0);
}

#[test]
fn r558_a_ladder_ends_a_glide_and_water_moves_it_as_water_does() {
  let mut sky = Sky::new(60.0, GameMode::Survival);
  for y in 50..70 {
    for x in 14..20 {
      sky.set(x, y, 12, BlockKind::Vine);
    }
  }
  sky.glide(Vec3::new(0.0, 0.0, 0.8));
  for _ in 0..40 {
    sky.ticks(1);
    if !sky.player.is_gliding() {
      break;
    }
  }
  assert!(!sky.player.is_gliding(), "vines end the glide");
  let mut wet = Sky::new(8.0, GameMode::Survival);
  for x in 0..32 {
    for z in 0..32 {
      for y in 1..5 {
        wet.set(x, y, z, BlockKind::Water);
      }
    }
  }
  wet.input.pitch = 60.0;
  wet.glide(Vec3::new(0.0, -0.8, 0.8));
  while !wet.player.body.in_water {
    wet.ticks(1);
  }
  wet.ticks(10);
  let speed = wet.player.body.velocity.length();
  assert!(speed < 0.3, "water holds a glider, but it moves at {speed}");
  assert!(wet.falls().is_empty());
}

#[test]
fn r558_slow_falling_holds_a_glider_up() {
  let fall = |slow: bool| {
    let mut sky = Sky::new(200.0, GameMode::Survival);
    if slow {
      let effect = EffectInstance::timed(StatusEffect::SlowFalling, 0, 2000);
      sky.player.effects.add(effect);
    }
    sky.glide(Vec3::new(0.0, 0.0, 1.0));
    sky.ticks(60);
    200.0 - sky.player.body.pos.y
  };
  let (slow, plain) = (fall(true), fall(false));
  assert!(slow < 0.4 * plain, "fell {slow} and {plain}");
}

#[test]
fn r558_use_puts_wings_on_and_takes_the_chestplate_off() {
  let c = Content::get();
  let mut sky = Sky::new(1.0, GameMode::Survival);
  sky.ticks(2);
  let wings = sky.player.inventory.worn_mut(PIECE).take();
  let plate = ItemKind::Armor(PIECE, ArmorMaterial::Iron);
  sky.wear(Some(ItemStack::of(plate, 1, c)));
  *sky.player.inventory.hand_mut(Hand::Main) = wings;
  let press = |sky: &mut Sky| {
    (sky.input.use_item, sky.input.use_held) = (true, true);
    sky.ticks(1);
    (sky.input.use_item, sky.input.use_held) = (false, false);
    sky.ticks(1);
  };
  let kind = |s: Option<&ItemStack>| s.map(|s| s.def(c).kind);
  press(&mut sky);
  let worn = sky.player.inventory.equipment(CHEST);
  assert_eq!(kind(worn), Some(ItemKind::Elytra));
  assert_eq!(kind(sky.player.inventory.hand(Hand::Main)), Some(plate));
  // A cursed piece stays on.
  let cursed = sky.player.inventory.worn_mut(PIECE);
  cursed.as_mut().expect("worn").enchants =
    vec![(Enchantment::CurseOfBinding, 1)];
  press(&mut sky);
  let worn = sky.player.inventory.equipment(CHEST);
  assert_eq!(kind(worn), Some(ItemKind::Elytra));
}
