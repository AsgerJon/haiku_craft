//! The gravity of the End, as it pulls at everything but the player
//! (R626): the owner asked for a slightly lower one, and for falls that do
//! not hurt there. Everywhere else nothing changes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, ItemKind, MobKind, RockKind, ThrownKind,
  WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionType, EntityId, Rng, Vec3, CHUNK_WIDTH,
};
use haiku_items::ItemStack;
use haiku_mobs::{EntityKind, EntityStore, MobTickContext, SpawnReason};
use haiku_player::{GameMode, Player};
use haiku_world::{Chunk, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The one chunk of a scene.
const CHUNK: ChunkPos = ChunkPos::new(0, 0);

/// The height of the feet on the floor.
const GROUND: f64 = 1.0;

/// The speed of everything that falls, to the side. A flight without any
/// length has no way to look for a block on.
const ASIDE: Vec3 = Vec3::new(0.1, 0.0, 0.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One chunk of a dimension with a stone floor at layer 0, a player in a
/// corner of it, and what falls.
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
  /// The scene in `dimension`.
  fn new(dimension: DimensionType) -> Scene {
    let c = Content::get();
    let heights = dimension.heights;
    let mut world = World::new_in(dimension, 626, Rng::new(626), c);
    world.insert_chunk(Chunk::new(CHUNK, heights));
    let corner = Vec3::new(14.5, GROUND, 14.5);
    let mut scene = Scene {
      world,
      player: Player::new(corner, GameMode::Survival, c),
      store: EntityStore::new(c),
      rng: Rng::new(626),
    };
    scene.fill(0, BlockKind::Rock(RockKind::Stone));
    scene
  }

  /// Fills the layer `y` of the chunk with `kind`.
  fn fill(&mut self, y: i32, kind: BlockKind) {
    for x in 0..CHUNK_WIDTH {
      for z in 0..CHUNK_WIDTH {
        self
          .world
          .set_block(BlockPos::new(x, y, z), state(kind), SetBlockFlags::RAW)
          .expect("the chunk is loaded");
      }
    }
  }

  /// Calls `act` with the store and a context of this scene.
  fn with<T>(
    &mut self,
    act: impl FnOnce(&mut EntityStore, &mut MobTickContext<'_>) -> T,
  ) -> T {
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &[CHUNK],
      live: &[CHUNK],
      rng: &mut self.rng,
    };
    act(&mut self.store, &mut ctx)
  }

  /// Runs `ticks` ticks of the entities.
  fn run(&mut self, ticks: u32) {
    for _ in 0..ticks {
      self.with(|store, ctx| store.tick(ctx));
    }
  }

  /// A pig with its feet at `feet`.
  fn pig(&mut self, feet: Vec3) -> EntityId {
    let why = SpawnReason::Command;
    self
      .store
      .summon(MobKind::Pig, feet, why, &self.world, &mut self.rng)
      .expect("the spot is free")
  }

  /// The id of the entity that was added last.
  fn last(&self) -> EntityId {
    *self.store.ids().last().expect("something was added")
  }

  /// One of each kind of thing that falls, high over the floor and too far
  /// from one another to meet, with its name.
  fn falling(&mut self) -> Vec<(&'static str, EntityId)> {
    let spot = |n: i32| {
      let (row, column) = (n / 3, n % 3);
      let (x, z) = (f64::from(column) * 5.0, f64::from(row) * 3.0);
      Vec3::new(2.5 + x, 100.0, 1.5 + z)
    };
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    let thrown = |store: &mut EntityStore, kind: ThrownKind, n: i32| {
      store.shoot_thrown(kind, spot(n), ASIDE)
    };
    let tnt = BlockPos::containing(spot(7));
    let Scene { store, rng, .. } = self;
    let mut out = vec![
      ("an item", store.throw_item(stick, spot(0), ASIDE, None)),
      ("an arrow", store.shoot_arrow(spot(1), ASIDE, false, None)),
      ("a pearl", store.shoot_pearl(spot(2), ASIDE)),
      ("a snowball", thrown(store, ThrownKind::Snowball, 3)),
      ("an egg", thrown(store, ThrownKind::Egg, 4)),
      ("a bottle", thrown(store, ThrownKind::ExperienceBottle, 5)),
      ("a boat", store.set_boat(WoodType::Oak, spot(6), 0.0)),
      ("TNT", store.prime_tnt(tnt, false, rng)),
    ];
    store.drop_xp(spot(8), 1);
    out.push(("an orb", self.last()));
    let sand = state(BlockKind::Sand);
    let cell = BlockPos::containing(spot(9));
    self.with(|store, ctx| store.on_falling_block(cell, sand, ctx));
    out.push(("a falling block", self.last()));
    let pig = self.pig(spot(10));
    out.push(("a creature", pig));
    for &(name, id) in &out {
      let entity = self.store.get_mut(id).expect(name);
      entity.body.velocity = ASIDE;
    }
    out
  }
}

/// The default state of `kind`.
fn state(kind: BlockKind) -> BlockStateId {
  Content::get().blocks.default_state(kind)
}

/// The speed down of one of each kind of thing in `dimension`, 10 ticks
/// after it was let go.
fn speeds(dimension: DimensionType) -> Vec<(&'static str, f64)> {
  let mut scene = Scene::new(dimension);
  let falling = scene.falling();
  scene.run(10);
  let speed = |(name, id): (&'static str, EntityId)| {
    let entity = scene.store.get(id).expect(name);
    (name, -entity.body.velocity.y)
  };
  falling.into_iter().map(speed).collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r626_everything_falls_a_fifth_slower_in_the_end() {
  let home = speeds(DimensionType::OVERWORLD);
  let nether = speeds(DimensionType::NETHER);
  let end = speeds(DimensionType::END);
  assert_eq!(home.len(), 11);
  for ((home, nether), end) in home.iter().zip(&nether).zip(&end) {
    let name = home.0;
    assert!(home.1 > 0.2, "{name} falls at {}", home.1);
    assert_eq!(nether.1.to_bits(), home.1.to_bits(), "{name}: the Nether");
    let off = end.1 - 0.8 * home.1;
    assert!(off.abs() < 1e-12, "{name}: {} at home, {}", home.1, end.1);
  }
  // Two by the figures of the spec: 0.04 with the drag after the pull
  // (L3816), and 0.05 with the drag before it (L3838).
  let kept = |drag: f64| (1.0 - drag.powi(10)) / (1.0 - drag);
  assert!((home[0].1 - 0.04 * 0.98 * kept(0.98)).abs() < 1e-12);
  assert!((home[1].1 - 0.05 * kept(0.99)).abs() < 1e-12);
}

#[test]
fn r626_a_creature_takes_no_harm_from_a_fall_in_the_end() {
  // A fall of 9.5 blocks costs 7 of the 10 points of a pig (L1939).
  for (dimension, health) in [
    (DimensionType::OVERWORLD, 3.0),
    (DimensionType::NETHER, 3.0),
    (DimensionType::END, 10.0),
  ] {
    let mut scene = Scene::new(dimension);
    let pig = scene.pig(Vec3::new(8.5, GROUND + 9.5, 8.5));
    scene.run(30);
    let entity = scene.store.get(pig).expect("the pig lives");
    assert!(entity.body.on_ground, "it is at {:?}", entity.body.pos);
    let EntityKind::Mob(mob) = &entity.kind else {
      panic!("a pig is a creature");
    };
    assert_eq!(mob.health, health);
  }
}

#[test]
fn r626_a_pearl_costs_nothing_where_no_fall_hurts() {
  // "5 fall damage on arrival" (L3843).
  for (dimension, health) in [
    (DimensionType::OVERWORLD, 15.0),
    (DimensionType::NETHER, 15.0),
    (DimensionType::END, 20.0),
  ] {
    let mut scene = Scene::new(dimension);
    let down = Vec3::new(0.0, -1.0, 0.0);
    scene.store.shoot_pearl(Vec3::new(4.5, 3.0, 4.5), down);
    scene.run(4);
    assert!(scene.store.is_empty(), "the pearl landed");
    let off = scene.player.body.pos - Vec3::new(4.5, GROUND, 4.5);
    assert!(off.length() < 0.01, "it took him along, but for {off:?}");
    assert_eq!(scene.player.health, health);
  }
}

#[test]
fn r626_a_boat_floats_as_deep_in_the_water_of_the_end() {
  let rests = |dimension: DimensionType| {
    let mut scene = Scene::new(dimension);
    for y in 1..=4 {
      scene.fill(y, BlockKind::Water);
    }
    let feet = Vec3::new(8.5, 6.0, 8.5);
    let boat = scene.store.set_boat(WoodType::Oak, feet, 0.0);
    scene.run(300);
    let body = &scene.store.get(boat).expect("it floats").body;
    assert!(body.velocity.length() < 1e-6, "{:?}", body.velocity);
    body.pos.y
  };
  let home = rests(DimensionType::OVERWORLD);
  assert!((4.0..5.0).contains(&home), "it lies at {home}");
  let end = rests(DimensionType::END);
  assert!((end - home).abs() < 1e-6, "{end} in the End, {home} at home");
}
