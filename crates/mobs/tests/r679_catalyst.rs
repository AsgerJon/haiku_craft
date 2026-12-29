//! What a creature leaves when it dies near a sculk catalyst (the second
//! playtest report of the owner, 28 December 2026, issue 5; R679): no orbs,
//! and one block of sculk for each point, whatever killed it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DamageSource, DamageType, MobKind,
  RockKind, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3, CHUNK_WIDTH,
};
use haiku_mobs::{EntityKind, EntityStore, MobTickContext, SpawnReason};
use haiku_player::{GameMode, Player};
use haiku_world::{Chunk, SetBlockFlags, World, WorldEvent};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The one chunk of a scene.
const CHUNK: ChunkPos = ChunkPos::new(0, 0);

/// The cell of the catalyst, on the floor at layer 0.
const CATALYST: BlockPos = BlockPos::new(8, 1, 4);

/// Where the creatures die: 4 blocks from the middle of the catalyst.
const SPOT: Vec3 = Vec3::new(4.5, 1.0, 4.5);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One finished chunk with a floor at layer 0 and a catalyst on it, a player
/// in a corner of it, and the creatures.
struct Scene {
  /// The world.
  world: World,
  /// The player.
  player: Player,
  /// The entities.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Scene {
  /// The scene on a floor of `floor`, drawn from `seed`.
  fn new(floor: BlockKind, seed: u64) -> Scene {
    let c = Content::get();
    let mut world = World::new(679, Rng::new(seed), c);
    world.insert_chunk(Chunk::new(CHUNK, DimensionHeights::OVERWORLD));
    let mut set = |at: BlockPos, kind: BlockKind| {
      world
        .set_block(at, state(kind), SetBlockFlags::RAW)
        .expect("the chunk is loaded");
    };
    for x in 0..CHUNK_WIDTH {
      for z in 0..CHUNK_WIDTH {
        set(BlockPos::new(x, 0, z), floor);
      }
    }
    set(CATALYST, BlockKind::SculkCatalyst);
    world.finish_chunk(CHUNK);
    let corner = Vec3::new(14.5, 1.0, 14.5);
    Scene {
      world,
      player: Player::new(corner, GameMode::Survival, c),
      store: EntityStore::new(c),
      rng: Rng::new(seed),
    }
  }

  /// Has a creature of `kind` die at `feet` of `src`.
  fn kill(&mut self, kind: MobKind, feet: Vec3, src: &DamageSource) {
    let why = SpawnReason::Command;
    let id = self
      .store
      .summon(kind, feet, why, &self.world, &mut self.rng)
      .expect("the spot is free");
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &[CHUNK],
      live: &[CHUNK],
      rng: &mut self.rng,
    };
    let outcome = self.store.hurt(id, src, 1_000.0, &mut ctx);
    assert!(outcome.expect("a hit").killed, "{kind:?}");
    self.store.remove(id);
  }

  /// The points in the orbs that lie about.
  fn orbs(&self) -> u32 {
    let ids = self.store.ids().into_iter();
    ids
      .filter_map(|id| match self.store.get(id).map(|e| &e.kind) {
        Some(EntityKind::ExperienceOrb(orb)) => Some(orb.value),
        _ => None,
      })
      .sum()
  }

  /// The blocks of sculk that the deaths so far have made, the sensors and
  /// the shriekers among them.
  fn sculk(&mut self) -> u32 {
    let events = self.world.settle_sculk();
    let tops = events
      .iter()
      .filter(|e| matches!(e, WorldEvent::SculkTopGrows { .. }));
    let mut count = tops.count();
    for x in 0..CHUNK_WIDTH {
      for z in 0..CHUNK_WIDTH {
        let now = self.world.block(BlockPos::new(x, 0, z));
        count += usize::from(now == Some(state(BlockKind::Sculk)));
      }
    }
    u32::try_from(count).expect("a floor has 256 blocks")
  }
}

/// The default state of `kind`.
fn state(kind: BlockKind) -> BlockStateId {
  Content::get().blocks.default_state(kind)
}

/// A blow of the player.
fn by_the_player() -> DamageSource {
  DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true)
}

/// A death that nobody made.
fn by_hunger() -> DamageSource {
  DamageSource::new(DamageType::Starve)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r679_no_orbs_fall_near_a_catalyst_and_sculk_grows_for_each_point() {
  let stone = BlockKind::Rock(RockKind::Stone);
  for src in [by_the_player(), by_hunger()] {
    for (kind, least, most) in [
      (MobKind::Creeper, 5, 5),
      (MobKind::Vex, 3, 3),
      (MobKind::Pig, 1, 3),
      (MobKind::IronGolem, 0, 0),
    ] {
      let mut scene = Scene::new(stone, 1);
      scene.kill(kind, SPOT, &src);
      assert_eq!(scene.orbs(), 0, "{kind:?}");
      let blooms = scene.world.blooms();
      assert_eq!(blooms.len(), 1, "{kind:?}");
      assert_eq!(blooms[0].at, CATALYST);
      let grown = scene.sculk();
      assert!((least..=most).contains(&grown), "{kind:?}: {grown}");
    }
  }
}

#[test]
fn r679_on_planks_nothing_grows_and_no_orbs_fall_either() {
  let mut scene = Scene::new(BlockKind::Planks(WoodType::Oak), 2);
  for _ in 0..5 {
    scene.kill(MobKind::Creeper, SPOT, &by_the_player());
  }
  assert_eq!((scene.orbs(), scene.sculk()), (0, 0));
}

#[test]
fn r679_farther_than_8_blocks_away_the_orbs_fall_as_ever() {
  let mut scene = Scene::new(BlockKind::Rock(RockKind::Stone), 3);
  let far = Vec3::new(8.5, 1.0, 12.6);
  scene.kill(MobKind::Creeper, far, &by_hunger());
  assert_eq!(scene.orbs(), 0, "nobody has the credit for it");
  scene.kill(MobKind::Creeper, far, &by_the_player());
  assert_eq!((scene.orbs(), scene.sculk()), (5, 0));
  assert!(scene.world.blooms().is_empty());
}
