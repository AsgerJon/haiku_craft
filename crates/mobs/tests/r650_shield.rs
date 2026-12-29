//! R650: what creatures, arrows and blasts do to a raised shield (spec
//! 6.4, 10.5).
//!
//! Each scenario stands the player on a flat floor with his shield up, and
//! ticks the store as the session does.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockKind, Content, DamageSource, DamageType, ItemKind, ItemUse,
  MobKind, RockKind, ToolKind, ToolMaterial,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3, CHUNK_WIDTH,
};
use haiku_items::{EquipmentSlot, Hand, ItemStack};
use haiku_mobs::{
  Arrow, Entity, EntityKind, EntityStore, MobTickContext, SpawnReason,
};
use haiku_player::{Body, GameMode, GuardCue, ItemUseState, Player};
use haiku_world::{
  Chunk, Explosion, ExplosionInteraction, SetBlockFlags, World,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunk every scenario runs in.
const HOME: ChunkPos = ChunkPos::new(0, 0);

/// The height of the floor's top face.
const FLOOR_Y: f64 = 64.0;

/// Ticks of midnight, so that nothing burns.
const MIDNIGHT: u64 = 18_000;

/// The yaw of a look along +x.
const EAST: f32 = -90.0;

/// The yaw of a look along -x.
const WEST: f32 = 90.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A flat world with a player whose shield is up, and what flies at him.
struct Bout {
  /// The world.
  world: World,
  /// The player.
  player: Player,
  /// The creatures and the arrows.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A flat plains chunk with a stone floor whose top face is at y 64.
fn flat_world() -> World {
  let content = Content::get();
  let mut world = World::new(1, Rng::new(1), content);
  let mut chunk = Chunk::new(HOME, DimensionHeights::OVERWORLD);
  for cz in 0..4 {
    for cx in 0..4 {
      chunk.set_biome(cx, cz, Biome::Plains);
    }
  }
  world.insert_chunk(chunk);
  let stone = content
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone));
  for z in 0..CHUNK_WIDTH {
    for x in 0..CHUNK_WIDTH {
      for y in [62, 63] {
        world
          .set_block(BlockPos::new(x, y, z), stone, SetBlockFlags::DEFAULT)
          .expect("the cell lies in the loaded chunk");
      }
    }
  }
  world.finish_chunk(HOME);
  world.spawn = BlockPos::new(1000, 64, 1000);
  world.clock.set(MIDNIGHT);
  world
}

impl Bout {
  /// A survival player at (4.5, 64, 8.5) who looks along `yaw`, with a
  /// shield in the off hand that has been up for five ticks.
  fn new(yaw: f32) -> Bout {
    let c = Content::get();
    let feet = Vec3::new(4.5, FLOOR_Y, 8.5);
    let mut player = Player::new(feet, GameMode::Survival, c);
    player.body.yaw = yaw;
    *player.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Shield, 1, c));
    player.using = Some(ItemUseState {
      hand: Hand::Off,
      item: c.items.id(ItemKind::Shield),
      ticks: 5,
      kind: ItemUse::Block,
    });
    Bout {
      world: flat_world(),
      player,
      store: EntityStore::new(c),
      rng: Rng::new(650),
    }
  }

  /// Calls `act` with the store and the context of a tick.
  fn with(
    &mut self,
    act: impl FnOnce(&mut EntityStore, &mut MobTickContext<'_>),
  ) {
    let ticking = [HOME];
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng: &mut self.rng,
    };
    act(&mut self.store, &mut ctx);
  }

  /// One tick of the store.
  fn tick(&mut self) {
    self.with(|store, ctx| {
      store.tick(ctx);
    });
  }

  /// Shoots a burning arrow of a creature at the player, from 5 blocks to
  /// the east of him, which may be picked up.
  fn shoot(&mut self) -> EntityId {
    let arrow = Arrow::new(Some(EntityId(900)), false, false, true, true);
    let from = Vec3::new(9.5, FLOOR_Y + 1.0, 8.5);
    let mut body = Body::new(from, Arrow::body_params());
    body.velocity = Vec3::new(-1.6, 0.0, 0.0);
    self.store.spawn(EntityKind::Arrow(arrow), body, SpawnReason::Command)
  }

  /// The entity `id`.
  fn entity(&mut self, id: EntityId) -> &mut Entity {
    self.store.get_mut(id).expect("it is in the store")
  }

  /// A zombie with `held` in its hand that stands 1.5 blocks to the east of
  /// the player, within its reach.
  fn zombie(&mut self, held: Option<ItemKind>) -> EntityId {
    let c = Content::get();
    let far = Vec3::new(13.5, FLOOR_Y, 8.5);
    let id = self
      .store
      .summon(
        MobKind::Zombie,
        far,
        SpawnReason::Command,
        &self.world,
        &mut self.rng,
      )
      .expect("the spot is free");
    for _ in 0..3 {
      self.tick();
    }
    let entity = self.entity(id);
    let near = Vec3::new(6.0, FLOOR_Y, 8.5);
    entity.body.pos = near;
    entity.body.prev_pos = near;
    entity.body.velocity = Vec3::ZERO;
    let EntityKind::Mob(mob) = &mut entity.kind else {
      panic!("a zombie is a mob");
    };
    let held = held.map(|kind| ItemStack::of(kind, 1, c));
    mob.equip(EquipmentSlot::Mainhand, held, c);
    id
  }

  /// Ticks until the shield is heard, and returns what is heard.
  fn next_cue(&mut self) -> GuardCue {
    for _ in 0..10 {
      self.tick();
      if let Some(cue) = self.player.take_guard_cue() {
        return cue;
      }
    }
    panic!("nothing struck the shield");
  }

  /// Sets off a blast of radius 2 that nobody made, 2 blocks to the east of
  /// the player.
  fn blast(&mut self) {
    let plan = self.world.plan_explosion(Explosion {
      center: Vec3::new(6.5, FLOOR_Y + 0.9, 8.5),
      radius: 2.0,
      fire: false,
      interaction: ExplosionInteraction::Keep,
      source: DamageSource::new(DamageType::Explosion),
    });
    self.with(|store, ctx| store.explode_entities(&plan, ctx));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r650_a_blocked_arrow_bounces_falls_and_is_picked_up() {
  let c = Content::get();
  let mut bout = Bout::new(EAST);
  let id = bout.shoot();
  assert_eq!(bout.next_cue(), GuardCue::Stopped);
  assert_eq!(bout.player.health, 20.0);
  assert_eq!(bout.player.body.velocity, Vec3::ZERO, "he is not pushed");
  assert_eq!(bout.player.body.fire_ticks, 0, "he does not burn");
  let way = bout.entity(id).body.velocity;
  assert!(way.x > 0.1 && way.x < 0.2, "a tenth of its speed: {way:?}");
  // It falls to the ground a little before him, and strikes nobody.
  for _ in 0..30 {
    bout.tick();
  }
  assert_eq!(bout.player.take_guard_cue(), None, "it struck again");
  let at = bout.entity(id).body.pos;
  assert!((5.0..7.0).contains(&at.x), "it lies at {at:?}");
  let EntityKind::Arrow(arrow) = &bout.entity(id).kind else {
    panic!("it is an arrow");
  };
  assert!(arrow.spent && arrow.stuck.is_some(), "{arrow:?}");
  // It was one to be picked up, and so it is.
  bout.player.body.pos = Vec3::new(at.x, FLOOR_Y, at.z);
  bout.tick();
  let plain = c.items.id(ItemKind::Arrow);
  assert_eq!(bout.player.inventory.count(plain), 1);
  assert!(bout.store.get(id).is_none(), "it is in the inventory");
}

#[test]
fn r650_an_arrow_from_behind_strikes_and_pushes_along_its_path() {
  let mut bout = Bout::new(WEST);
  let id = bout.shoot();
  for _ in 0..6 {
    bout.tick();
  }
  assert!(bout.player.health < 20.0, "the shield is before him");
  assert!(bout.store.get(id).is_none(), "the arrow is used up");
  assert!(bout.player.body.velocity.x < -0.1, "on along its way (L4740)");
  assert!(bout.player.body.fire_ticks > 0, "it burns him");
  assert_eq!(bout.player.take_guard_cue(), None);
}

#[test]
fn r650_a_creature_is_thrown_back_from_the_shield_that_it_strikes() {
  let mut bout = Bout::new(EAST);
  let id = bout.zombie(None);
  assert_eq!(bout.next_cue(), GuardCue::Stopped);
  assert_eq!(bout.player.health, 20.0);
  assert_eq!(bout.player.body.velocity, Vec3::ZERO, "he is not pushed");
  assert_eq!(bout.player.cooldown_share(ItemKind::Shield), 0.0);
  assert!(bout.player.using.is_some(), "the shield stays up");
  let from = bout.entity(id).body.pos.x;
  for _ in 0..6 {
    bout.tick();
  }
  let thrown = bout.entity(id).body.pos.x - from;
  // A plain hurt throws it 1.7 blocks far (R546).
  assert!((0.1..1.3).contains(&thrown), "it was thrown {thrown}");
}

#[test]
fn r650_a_creature_with_an_axe_puts_the_shield_out_of_use() {
  // [L2546]. No creature comes with an axe, so one is given one here.
  let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron);
  let mut bout = Bout::new(EAST);
  bout.zombie(Some(axe));
  assert_eq!(bout.next_cue(), GuardCue::Broke);
  assert_eq!(bout.player.health, 20.0, "this blow was still stopped");
  assert!(bout.player.using.is_none(), "it sinks");
  assert_eq!(bout.player.cooldown_share(ItemKind::Shield), 1.0);
  // A sword does nothing of the kind.
  let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
  let mut bout = Bout::new(EAST);
  bout.zombie(Some(sword));
  assert_eq!(bout.next_cue(), GuardCue::Stopped);
  assert_eq!(bout.player.cooldown_share(ItemKind::Shield), 0.0);
}

#[test]
fn r650_a_blast_from_before_him_neither_hurts_nor_pushes() {
  let mut before = Bout::new(EAST);
  before.blast();
  assert_eq!(before.player.health, 20.0);
  assert_eq!(before.player.body.velocity, Vec3::ZERO);
  assert_eq!(before.player.take_guard_cue(), Some(GuardCue::Stopped));
  let mut behind = Bout::new(WEST);
  behind.blast();
  assert!(behind.player.health < 20.0);
  assert!(behind.player.body.velocity.x < -0.05, "to the west, away");
  assert_eq!(behind.player.take_guard_cue(), None);
}
