//! The faults a review found in the flight on wings (R564, after R558 and
//! R559), each through the player's tick: who may glide, what a use press
//! puts on, the bank of a dead glider, and a rocket at the landing.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorPiece, BlockKind, Content, ContentCodec, DamageSource, DamageType,
  DecodeContext, HeadKind, ItemKind, RockKind,
};
use haiku_core::{
  BinReader, BinWriter, BlockPos, ChunkPos, DimensionHeights, Rng, Vec3,
};
use haiku_items::{BlockEntities, EquipmentSlot, Hand, ItemStack};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext, SleepState,
};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks of the sky in each direction, the second along the flight.
const CHUNKS: (i32, i32) = (2, 4);

/// The slot that wings are worn in.
const CHEST: EquipmentSlot = EquipmentSlot::Chest;

/// The slot that a head is worn in.
const HEAD: EquipmentSlot = EquipmentSlot::Head;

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
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 * CHUNKS.0 {
      for z in 0..16 * CHUNKS.1 {
        world
          .set_block(BlockPos::new(x, 0, z), stone, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
      }
    }
    let mut player = Player::new(Vec3::new(16.5, y, 4.5), mode, c);
    *player.inventory.worn_mut(ArmorPiece::Chestplate) =
      Some(ItemStack::of(ItemKind::Elytra, 1, c));
    Sky {
      world,
      player,
      rng: Rng::new(564),
      input: PlayerInput::default(),
      events: Vec::new(),
    }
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

  /// Puts `count` of `kind` in the main hand.
  fn hold(&mut self, kind: ItemKind, count: u8) {
    let stack = ItemStack::of(kind, count, Content::get());
    *self.player.inventory.hand_mut(Hand::Main) = Some(stack);
  }

  /// Presses use for one tick and lets it go.
  fn press_use(&mut self) {
    (self.input.use_item, self.input.use_held) = (true, true);
    self.ticks(1);
    (self.input.use_item, self.input.use_held) = (false, false);
  }

  /// What the main hand holds, and how many.
  fn held(&self) -> Option<(ItemKind, u8)> {
    let stack = self.player.inventory.hand(Hand::Main)?;
    Some((stack.def(Content::get()).kind, stack.count))
  }

  /// What is worn in `slot`.
  fn worn(&self, slot: EquipmentSlot) -> Option<ItemKind> {
    let stack = self.player.inventory.equipment(slot)?;
    Some(stack.def(Content::get()).kind)
  }

  /// How many rockets were lit so far.
  fn lit(&self) -> usize {
    let lit = |e: &&PlayerEvent| matches!(e, PlayerEvent::RocketLit { .. });
    self.events.iter().filter(lit).count()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r564_a_sleeper_and_a_spectator_start_no_glide() {
  // glide-3. A sleeper who is in the air, as after a jump out of bed.
  let mut asleep = Sky::new(60.0, GameMode::Survival);
  asleep.player.sleep = SleepState::Asleep {
    bed: BlockPos::new(16, 60, 4),
    ticks: 0,
  };
  asleep.jump();
  assert!(!asleep.player.is_gliding(), "a sleeper glides");
  // Awake, the same press starts the glide.
  let mut awake = Sky::new(60.0, GameMode::Survival);
  awake.jump();
  assert!(awake.player.is_gliding());
  // The double tap that ends the flight of a spectator is a new press of
  // jump in the air, with the flight off.
  let mut ghost = Sky::new(60.0, GameMode::Spectator);
  assert!(ghost.player.abilities.flying, "a spectator starts flying");
  ghost.input.toggle_flight = true;
  ghost.jump();
  ghost.input.toggle_flight = false;
  assert!(!ghost.player.abilities.flying, "the flight is off");
  assert!(!ghost.player.is_gliding(), "a spectator glides");
  ghost.ticks(25);
  let wings = ghost.player.inventory.equipment(CHEST);
  assert_eq!(wings.map(|s| s.damage), Some(0), "the wings wear");
}

#[test]
fn r564_a_spectator_puts_nothing_on_from_the_hand() {
  // glide-4. The wings are in the hand, and the chest slot is free.
  let c = Content::get();
  let mut ghost = Sky::new(1.0, GameMode::Spectator);
  *ghost.player.inventory.worn_mut(ArmorPiece::Chestplate) = None;
  ghost.hold(ItemKind::Elytra, 1);
  ghost.press_use();
  assert_eq!(ghost.worn(CHEST), None, "a spectator put wings on");
  assert_eq!(ghost.held(), Some((ItemKind::Elytra, 1)));
  let put_on = |e: &PlayerEvent| matches!(e, PlayerEvent::Equipped { .. });
  assert!(!ghost.events.iter().any(put_on));
  // In survival the same press puts them on.
  let mut alive = Sky::new(1.0, GameMode::Survival);
  alive.ticks(2);
  let wings = alive.player.inventory.worn_mut(ArmorPiece::Chestplate).take();
  assert_eq!(wings.map(|s| s.def(c).kind), Some(ItemKind::Elytra));
  alive.hold(ItemKind::Elytra, 1);
  alive.press_use();
  assert_eq!(alive.worn(CHEST), Some(ItemKind::Elytra));
  assert_eq!(alive.held(), None);
}

#[test]
fn r564_use_puts_one_head_on_and_no_stack_of_heads() {
  // glide-5. The rows of the heads name no use, and a head is worn.
  let zombie = ItemKind::Head(HeadKind::Zombie);
  let creeper = ItemKind::Head(HeadKind::Creeper);
  let mut sky = Sky::new(1.0, GameMode::Survival);
  sky.ticks(2);
  // A stack stays in the hand: its place there is taken.
  sky.hold(zombie, 2);
  sky.press_use();
  assert_eq!(sky.worn(HEAD), None);
  assert_eq!(sky.held(), Some((zombie, 2)));
  // One head goes on.
  sky.hold(zombie, 1);
  sky.press_use();
  assert_eq!(sky.worn(HEAD), Some(zombie), "the head is not put on");
  assert_eq!(sky.held(), None);
  let put_on = PlayerEvent::Equipped { kind: zombie };
  assert!(sky.events.contains(&put_on));
  // Another head takes its place, and the first comes into the hand.
  sky.hold(creeper, 1);
  sky.press_use();
  assert_eq!(sky.worn(HEAD), Some(creeper));
  assert_eq!(sky.held(), Some((zombie, 1)));
  assert_eq!(sky.worn(CHEST), Some(ItemKind::Elytra), "the wings stay");
}

#[test]
fn r564_a_dead_glider_is_level() {
  // glide-6. A turn to the left by 4.5 degrees a tick banks the glider.
  let mut sky = Sky::new(200.0, GameMode::Survival);
  sky.glide(Vec3::new(0.0, 0.0, 1.2));
  for _ in 0..12 {
    sky.input.yaw -= 4.5;
    sky.ticks(1);
  }
  let lean = sky.player.bank(1.0);
  assert!(lean > 5.0, "leans by {lean}");
  assert!(sky.player.bank(0.0) > 5.0);
  let src = DamageSource::new(DamageType::GenericKill);
  let (world, rng) = (&mut sky.world, &mut sky.rng);
  let outcome = sky.player.hurt(&src, f32::MAX, world, rng);
  assert!(outcome.killed && sky.player.dead);
  // The tick of a dead player eases the bank no more.
  for _ in 0..3 {
    for partial in [0.0, 0.5, 1.0] {
      assert_eq!(sky.player.bank(partial), 0.0, "tilted at {partial}");
    }
    sky.ticks(1);
  }
}

#[test]
fn r564_a_rocket_in_the_tick_of_the_landing_is_kept() {
  // glide-7. The glider is a tenth of a block over the floor, whose top
  // is at y 1, and falls faster than that: the move of the tick lands.
  let mut sky = Sky::new(60.0, GameMode::Survival);
  sky.glide(Vec3::new(0.0, -0.4, 0.3));
  sky.player.body.pos.y = 1.1;
  sky.hold(ItemKind::FireworkRocket(1), 2);
  sky.press_use();
  assert!(sky.player.body.on_ground, "landed in the tick of the use");
  assert!(sky.player.is_gliding(), "the flag falls a tick later");
  assert_eq!(sky.held(), Some((ItemKind::FireworkRocket(1), 2)));
  assert_eq!(sky.lit(), 0, "a rocket was lit at the landing");
  assert!(!sky.player.is_boosted());
  sky.ticks(1);
  assert!(!sky.player.is_gliding());
  // In the air the same press lights one.
  let mut high = Sky::new(60.0, GameMode::Survival);
  high.glide(Vec3::new(0.0, -0.4, 0.3));
  high.hold(ItemKind::FireworkRocket(1), 2);
  high.press_use();
  assert_eq!(high.held(), Some((ItemKind::FireworkRocket(1), 1)));
  assert_eq!(high.lit(), 1);
  assert!(high.player.is_boosted());
}

#[test]
fn r564_end_glide_ends_the_glide_and_puts_the_rockets_out() {
  // glide-2, the part of the player: see the test of `place_player` in
  // the game crate for the change of dimension.
  let mut sky = Sky::new(200.0, GameMode::Survival);
  sky.glide(Vec3::new(0.0, 0.0, 0.5));
  sky.hold(ItemKind::FireworkRocket(3), 1);
  sky.press_use();
  assert!(sky.player.is_boosted(), "the rocket burns");
  sky.player.end_glide();
  assert!(!sky.player.is_gliding() && !sky.player.is_boosted());
  // A save made before his next tick does not bring the glide back.
  let c = Content::get();
  let mut w = BinWriter::new();
  ContentCodec::encode(&sky.player, &mut w, c);
  let bytes = w.into_bytes();
  let mut r = BinReader::new(&bytes);
  let mut ctx = DecodeContext::new(c);
  let loaded = <Player as ContentCodec>::decode(&mut r, &mut ctx)
    .expect("the record loads");
  assert!(!loaded.is_gliding(), "the load brings the glide back");
  // At rest, the next tick is a fall, with no pull along the look.
  sky.player.body.velocity = Vec3::ZERO;
  sky.ticks(1);
  assert!(!sky.player.is_gliding());
  let v = sky.player.body.velocity;
  assert!(v.horizontal_length() < 1e-6 && v.y < 0.0, "moves at {v:?}");
}
