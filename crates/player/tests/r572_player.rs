//! Faults of the player that an audit found (R572), through the player's
//! tick: the sleeper and his bed, ladders, falls into soft blocks, a
//! landing on ground that is not loaded, what each game mode may use, the
//! game rules of damage, the points of Absorption, and what a death ends.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BedPart, BlockKind, BlockStateId, Content,
  DamageSource, DamageType, DyeColor, FoodKind, ItemKind, MobKind,
  PropertyKey, RockKind, ToolKind, ToolMaterial,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
use haiku_items::{BlockEntities, Hand, ItemStack};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext, SleepState,
};
use haiku_world::{Chunk, GameRules, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The foot half of the bed.
const FOOT: BlockPos = BlockPos::new(8, 1, 8);

/// The head half of the bed, south of the foot.
const HEAD: BlockPos = BlockPos::new(8, 1, 9);

/// The cell that `press` looks into, on the floor before the player.
const BEFORE: BlockPos = BlockPos::new(8, 1, 6);

/// The stone of the floor and of the walls.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A stone floor whose top is at y 1, at night, with a player on it.
struct Room {
  /// The world: one chunk.
  world: World,
  /// The block entities of the world.
  blocks: BlockEntities,
  /// The player, who looks along +z.
  player: Player,
  /// The random stream.
  rng: Rng,
}

/// A function that switches one damage rule off.
type SwitchOff = fn(&mut GameRules);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Room {
  /// The room with a player in `mode`.
  fn new(mode: GameMode) -> Room {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    let chunk = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    world.clock.set(18_000);
    let mut room = Room {
      world,
      blocks: BlockEntities::new(),
      player: Player::new(Vec3::new(8.5, 1.0, 4.5), mode, c),
      rng: Rng::new(572),
    };
    for x in 0..16 {
      for z in 0..16 {
        room.set(BlockPos::new(x, 0, z), STONE);
      }
    }
    room
  }

  /// The room with a survival player who has just lain down in its bed.
  fn asleep() -> Room {
    let mut room = Room::new(GameMode::Survival);
    let blocks = &Content::get().blocks;
    let bed = blocks.default_state(BlockKind::Bed(DyeColor::Red));
    // Member 2 of `Direction::HORIZONTAL` is south, the way the foot
    // points to its head.
    let bed = blocks.with_value(bed, PropertyKey::HorizontalFacing, 2);
    for (cell, part) in [(FOOT, BedPart::Foot), (HEAD, BedPart::Head)] {
      let key = PropertyKey::BedPart;
      room.put(cell, blocks.with_value(bed, key, part.index()));
    }
    room.player.body.pos = Vec3::new(8.5, 1.0, 7.0);
    room
      .player
      .start_sleeping(HEAD, false, &mut room.world)
      .expect("the bed takes a sleeper at night");
    room
  }

  /// Writes `state` at `at`.
  fn put(&mut self, at: BlockPos, state: BlockStateId) {
    self
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// Sets the block at `at` to the default state of `kind`.
  fn set(&mut self, at: BlockPos, kind: BlockKind) {
    self.put(at, Content::get().blocks.default_state(kind));
  }

  /// The kind of the block at `at`.
  fn kind(&self, at: BlockPos) -> BlockKind {
    let state = self.world.block(at).expect("the chunk is loaded");
    Content::get().blocks.kind_of(state)
  }

  /// Whether the player sleeps.
  fn sleeps(&self) -> bool {
    matches!(self.player.sleep, SleepState::Asleep { .. })
  }

  /// Puts `count` of `item` in the main hand.
  fn hold(&mut self, item: ItemKind, count: u8) {
    let stack = ItemStack::of(item, count, Content::get());
    *self.player.inventory.hand_mut(Hand::Main) = Some(stack);
  }

  /// How many items the main hand holds.
  fn held(&self) -> u8 {
    let hand = self.player.inventory.hand(Hand::Main);
    hand.map_or(0, |stack| stack.count)
  }

  /// Runs one tick of `input`.
  fn tick(&mut self, input: PlayerInput) -> Vec<PlayerEvent> {
    let mut ctx = PlayerTickContext {
      world: &mut self.world,
      block_entities: &mut self.blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut self.rng,
      enchant_seed: 0,
    };
    self.player.tick(&input, &mut ctx)
  }

  /// Kills the player with a blow, and runs the tick that reports it.
  fn die(&mut self) {
    let blow = DamageSource::new(DamageType::PlayerAttack);
    let (world, rng) = (&mut self.world, &mut self.rng);
    self.player.hurt(&blow, 1000.0, world, rng);
    assert!(self.player.dead, "the blow kills");
    self.tick(PlayerInput::default());
  }
}

/// A press of the use button with the look on the cell `BEFORE`.
fn press() -> PlayerInput {
  PlayerInput {
    use_item: true,
    use_held: true,
    pitch: 40.0,
    ..PlayerInput::default()
  }
}

/// The input of a walk along +z.
fn walk() -> PlayerInput {
  PlayerInput {
    forward: 1.0,
    ..PlayerInput::default()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r572_a_sleeper_lies_still_and_uses_nothing() {
  // His eye is in the head half, so a level look meets the foot half.
  // Before R572 the use asked for a second sleep, which panicked, and the
  // held attack broke the bed under him.
  let mut room = Room::asleep();
  room.hold(ItemKind::Stick, 2);
  let at = room.player.body.pos;
  let every_button = PlayerInput {
    forward: 1.0,
    strafe: 1.0,
    jump: true,
    yaw: 180.0,
    attack: true,
    mine: true,
    use_item: true,
    use_held: true,
    hotbar: Some(3),
    drop: Some(true),
    ..PlayerInput::default()
  };
  for _ in 0..40 {
    let events = room.tick(every_button);
    assert!(events.is_empty(), "the sleeper did {events:?}");
  }
  assert!(room.sleeps());
  assert_eq!(room.player.body.pos, at, "he does not move");
  assert_eq!(room.player.body.yaw, 180.0, "he looks around");
  for half in [FOOT, HEAD] {
    assert_eq!(room.kind(half), BlockKind::Bed(DyeColor::Red));
  }
  assert_eq!(room.held(), 2, "nothing is dropped");
}

#[test]
fn r572_a_new_press_of_sneak_gets_the_sleeper_up() {
  let mut room = Room::asleep();
  let at = room.player.body.pos;
  let sneak = PlayerInput {
    sneak: true,
    ..PlayerInput::default()
  };
  // The key was down already when he used the bed.
  room.player.sneaking = true;
  room.tick(sneak);
  assert!(room.sleeps(), "a held key is no new press");
  room.tick(PlayerInput::default());
  room.tick(sneak);
  assert_eq!(room.player.sleep, SleepState::Waking { ticks: 0 });
  let head = room.world.block(HEAD).expect("the chunk is loaded");
  let blocks = &Content::get().blocks;
  assert_eq!(blocks.value(head, PropertyKey::Occupied), Some(0));
  // He takes 10 ticks to rise (L4122), and then he walks.
  for _ in 0..9 {
    room.tick(walk());
  }
  assert_eq!(room.player.sleep, SleepState::Waking { ticks: 9 });
  assert_eq!(room.player.body.pos, at, "he rises first");
  room.tick(walk());
  assert_eq!(room.player.sleep, SleepState::Awake);
  assert!(room.player.body.pos.z > at.z, "he walks again");
}

#[test]
fn r572_waking_needs_no_bed() {
  // The bed went while he slept, by a blast say. Before R572 the write
  // of its `Occupied` property panicked on the air.
  let up = SleepState::Waking { ticks: 0 };
  let mut room = Room::asleep();
  room.set(FOOT, BlockKind::Air);
  room.set(HEAD, BlockKind::Air);
  room.player.wake_up(&mut room.world);
  assert_eq!(room.player.sleep, up);
  assert_eq!(room.kind(HEAD), BlockKind::Air);
  // A bed whose chunk is not loaded.
  let bed = BlockPos::new(4000, 1, 0);
  room.player.sleep = SleepState::Asleep { bed, ticks: 100 };
  room.player.wake_up(&mut room.world);
  assert_eq!(room.player.sleep, up);
}

#[test]
fn r572_a_landing_on_ground_that_is_not_loaded_hurts_nobody() {
  // A teleport that keeps a height of half a block: he sinks to the next
  // whole height of the solid placeholder. Before R572 the landing
  // panicked, as it has no block below it.
  let mut room = Room::new(GameMode::Survival);
  room.player.body.pos = Vec3::new(3000.5, 64.5, 0.5);
  for _ in 0..20 {
    let events = room.tick(PlayerInput::default());
    assert!(events.is_empty(), "{events:?}");
  }
  assert!(room.player.body.on_ground, "he has landed");
  assert_eq!(room.player.body.pos.y, 64.0);
  assert_eq!(room.player.health, 20.0);
}

#[test]
fn r572_a_ladder_is_climbed_by_walking_into_it() {
  // Four ladders on a wall four blocks high (L4052).
  let mut room = Room::new(GameMode::Survival);
  for y in 1..=4 {
    room.set(BlockPos::new(8, y, 9), BlockKind::Ladder);
    for z in 10..16 {
      room.set(BlockPos::new(8, y, z), STONE);
    }
  }
  room.player.body.pos = Vec3::new(8.5, 1.0, 8.5);
  for _ in 0..20 {
    room.tick(walk());
  }
  let height = room.player.body.pos.y;
  assert!(height > 2.0 && height < 4.0, "he climbs: {height}");
  // Sneaking holds the place, also against the wall.
  let hold = PlayerInput {
    sneak: true,
    ..walk()
  };
  for _ in 0..10 {
    room.tick(hold);
  }
  assert_eq!(room.player.body.pos.y, height, "sneaking holds");
  let mut ticks = 0;
  while !(room.player.body.on_ground && room.player.body.pos.y > 4.9) {
    room.tick(walk());
    ticks += 1;
    let at = room.player.body.pos;
    assert!(ticks < 60, "he does not reach the top: {at:?}");
  }
  assert!((room.player.body.pos.y - 5.0).abs() < 1e-9);
}

#[test]
fn r572_a_fall_into_a_soft_block_does_not_hurt() {
  // [L1939], [L1802]: a cobweb, a berry bush and the climbable blocks
  // reset the fall. They have no top, so the body lands on the floor
  // below them, where a fall of 20 blocks costs 17 points.
  let cases = [
    (BlockKind::Air, 3.0),
    (BlockKind::Cobweb, 20.0),
    (BlockKind::SweetBerryBush, 20.0),
    (BlockKind::Ladder, 20.0),
    (BlockKind::Vine, 20.0),
  ];
  for (kind, health) in cases {
    let mut room = Room::new(GameMode::Survival);
    room.set(BlockPos::new(8, 1, 8), kind);
    room.player.body.pos = Vec3::new(8.5, 21.0, 8.5);
    let mut ticks = 0;
    while !room.player.body.on_ground {
      room.tick(PlayerInput::default());
      ticks += 1;
      assert!(ticks < 900, "{kind:?}: he does not land");
    }
    assert_eq!(room.player.health, health, "{kind:?}");
  }
}

#[test]
fn r572_only_a_mode_that_may_build_places_a_block() {
  // [L4171], [L4535].
  let cases = [
    (GameMode::Survival, true),
    (GameMode::Creative, true),
    (GameMode::Adventure, false),
    (GameMode::Spectator, false),
  ];
  for (mode, builds) in cases {
    let mut room = Room::new(mode);
    room.hold(ItemKind::Block(STONE), 2);
    room.tick(press());
    assert_eq!(room.kind(BEFORE) == STONE, builds, "{mode:?}");
  }
}

#[test]
fn r572_an_adventurer_opens_a_chest_and_uses_a_spawn_egg() {
  // He may not build, and does all else that a survival player does
  // (L4176).
  let mut room = Room::new(GameMode::Adventure);
  room.set(BEFORE, BlockKind::Chest);
  room.hold(ItemKind::Block(STONE), 2);
  room.tick(press());
  assert!(room.player.menu.is_some(), "the chest opens");
  assert_eq!(room.held(), 2);
  let mut room = Room::new(GameMode::Adventure);
  room.hold(ItemKind::SpawnEgg(MobKind::Cow), 1);
  let events = room.tick(press());
  let hatched = events
    .iter()
    .any(|event| matches!(event, PlayerEvent::SpawnEggUsed { .. }));
  assert!(hatched, "the egg is used: {events:?}");
}

#[test]
fn r572_a_spectator_uses_and_drops_nothing() {
  // [L4177]: he "cannot interact with blocks or items".
  let mut room = Room::new(GameMode::Spectator);
  room.set(BEFORE, BlockKind::Chest);
  room.hold(ItemKind::EnderPearl, 2);
  let events = room.tick(PlayerInput {
    drop: Some(true),
    ..press()
  });
  assert!(events.is_empty(), "{events:?}");
  assert!(room.player.menu.is_none(), "the chest stays shut");
  assert_eq!(room.held(), 2, "the pearls stay");
}

#[test]
fn r595_tools_armour_and_totems_are_dropped_with_control_only() {
  let one = || PlayerInput {
    drop: Some(false),
    ..PlayerInput::default()
  };
  let all = || PlayerInput {
    drop: Some(true),
    ..PlayerInput::default()
  };
  let mut room = Room::new(GameMode::Survival);
  room.hold(ItemKind::Stick, 5);
  room.tick(one());
  assert_eq!(room.held(), 4, "the key alone drops one");
  room.tick(all());
  assert_eq!(room.held(), 0, "with Control all of them go");
  let kept = [
    ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
    ItemKind::Tool(ToolKind::Sword, ToolMaterial::Wood),
    ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
    ItemKind::Bow,
    ItemKind::Elytra,
    ItemKind::TotemOfUndying,
  ];
  for kind in kept {
    room.hold(kind, 1);
    let events = room.tick(one());
    assert!(events.is_empty(), "{kind:?}: {events:?}");
    assert_eq!(room.held(), 1, "{kind:?} was dropped");
    room.tick(all());
    assert_eq!(room.held(), 0, "{kind:?} was not dropped");
  }
}

#[test]
fn r572_the_damage_rules_switch_their_damage_off() {
  // [L3972], [L4655].
  let cases: [(DamageType, SwitchOff); 6] = [
    (DamageType::Drown, |r| r.drowning_damage = false),
    (DamageType::Fall, |r| r.fall_damage = false),
    (DamageType::InFire, |r| r.fire_damage = false),
    (DamageType::OnFire, |r| r.fire_damage = false),
    (DamageType::Lava, |r| r.fire_damage = false),
    (DamageType::Freeze, |r| r.freeze_damage = false),
  ];
  for (kind, switch_off) in cases {
    for off in [false, true] {
      let mut room = Room::new(GameMode::Survival);
      if off {
        switch_off(&mut room.world.rules);
      }
      let src = DamageSource::new(kind);
      let (world, rng) = (&mut room.world, &mut room.rng);
      let out = room.player.hurt(&src, 4.0, world, rng);
      assert_eq!(out.dealt > 0.0, !off, "{kind:?}, rule off: {off}");
    }
  }
}

#[test]
fn r572_only_a_food_that_gives_absorption_raises_it() {
  // [L4934]: 4 points a level when the effect starts. The points are lost
  // to blows while the effect runs on. Before R572 the bread gave them
  // back, and an apple of level I gave the 16 of the level IV before it.
  let mut room = Room::new(GameMode::Survival);
  let meals = [
    (FoodKind::GoldenApple, 4.0),
    (FoodKind::Bread, 0.0),
    (FoodKind::GoldenApple, 4.0),
    (FoodKind::EnchantedGoldenApple, 16.0),
    (FoodKind::GoldenApple, 4.0),
  ];
  let hold = PlayerInput {
    use_held: true,
    ..PlayerInput::default()
  };
  for (food, points) in meals {
    room.player.absorption = 0.0;
    room.player.food.level = 10;
    room.hold(ItemKind::Food(food), 1);
    let mut ticks = 0;
    while room.held() > 0 {
      room.tick(hold);
      ticks += 1;
      assert!(ticks < 40, "{food:?} is not eaten");
    }
    let effect = haiku_content::StatusEffect::Absorption;
    let running = room.player.effects.get(effect);
    assert!(running.is_some(), "{food:?}: the effect runs");
    assert_eq!(room.player.absorption, points, "{food:?}");
  }
}

#[test]
fn r572_a_death_ends_the_meal_and_the_break_under_way() {
  // The session sounds both on every tick that finds them, also while the
  // death screen is up.
  let mut room = Room::new(GameMode::Survival);
  room.hold(ItemKind::Food(FoodKind::Apple), 2);
  room.player.food.level = 10;
  let hold = PlayerInput {
    use_held: true,
    ..PlayerInput::default()
  };
  for _ in 0..5 {
    room.tick(hold);
  }
  assert!(room.player.using.is_some(), "he eats");
  room.die();
  assert!(room.player.using.is_none(), "a dead man does not eat");
  let mut room = Room::new(GameMode::Survival);
  // A stone at the height of the eye.
  room.set(BlockPos::new(8, 2, 6), STONE);
  let mine = PlayerInput {
    mine: true,
    ..PlayerInput::default()
  };
  for _ in 0..5 {
    room.tick(mine);
  }
  assert!(room.player.mining.is_some(), "he mines");
  room.die();
  assert!(room.player.mining.is_none(), "a dead man does not mine");
}
