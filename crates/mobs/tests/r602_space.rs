//! The two spaces of the End and their wards, for all that is no player
//! (R602): what goes aboard an End ship and what stays, what the void
//! takes, how far away the player counts, and a wooden house in a ward,
//! which no fire, no fluid, no piston and no falling block changes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, ItemKind, MineralKind, MobKind,
  PropertyKey, RockKind, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, DimensionType, Direction, Drift,
  EntityId, Rng, Vec3, CHUNK_WIDTH, DOCKS_SHIFT,
};
use haiku_items::ItemStack;
use haiku_mobs::{EntityKind, EntityStore, MobTickContext, SpawnReason};
use haiku_player::{GameMode, Player};
use haiku_world::{Chunk, SetBlockFlags, World, WorldEvent};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks of the land, in a row along x.
const LAND: i32 = 5;

/// The layer of the ground.
const GROUND: i32 = 63;

/// The middle of the first chunk, on the ground.
const MIDDLE: Vec3 = Vec3::new(8.5, 64.0, 8.5);

/// The low and the high corner of the house in the first chunk. The next
/// one stands `CHUNK_WIDTH` further east.
const HOUSE: (BlockPos, BlockPos) =
  (BlockPos::new(5, 63, 5), BlockPos::new(9, 67, 9));

/// The openings of a house: the two cells of a doorway in the east wall,
/// and a hole in the roof.
const OPEN: [BlockPos; 3] = [
  BlockPos::new(9, 64, 7),
  BlockPos::new(9, 65, 7),
  BlockPos::new(7, 67, 7),
];

/// The cell before the doorway.
const STEP: BlockPos = BlockPos::new(10, 64, 7);

/// The cell over the hole in the roof.
const OVER: BlockPos = BlockPos::new(7, 68, 7);

/// The chunk whose house stands in fire.
const FIRE: i32 = 0;

/// The chunk whose house stands in lava.
const LAVA: i32 = 1;

/// The chunk in which sand falls through the roof.
const SAND: i32 = 2;

/// The chunk whose house stands in water, which reaches a few cells of the
/// two beside it and disturbs neither.
const WATER: i32 = 3;

/// The chunk whose house has the pistons at its wall.
const PISTON: i32 = 4;

/// Ticks between two switches of the pistons.
const SWITCH: u32 = 10;

/// Ticks between two blocks of sand.
const FALLS: u32 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A strip of land in the End with a chunk of the docks, and what lives and
/// lies on it.
struct Scene {
  /// The world.
  world: World,
  /// The player.
  player: Player,
  /// The entities.
  store: EntityStore,
  /// The random stream.
  rng: Rng,
  /// The chunks of the land.
  land: Vec<ChunkPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Scene {
  /// The land, with the player high over its middle.
  fn new() -> Scene {
    let c = Content::get();
    let mut world =
      World::new_in(DimensionType::END, 602, Rng::new(602), c);
    let land: Vec<ChunkPos> =
      (0..LAND).map(|x| ChunkPos::new(x, 0)).collect();
    let dock = ChunkPos::new(DOCKS_SHIFT / CHUNK_WIDTH, 0);
    for &pos in land.iter().chain([&dock]) {
      world.insert_chunk(Chunk::new(pos, DimensionHeights::END));
    }
    let mut scene = Scene {
      world,
      player: Player::new(
        Vec3::new(40.5, 100.0, 8.5),
        GameMode::Survival,
        c,
      ),
      store: EntityStore::new(c),
      rng: Rng::new(602),
      land,
    };
    for x in 0..LAND * CHUNK_WIDTH {
      for z in 0..CHUNK_WIDTH {
        let stone = BlockKind::Rock(RockKind::Stone);
        scene.put(BlockPos::new(x, GROUND, z), state(stone), false);
      }
    }
    for pos in scene.world.chunk_positions() {
      scene.world.finish_chunk(pos);
    }
    scene
  }

  /// Writes `state` at `at`, with the updates of its neighbours when
  /// `live` is set.
  fn put(&mut self, at: BlockPos, state: BlockStateId, live: bool) {
    let flags = if live {
      SetBlockFlags::DEFAULT
    } else {
      SetBlockFlags::RAW
    };
    self.world.set_block(at, state, flags).expect("the chunk is loaded");
  }

  /// One tick of the entities, in `ticking` of the land's chunks.
  fn tick_store(&mut self, ticking: usize) {
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &self.land[..ticking],
      live: &self.land,
      rng: &mut self.rng,
    };
    self.store.tick(&mut ctx);
  }

  /// One tick of the blocks, the blocks that fall by it, and the entities.
  fn tick(&mut self) {
    let near = [self.player.body.pos];
    self.world.tick_clock();
    self.world.tick_blocks(&self.land, &near);
    for event in self.world.drain_events() {
      if let WorldEvent::BlockFalling { pos, state } = event {
        self.drop_block(pos, state);
      }
    }
    self.tick_store(self.land.len());
  }

  /// Lets a block in `state` fall from the cell `pos`.
  fn drop_block(&mut self, pos: BlockPos, state: BlockStateId) {
    let mut ctx = MobTickContext {
      world: &mut self.world,
      player: &mut self.player,
      ticking: &self.land,
      live: &self.land,
      rng: &mut self.rng,
    };
    self.store.on_falling_block(pos, state, &mut ctx);
  }

  /// A creature of `kind` that has come into being by itself in the middle
  /// of the first chunk.
  fn creature(&mut self, kind: MobKind) -> EntityId {
    let why = SpawnReason::Natural;
    self
      .store
      .summon(kind, MIDDLE, why, &self.world, &mut self.rng)
      .expect("the spot is free")
  }

  /// A stick that lies at `at`.
  fn stick(&mut self, at: Vec3) -> EntityId {
    let stack = ItemStack::of(ItemKind::Stick, 1, Content::get());
    self.store.throw_item(stack, at, Vec3::ZERO, None)
  }

  /// Where the feet of the live entity `id` are.
  fn feet(&self, id: EntityId) -> Vec3 {
    self.store.get(id).expect("it is live").body.pos
  }

  /// How many blocks of sand lie about as items.
  fn sand_items(&self) -> u32 {
    let sand = Content::get().items.id(ItemKind::Block(BlockKind::Sand));
    let count = |id: EntityId| match &self.store.get(id)?.kind {
      EntityKind::Item(item) if item.stack.item == sand => {
        Some(u32::from(item.stack.count))
      }
      _ => None,
    };
    self.store.ids().into_iter().filter_map(count).sum()
  }

  /// Builds a hollow house of planks in each chunk of the land.
  fn build(&mut self) {
    let planks = state(BlockKind::Planks(WoodType::Oak));
    for chunk in 0..LAND {
      for cell in cells() {
        let (lo, hi) = HOUSE;
        let wall = cell.x == lo.x
          || cell.x == hi.x
          || cell.y == lo.y
          || cell.y == hi.y
          || cell.z == lo.z
          || cell.z == hi.z;
        if wall && !OPEN.contains(&cell) {
          self.put(east(cell, chunk), planks, false);
        }
      }
    }
  }

  /// Brings each house its trouble: a fire along the west wall and one
  /// before the door, lava and water before the door and over the hole in
  /// the roof, and two sticky pistons with Slime Blocks, the one toward the
  /// doorway and the other along the wall. The sand comes later.
  fn besiege(&mut self) {
    let fuel = state(BlockKind::Rock(RockKind::Netherrack));
    let fire = state(BlockKind::Fire);
    let west = (5..10).map(|z| BlockPos::new(4, 64, z));
    for cell in west.chain([STEP]) {
      let cell = east(cell, FIRE);
      self.put(cell.offset(Direction::Down), fuel, true);
      self.put(cell, fire, true);
    }
    let fluids = [(LAVA, BlockKind::Lava), (WATER, BlockKind::Water)];
    for (chunk, fluid) in fluids {
      for cell in [STEP, OVER] {
        self.put(east(cell, chunk), state(fluid), true);
      }
    }
    let slime = state(BlockKind::SlimeBlock);
    for (base, facing) in pistons() {
      let piston = Content::get().blocks.with_value(
        state(BlockKind::StickyPiston),
        PropertyKey::Facing,
        facing.index() as u8,
      );
      self.put(base, piston, true);
      self.put(base.offset(facing), slime, true);
    }
  }

  /// Switches the pistons and drops the sand that are due at `tick`, and
  /// runs the tick.
  fn trouble(&mut self, tick: u32) {
    if tick.is_multiple_of(SWITCH) {
      let on = (tick / SWITCH).is_multiple_of(2);
      let power = state(BlockKind::MineralBlock(MineralKind::Redstone));
      let next = if on { power } else { BlockStateId::AIR };
      for (base, facing) in pistons() {
        self.put(base.offset(facing.opposite()), next, true);
      }
    }
    if tick.is_multiple_of(FALLS) {
      let high = east(OVER, SAND).add(0, 12, 0);
      self.put(high, state(BlockKind::Sand), true);
    }
    self.tick();
  }

  /// The states of the house in `chunk`, cell by cell.
  fn house(&self, chunk: i32) -> Vec<Option<BlockStateId>> {
    cells()
      .map(|cell| self.world.block(east(cell, chunk)))
      .collect()
  }
}

/// The default state of `kind`.
fn state(kind: BlockKind) -> BlockStateId {
  Content::get().blocks.default_state(kind)
}

/// The cell of the first chunk `cell`, `chunks` further east.
fn east(cell: BlockPos, chunks: i32) -> BlockPos {
  cell.add(chunks * CHUNK_WIDTH, 0, 0)
}

/// The cells of the house in the first chunk.
fn cells() -> impl Iterator<Item = BlockPos> {
  let (lo, hi) = HOUSE;
  (lo.x..=hi.x).flat_map(move |x| {
    (lo.y..=hi.y).flat_map(move |y| {
      (lo.z..=hi.z).map(move |z| BlockPos::new(x, y, z))
    })
  })
}

/// The two pistons, each with its facing: one pushes its Slime Block into
/// the doorway, the other one along the east wall and back.
fn pistons() -> [(BlockPos, Direction); 2] {
  let door = east(BlockPos::new(11, 65, 7), PISTON);
  let wall = east(BlockPos::new(10, 66, 11), PISTON);
  [(door, Direction::West), (wall, Direction::North)]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r602_the_void_takes_items_boats_and_creatures() {
  // The lowest layer of the End is 0, so the void begins at -64.
  let mut scene = Scene::new();
  let kept = scene.stick(Vec3::new(8.5, -60.0, 8.5));
  scene.stick(Vec3::new(8.5, -70.0, 4.5));
  let feet = Vec3::new(4.5, -65.0, 8.5);
  scene.store.set_boat(WoodType::Oak, feet, 0.0);
  let pig = scene.creature(MobKind::Pig);
  scene.tick_store(1);
  assert_eq!(scene.store.len(), 2, "the pig stands and the stick falls");
  let entity = scene.store.get_mut(pig).expect("the pig is live");
  entity.body.pos.y = -65.0;
  scene.tick_store(1);
  assert_eq!(scene.store.ids(), vec![kept]);
  // The last one falls on.
  for _ in 0..60 {
    scene.tick_store(1);
  }
  assert!(scene.store.is_empty());
}

#[test]
fn r602_the_creatures_of_an_island_stay_while_the_player_is_seen_there() {
  // He stands aboard, four million blocks away, and is seen beside them.
  // Whether their chunk ticks makes no difference.
  for ticking in [1, 0] {
    let mut scene = Scene::new();
    scene.player.body.pos = MIDDLE - Drift::MOORED.now;
    let creeper = scene.creature(MobKind::Creeper);
    scene.store.set_viewer(Some(MIDDLE));
    for _ in 0..20 {
      scene.tick_store(ticking);
    }
    assert!(scene.store.get(creeper).is_some(), "{ticking} chunks tick");
    scene.store.set_viewer(None);
    scene.tick_store(ticking);
    assert!(scene.store.get(creeper).is_none(), "his own place counts");
  }
}

#[test]
fn r602_a_thing_goes_aboard_and_a_creature_stays_in_the_land() {
  let mut scene = Scene::new();
  let boat = scene.store.set_boat(WoodType::Oak, MIDDLE, 0.0);
  let pig = scene.creature(MobKind::Pig);
  let aside = MIDDLE + Vec3::new(4.0, 0.0, 0.0);
  let stick = scene.stick(aside);
  let arrow = scene.store.shoot_arrow(aside, Vec3::ZERO, false, None);
  let cell = BlockPos::new(12, GROUND, 8);
  let entity = scene.store.get_mut(arrow).expect("the arrow is live");
  let EntityKind::Arrow(shot) = &mut entity.kind else {
    panic!("it was shot as an arrow");
  };
  shot.stuck = Some(cell);
  scene.tick_store(1);
  scene.tick_store(1);
  assert_eq!(scene.store.passenger_of(boat), Some(pig));
  let things = scene.store.things();
  let ids: Vec<EntityId> = things.iter().map(|&(id, _)| id).collect();
  assert_eq!(ids, vec![boat, stick, arrow], "all but the pig");
  assert!(things.iter().all(|&(id, at)| scene.feet(id) == at));
  scene.store.take_dirty_chunks();
  // All of them go aboard a ship at her pier.
  let Drift { prev, now } = Drift::MOORED;
  for &(id, at) in &things {
    scene.store.cross(id, -now, -prev);
    assert_eq!(scene.feet(id), at - now);
  }
  let dock = ChunkPos::new(DOCKS_SHIFT / CHUNK_WIDTH, 0);
  let dirty = scene.store.take_dirty_chunks();
  assert_eq!(dirty, vec![ChunkPos::new(0, 0), dock]);
  let entity = scene.store.get(arrow).expect("the arrow is live");
  let EntityKind::Arrow(shot) = &entity.kind else {
    panic!("it is still an arrow");
  };
  assert_eq!(shot.stuck, Some(cell.add(DOCKS_SHIFT, 0, 0)));
  // The pig is set down, and no boat pulls it over.
  assert_eq!(scene.store.passenger_of(boat), None);
  scene.tick_store(1);
  assert!((scene.feet(pig) - MIDDLE).length() < 2.0);
}

#[test]
fn r602_the_pearls_in_flight_are_forgotten_and_the_rest_flies_on() {
  let mut scene = Scene::new();
  let up = Vec3::new(0.0, 1.0, 0.0);
  let stick = scene.stick(MIDDLE);
  for _ in 0..2 {
    scene.store.shoot_pearl(MIDDLE, up);
  }
  let arrow = scene.store.shoot_arrow(MIDDLE, up, false, None);
  scene.store.forget_pearls();
  assert_eq!(scene.store.ids(), vec![stick, arrow]);
}

#[test]
fn r602_a_block_that_falls_into_a_ward_drops_as_an_item() {
  let mut scene = Scene::new();
  let ward = BlockPos::new(8, GROUND + 1, 8);
  let free = BlockPos::new(3, GROUND + 1, 3);
  scene.world.set_wards(vec![(ward, ward)]);
  for cell in [ward, free] {
    scene.drop_block(cell.add(0, 9, 0), state(BlockKind::Sand));
  }
  for _ in 0..60 {
    scene.tick_store(1);
  }
  assert_eq!(scene.world.block(ward), Some(BlockStateId::AIR));
  assert_eq!(scene.sand_items(), 1);
  let sand = Some(state(BlockKind::Sand));
  assert_eq!(scene.world.block(free), sand, "beside the ward it lies");
}

#[test]
fn r602_a_wooden_house_in_a_ward_stands_after_20000_ticks_of_trouble() {
  let mut scene = Scene::new();
  scene.build();
  let whole = scene.house(FIRE);
  let wards = (0..LAND)
    .map(|chunk| (east(HOUSE.0, chunk), east(HOUSE.1, chunk)))
    .collect();
  scene.world.set_wards(wards);
  scene.besiege();
  for tick in 0..20_000 {
    scene.trouble(tick);
  }
  for chunk in [FIRE, LAVA, SAND, WATER, PISTON] {
    assert!(scene.house(chunk) == whole, "the house in chunk {chunk}");
  }
  assert!(scene.sand_items() > 0, "the sand lies in the house as items");
}

#[test]
fn r602_without_a_ward_each_of_the_troubles_changes_its_house() {
  let mut scene = Scene::new();
  scene.build();
  let whole = scene.house(FIRE);
  scene.besiege();
  let mut left = vec![FIRE, LAVA, SAND, WATER, PISTON];
  for tick in 0..20_000 {
    scene.trouble(tick);
    left.retain(|&chunk| scene.house(chunk) == whole);
    if left.is_empty() {
      return;
    }
  }
  panic!("the houses in the chunks {left:?} stand without a ward");
}
