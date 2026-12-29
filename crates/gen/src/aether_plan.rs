//! AetherPlan: the island of the dream, its house, its pier and its islets
//! (docs/aether_design.md, 3; R616).
//!
//! The owner asked for "a new place entirely ... a sort of dreamworld" with
//! a house in which one wakes. It is one small island over a closed sea of
//! clouds, the same in every world, and it needs no seed. x is east, z is
//! south. The clouds are drawn by the renderer and not built. All measures
//! are our own (APPROX, R616).
//!
//! As with the harbour, new land has it from the generator and the session
//! writes the same cells once more on `dream rebuild`, so `cells_in` is
//! public. No cell comes twice, and the cells come layer by layer from
//! below, so that what carries is there before what stands on it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;

use haiku_content::{
  BlockKind, BlockStateId, Content, DoorHinge, DoubleBlockHalf, LeafType,
  PropertyKey, RockKind, SmallFlower, WoodType,
};
use haiku_core::{
  hash_block, Axis, BlockPos, ChunkPos, ChunkRect, Direction, CHUNK_WIDTH,
};
use haiku_world::{ChestLoot, Chunk, ChunkRegion, ShipStock};

use crate::aether_ground::{ground_in, on_lawn, on_path};
use crate::cell_box::CellBox;
use crate::great_ship::pier_cells;
use crate::house_plan::HousePlan;
use crate::road_stone::RoadStone;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cell in which a walker stands where the pier begins, at the foot of
/// the stairs (APPROX, R616).
const PIER_HEAD: BlockPos = BlockPos::new(0, 204, 33);

/// The bell near the end of the pier (APPROX, R616).
const BELL: BlockPos = BlockPos::new(0, 204, 72);

/// The two flights of the stairs down to the pier: the row and the layer of
/// the highest step, the count of the steps, and the layers of calcite
/// under each of them (APPROX, R616).
const FLIGHTS: [(i32, i32, i32, i32); 2] =
  [(21, 212, 5, 3), (29, 207, 4, 2)];

/// The landing between them: its first and last row, its layer, and the
/// layers of calcite under it (APPROX, R616).
const LANDING: (i32, i32, i32, i32) = (26, 28, 207, 2);

/// The End Rods beside the stairs: the cell of the post in the west, whose
/// twin stands in the east. The two of the landing stand on a foot of their
/// own (APPROX, R616).
const POSTS: [BlockPos; 2] =
  [BlockPos::new(-2, 213, 20), BlockPos::new(-2, 208, 27)];

/// The cherry trees: the cell of the lowest log, the logs, and the radius
/// of each disc of leaves from the second highest log up (APPROX, R616).
/// The first two stand on the lawn.
const TREES: [(BlockPos, i32, &[i32]); 6] = [
  (BlockPos::new(-9, 213, -11), 5, &[2, 2, 1]),
  (BlockPos::new(9, 213, 14), 5, &[3, 3, 2, 1]),
  (BlockPos::new(17, 211, -32), 4, &[2, 2, 1]),
  (BlockPos::new(-93, 212, -1), 4, &[2, 2, 1]),
  (BlockPos::new(-60, 209, 42), 5, &[2, 2, 1]),
  (BlockPos::new(-55, 209, 46), 4, &[2, 2, 1]),
];

/// The lanterns on a fence, by the cell of the fence (APPROX, R616).
const LANTERNS: [BlockPos; 4] = [
  BlockPos::new(11, 211, -29),
  BlockPos::new(-90, 212, 2),
  BlockPos::new(62, 216, -34),
  BlockPos::new(-34, 214, -60),
];

/// The benches and the chair of cherry wood, each with the side of its
/// back (APPROX, R616). The chair on the islet in the north-west looks into
/// the glow.
const SEATS: [(BlockPos, Direction); 3] = [
  (BlockPos::new(17, 211, -29), Direction::East),
  (BlockPos::new(16, 211, -28), Direction::South),
  (BlockPos::new(-34, 214, -62), Direction::East),
];

/// The lower half of the door that stands without a house (APPROX, R616).
const LONE_DOOR: BlockPos = BlockPos::new(14, 211, -34);

/// The trunks of chorus on the yellow islet, each with the cell of its foot
/// and its height, and a flower on it (APPROX, R616).
const CHORUS: [(BlockPos, i32); 3] = [
  (BlockPos::new(14, 209, -51), 3),
  (BlockPos::new(12, 209, -52), 2),
  (BlockPos::new(16, 209, -50), 1),
];

/// The two halves of the bench before the chorus (APPROX, R616).
const YELLOW_BENCH: [BlockPos; 2] =
  [BlockPos::new(13, 209, -48), BlockPos::new(14, 209, -48)];

/// The post of the lamp on the yellow islet (APPROX, R616).
const YELLOW_LAMP: BlockPos = BlockPos::new(16, 209, -53);

/// The lamps of the road that goes on over the clouds, x and z, and the
/// layer of their End Rods (APPROX, R616). The gap between them is for the
/// ship.
const ROAD: ([(i32, i32); 5], i32) =
  ([(-16, 90), (15, 108), (-14, 176), (13, 196), (-12, 218)], 208);

/// The places of the flowers beside the path, x and z, in the order in
/// which the dreams fill them: the nearest to the door first (APPROX,
/// R616).
const FLOWER_PLACES: [(i32, i32); 32] = [
  (-4, 11),
  (-3, 12),
  (3, 12),
  (-3, 13),
  (4, 13),
  (5, 12),
  (-6, 11),
  (3, 14),
  (-5, 13),
  (-4, 14),
  (-3, 15),
  (5, 14),
  (6, 13),
  (4, 15),
  (-6, 14),
  (3, 16),
  (-5, 15),
  (5, 15),
  (-3, 17),
  (-4, 17),
  (4, 17),
  (-6, 16),
  (6, 16),
  (5, 17),
  (3, 18),
  (-4, 18),
  (-3, 19),
  (-6, 18),
  (6, 18),
  (4, 19),
  (-5, 19),
  (5, 19),
];

/// The kinds of these flowers, which go round (APPROX, R616). The flower of
/// the dream `TORCH_DREAM` is a Torchflower.
const FLOWER_KINDS: [SmallFlower; 8] = [
  SmallFlower::AzureBluet,
  SmallFlower::Cornflower,
  SmallFlower::OxeyeDaisy,
  SmallFlower::PinkTulip,
  SmallFlower::Allium,
  SmallFlower::WhiteTulip,
  SmallFlower::LilyOfTheValley,
  SmallFlower::BlueOrchid,
];

/// See `FLOWER_KINDS`.
const TORCH_DREAM: usize = 10;

/// Seed and salt of what grows on the lawn, the ASCII bytes of "LAWN"
/// (APPROX, R616). The island is the same in every world, so its seed is no
/// seed of a world.
const LAWN_ROLL: (i64, u64) = (616, 0x4C41_574E);

/// One cell of the lawn in so many has a small flower, and one in so many
/// of the others grass (APPROX, R616).
const GROWTH: (u64, u64) = (40, 9);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The island of the dream, its house, its pier and its islets. The same in
/// every world.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AetherPlan;

/// A cell with its block, and with what a container in it holds at first.
type Laid = (BlockPos, BlockStateId, Option<ShipStock>);

/// A cell with its block.
type Placed = (BlockPos, BlockStateId);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The default state of `kind` with some of its properties set.
fn with(
  c: &Content,
  kind: BlockKind,
  values: &[(PropertyKey, u8)],
) -> BlockStateId {
  let state = c.blocks.default_state(kind);
  values
    .iter()
    .fold(state, |state, &(key, v)| c.blocks.with_value(state, key, v))
}

/// `kind` with its `HorizontalFacing` toward `side`: for a step the higher
/// half, for a seat the back.
///
/// # Panics
///
/// When `side` points up or down, which no side in this file does.
fn facing(c: &Content, kind: BlockKind, side: Direction) -> BlockStateId {
  let place = Direction::HORIZONTAL
    .iter()
    .position(|&d| d == side)
    .expect("what stands on the island faces a side");
  with(c, kind, &[(PropertyKey::HorizontalFacing, place as u8)])
}

/// An End Rod that stands upright.
fn rod(c: &Content) -> BlockStateId {
  let up = Direction::Up.index() as u8;
  with(c, BlockKind::EndRod, &[(PropertyKey::Facing, up)])
}

/// The box between two cells, `low` in its lowest corner.
fn between(low: BlockPos, high: BlockPos) -> CellBox {
  CellBox::new([low.x, low.y, low.z], [high.x, high.y, high.z])
}

/// The world cell of a cell of the house.
fn house_cell(cell: [i32; 3]) -> BlockPos {
  let middle = HousePlan::MIDDLE;
  BlockPos::new(
    cell[0] - middle[0],
    AetherPlan::LAWN + cell[1] - middle[1],
    cell[2] - middle[2],
  )
}

/// Whether column (`x`, `z`) lies in the disc of `radius` round `middle`.
fn in_disc(middle: BlockPos, radius: i32, x: i32, z: i32) -> bool {
  let (dx, dz) = (x - middle.x, z - middle.z);
  dx * dx + dz * dz <= radius * radius
}

/// What grows on the lawn at column (`x`, `z`): petals under the two trees,
/// here a tuft of grass and there a flower. Nothing on the path or in a
/// place of a flower of the dreams, and no grass and no flower beside the
/// path or where the plan has something else.
fn growth(x: i32, z: i32, c: &Content) -> Option<BlockStateId> {
  let cell = BlockPos::new(x, AetherPlan::LAWN + 1, z);
  let kept = FLOWER_PLACES.contains(&(x, z));
  if !on_lawn(x, z) || on_path(x, z) || kept {
    return None;
  }
  let guarded = AetherPlan.wards().iter().any(|ward| ward.contains(cell));
  if guarded {
    return None;
  }
  let (seed, salt) = LAWN_ROLL;
  let roll = hash_block(seed, salt, cell);
  let under_a_tree = TREES[..2]
    .iter()
    .any(|&(foot, _, discs)| in_disc(foot, discs[0], x, z));
  if under_a_tree {
    let petals = [
      (PropertyKey::HorizontalFacing, (roll % 4) as u8),
      (PropertyKey::FlowerAmount, (roll / 4 % 4) as u8 + 1),
    ];
    return Some(with(c, BlockKind::PinkPetals, &petals));
  }
  let beside_path =
    (-1..=1).any(|dz| (-1..=1).any(|dx| on_path(x + dx, z + dz)));
  if beside_path {
    return None;
  }
  let (flowers, tufts) = GROWTH;
  if roll.is_multiple_of(flowers) {
    let kinds = FLOWER_KINDS.len() as u64;
    let kind = FLOWER_KINDS[(roll / flowers % kinds) as usize];
    Some(c.blocks.default_state(BlockKind::Flower(kind)))
  } else if (roll / flowers).is_multiple_of(tufts) {
    Some(c.blocks.default_state(BlockKind::ShortGrass))
  } else {
    None
  }
}

/// What grows on the lawn in `chunk`.
fn growth_in(chunk: ChunkPos, c: &Content) -> Vec<Placed> {
  let mut out = Vec::new();
  for z in chunk.min_block_z()..chunk.min_block_z() + CHUNK_WIDTH {
    for x in chunk.min_block_x()..chunk.min_block_x() + CHUNK_WIDTH {
      if let Some(state) = growth(x, z, c) {
        out.push((BlockPos::new(x, AetherPlan::LAWN + 1, z), state));
      }
    }
  }
  out
}

/// The trees: first the leaves, which never fall, and then the logs in
/// their middle.
fn trees(c: &Content) -> Vec<Placed> {
  let kept = [(PropertyKey::Persistent, 1)];
  let leaves = with(c, BlockKind::Leaves(LeafType::Cherry), &kept);
  let log = c.blocks.default_state(BlockKind::Log(WoodType::Cherry));
  let mut out = Vec::new();
  for (foot, logs, discs) in TREES {
    for (up, &radius) in (logs - 2..).zip(discs) {
      for z in foot.z - radius..=foot.z + radius {
        for x in foot.x - radius..=foot.x + radius {
          if in_disc(foot, radius, x, z) {
            out.push((BlockPos::new(x, foot.y + up, z), leaves));
          }
        }
      }
    }
    out.extend((0..logs).map(|up| (foot.add(0, up, 0), log)));
  }
  out
}

/// The way down to the pier: two flights of steps with a landing between
/// them, three wide, on calcite, and four End Rods beside it.
fn way_down(c: &Content) -> Vec<Placed> {
  let steps = BlockKind::RockStairs(RockKind::EndStoneBricks);
  let step = facing(c, steps, Direction::North);
  let rock = |rock: RockKind| c.blocks.default_state(BlockKind::Rock(rock));
  let bricks = rock(RockKind::EndStoneBricks);
  let mut rows = Vec::new();
  for (z, y, count, under) in FLIGHTS {
    rows.extend((0..count).map(|i| (z + i, y - i, step, under)));
  }
  let (first, last, y, under) = LANDING;
  rows.extend((first..=last).map(|z| (z, y, bricks, under)));
  let mut out = Vec::new();
  for (z, y, state, under) in rows {
    for x in -1..=1 {
      out.push((BlockPos::new(x, y, z), state));
      out.extend((1..=under).map(|down| {
        (BlockPos::new(x, y - down, z), rock(RockKind::Calcite))
      }));
    }
  }
  let purpur = rock(RockKind::PurpurBlock);
  for west in POSTS {
    for post in [west, west.add(-2 * west.x, 0, 0)] {
      if !on_lawn(post.x, post.z) {
        out.push((post.add(0, -1, 0), purpur));
      }
      out.push((post, purpur));
      out.push((post.add(0, 1, 0), rod(c)));
    }
  }
  out
}

/// What stands on the islets: the door without a house in its frame, the
/// seats, the lanterns, and the crumb of the End with its chorus.
fn islet_things(c: &Content) -> Vec<Placed> {
  let of = |kind: BlockKind| c.blocks.default_state(kind);
  let mut out = Vec::new();
  let frame = BlockKind::StrippedLog(WoodType::DarkOak);
  for side in [-1, 1] {
    out.extend((0..3).map(|up| (LONE_DOOR.add(side, up, 0), of(frame))));
  }
  let lintel = with(c, frame, &[(PropertyKey::Axis, Axis::X.index())]);
  out.push((LONE_DOOR.add(0, 2, 0), lintel));
  let door = BlockKind::WoodDoor(WoodType::DarkOak);
  let shut = facing(c, door, Direction::North);
  for (up, half) in
    (0..).zip([DoubleBlockHalf::Lower, DoubleBlockHalf::Upper])
  {
    let state = [
      (PropertyKey::DoubleBlockHalf, half.index()),
      (PropertyKey::Hinge, DoorHinge::Left.index()),
      (PropertyKey::Open, 0),
    ]
    .into_iter()
    .fold(shut, |state, (key, v)| c.blocks.with_value(state, key, v));
    out.push((LONE_DOOR.add(0, up, 0), state));
  }
  let cherry = BlockKind::WoodStairs(WoodType::Cherry);
  for (at, back) in SEATS {
    out.push((at, facing(c, cherry, back)));
  }
  for at in LANTERNS {
    out.push((at, of(BlockKind::Fence(WoodType::Spruce))));
    out.push((at.add(0, 1, 0), of(BlockKind::Lantern)));
  }
  for (foot, height) in CHORUS {
    let trunk = (0..height).map(|up| foot.add(0, up, 0));
    out.extend(trunk.map(|at| (at, of(BlockKind::ChorusPlant))));
    out.push((foot.add(0, height, 0), of(BlockKind::ChorusFlower)));
  }
  let bench = BlockKind::RockStairs(RockKind::PurpurBlock);
  for at in YELLOW_BENCH {
    out.push((at, facing(c, bench, Direction::South)));
  }
  out.push((YELLOW_LAMP, of(BlockKind::Rock(RockKind::PurpurBlock))));
  out.push((YELLOW_LAMP.add(0, 1, 0), rod(c)));
  out
}

/// The lamps of the road over the clouds: the stones of the road in the End
/// with a Sea Lantern under each End Rod, which alone is thinner than a
/// pixel from the pier.
fn road(c: &Content) -> Vec<Placed> {
  let light = c.blocks.default_state(BlockKind::SeaLantern);
  let (places, y) = ROAD;
  let mut out = Vec::new();
  for (x, z) in places {
    let lamp = BlockPos::new(x, y, z);
    out.extend(RoadStone { lamp, passed: 0 }.cells(c));
    out.push((lamp.add(0, -1, 0), light));
  }
  out
}

/// The part of the house in `chunk`, with what its containers hold.
fn house_in(chunk: ChunkPos, c: &Content) -> Vec<Laid> {
  let house = HousePlan::dreamt(c);
  let ([x0, y0, z0], [x1, y1, z1]) = (HousePlan::LOW, HousePlan::HIGH);
  let mut out = Vec::new();
  for z in z0..=z1 {
    for x in x0..=x1 {
      if house_cell([x, y0, z]).chunk() != chunk {
        continue;
      }
      for y in y0..=y1 {
        let cell = [x, y, z];
        if let Some(state) = house.state(cell) {
          out.push((house_cell(cell), state, house.stock(cell)));
        }
      }
    }
  }
  out
}

impl AetherPlan {
  /// The top layer of the lawn.
  pub const LAWN: i32 = 212;

  /// Who sinks under this height is in the white.
  pub const FADES_UNDER: f64 = 204.0;

  /// Who sinks under this height falls out of the dream.
  pub const FALLS_UNDER: f64 = 193.0;

  /// Writes the part that lies in `chunk`, a chunk of new land.
  ///
  /// No neighbour is told of it, or the trunks of chorus would fall.
  pub(crate) fn write(&self, chunk: &mut Chunk, c: &Content) {
    let pos: ChunkPos = chunk.pos;
    for (at, state, _) in self.cells_in(pos, c) {
      let lx = u8::try_from(at.x - pos.min_block_x())
        .expect("a cell of the chunk has a local x");
      let lz = u8::try_from(at.z - pos.min_block_z())
        .expect("a cell of the chunk has a local z");
      chunk.set_raw(lx, at.y, lz, state, c);
    }
  }

  /// Records what the chests and the lecterns in the centre chunk of
  /// `region` hold, for the session to fill. Only where the container
  /// stands, so no change of the land can stop the game here.
  pub(crate) fn record_stocks(&self, region: &mut ChunkRegion) {
    let content = region.content();
    let house = HousePlan::dreamt(content);
    for (stock, cell) in house.stocks() {
      let at = house_cell(cell);
      if at.chunk() != region.center() {
        continue;
      }
      let kind = |state: BlockStateId| content.blocks.kind_of(state);
      let want = house.state(cell).map(kind);
      if want == Some(kind(region.block(at))) {
        region.push_pending_chest(at, ChestLoot::Ship(stock));
      }
    }
  }

  /// The cells of the plan in `chunk`, each once, with the stock of a chest
  /// or a lectern: all that is built, and the air in the rooms and over the
  /// pier. Empty for a chunk that it does not reach.
  pub fn cells_in(
    &self,
    chunk: ChunkPos,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)> {
    if !self.chunks().contains(chunk) {
      return Vec::new();
    }
    let parts = [
      ground_in(chunk, c),
      growth_in(chunk, c),
      trees(c),
      way_down(c),
      pier_cells(Direction::East, PIER_HEAD, c),
      vec![(BELL, c.blocks.default_state(BlockKind::Bell))],
      islet_things(c),
      road(c),
    ];
    let bare = parts
      .into_iter()
      .flatten()
      .map(|(at, state)| (at, state, None));
    // What comes later takes the place of the ground.
    let mut cells: BTreeMap<(i32, i32, i32), Laid> = BTreeMap::new();
    for laid in bare.chain(house_in(chunk, c)) {
      let at = laid.0;
      if at.chunk() == chunk {
        cells.insert((at.y, at.z, at.x), laid);
      }
    }
    cells.into_values().collect()
  }

  /// The chunks that hold a part of it.
  pub fn chunks(&self) -> ChunkRect {
    ChunkRect {
      lo: ChunkPos::new(-7, -5),
      hi: ChunkPos::new(4, 13),
    }
  }

  /// The boxes that nobody breaks or builds in: the house with its porch,
  /// the pool with its fall, the way down, the pier, and the walk in the
  /// north with its two islets.
  ///
  /// The world has to know them before any land of the dream is asked for,
  /// or the pool runs out over the edge.
  pub fn wards(&self) -> [CellBox; 5] {
    [
      self.house(),
      CellBox::new([-16, 190, -1], [-9, 213, 5]),
      CellBox::new([-2, 202, 20], [2, 215, 32]),
      CellBox::new([-3, 202, 33], [3, 206, 73]),
      CellBox::new([4, 203, -55], [20, 219, -19]),
    ]
  }

  /// The house and its porch, and one cell round them.
  pub fn house(&self) -> CellBox {
    between(house_cell(HousePlan::LOW), house_cell(HousePlan::HIGH))
  }

  /// The cells of the water of the bath.
  pub fn bath(&self) -> CellBox {
    let [low, high] = HousePlan::BATH;
    between(house_cell(low), house_cell(high))
  }

  /// The cells of the water of the pool, without the rim that runs over.
  /// It is a bath too.
  pub fn pool(&self) -> CellBox {
    let y = AetherPlan::LAWN;
    CellBox::new([-14, y, 0], [-10, y, 4])
  }

  /// The head of the bed.
  pub fn bed(&self) -> BlockPos {
    house_cell(HousePlan::BED)
  }

  /// The cell beside the bed in which the player rises.
  pub fn bedside(&self) -> BlockPos {
    house_cell(HousePlan::BEDSIDE)
  }

  /// The fire of the house.
  pub fn fire(&self) -> BlockPos {
    house_cell(HousePlan::FIRE)
  }

  /// The food chest, which is filled again.
  pub fn food_chest(&self) -> BlockPos {
    house_cell(HousePlan::FOOD)
  }

  /// The chest of gear.
  pub fn gear_chest(&self) -> BlockPos {
    house_cell(HousePlan::GEAR)
  }

  /// The cell on the porch right before the door, where lost things are
  /// found again.
  pub fn doorstep(&self) -> BlockPos {
    BlockPos::new(0, AetherPlan::LAWN + 1, 8)
  }

  /// The bell on the pier.
  pub fn bell(&self) -> BlockPos {
    BELL
  }

  /// The places of the flowers of the dreams with their kinds, that of the
  /// first dream first. The session sets one for each dream, where the
  /// ground is grass and the cell is empty.
  pub fn flowers(&self) -> [(BlockPos, SmallFlower); 32] {
    std::array::from_fn(|i| {
      let (x, z) = FLOWER_PLACES[i];
      let kind = if i + 1 == TORCH_DREAM {
        SmallFlower::Torchflower
      } else {
        FLOWER_KINDS[i % FLOWER_KINDS.len()]
      };
      (BlockPos::new(x, AetherPlan::LAWN + 1, z), kind)
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::hash_map::Entry;
  use std::collections::{HashMap, HashSet, VecDeque};

  use haiku_content::Biome;
  use haiku_core::{DimensionHeights, DimensionId, Rng};
  use haiku_world::{ChunkStatus, World};

  use super::*;
  use crate::generator::Generator;

  /// The seed of the worlds the tests build. The island does not ask for
  /// it.
  const SEED: i64 = 7;

  /// The drawing of section 3.1 of the design, row by row: the z of the row
  /// in the first four signs, and x -19 in the sixth. A blank is the open
  /// clouds.
  const DRAWING: &str = r#####"
 -54                                %%%%%
 -53                               %%%%%i%
 -52                              %%c%%%%%%
 -51                              %%%%c%%%%
 -50                              %%%%%%c%%
 -49                              %%%%%%%%%
 -48                              %%%hh%%%%
 -47                               %%%%%%%
 -46                              oo%%%%%
 -45                            oooooo
 -44                           Oooooo
 -43                           Ooooo
 -42                          oooooo
 -41                          ooooo
 -40                          ooo
 -39                         Ooo
 -38                        Ooooo
 -37                        Ooooo
 -36                        ooooo   """""
 -35                         oooo  """""""
 -34                         ooooo"""###"*"
 -33                          ooo"""""""***"
 -32                           o """"""*****
 -31                             """""""***"
 -30                             """"""""*""
 -29                             ""L"""""h""
 -28                              """"""h""
 -27                               """""""
 -26                                """""
 -25                             Oooooo
 -24                            Ooooooo
 -23                            ooooo
 -22                            ooooo
 -21                            oooo
 -20                            ooo
 -19                            ooo
 -18                  """"""""""":
 -17                """"""""""""""::
 -16              """"""""""""""""::"
 -15             """""""""""""""""::"
 -14            """""""""""""""""""::"
 -13           *"""""""""""""""""""::"
 -12          ***""""""""""""""""""::""
 -11         *****""""""""""""""""""::"
 -10         "***"""""""""""""""""""::""
  -9         ""*""""""""""""""""""""::""""
  -8        """"""""""""""""""""""""::"""""
  -7       """""###WWWWWWWW##WWWWW#"::""""""
  -6       """""#BB..p....BB#....p#"::"""""""
  -5       """""#...........#.www.#"::"""""""
  -4       """"M#...~~~~~...#.www.#"::""""""""
  -3       """"Mf...~~~~~...D.www.#"::""""""""
  -2       """"M#.h.~~~~~...#.www.#"::"""""""""
  -1     """""""#.h.~~~~~...#.....#"::"""""""""
   0     "~~~~~"V..h.h......##VVV##"::""""""""""
   1     ~~~~~~"V..TCT.......g...p#"::""""""""""
   2     ~~~~~~"V..h.h...........n#"::"""""""""""
   3     ~~~~~~"V...............uUW"::"""""""""""
   4     "~~~~~"V.................#"::"""""""""""
   5     """""""#kKk.c...le.e.e...#"::"""""""""""
   6       """""####WW##d##VVVVVVV#"::""""""""""
   7       """""""""""====="""""""""::""""""""""
   8       """""""""""====="""""""""::"""""""""
   9       """""""""""L===L"""""""""::""""""""
  10       """""""""""":::::::::::::::"""""""
  11       """""""f"f""::::::::::*::::""""""
  12       """"""""""f":::"f"f"*****"""""""
  13       """"""""f"f":::""f"f*****""""""
  14        """"""f"f"":::"f"f*******"""""
  15        """""""f"f":::""ff"*****"""""
  16        """"""f"""":::"f""f*****""""
  17         """""""ff":::""ff"""*"""""
  18           """f"f"":::"f""f""""""
  19              "f"f":::""ff""""
  20                 "i:::i"""
  21                   vvv
  22                   vvv
  23                   vvv
  24                   vvv
  25                   vvv
  26                   ===
  27                  i===i
  28                   ===
  29                   vvv
  30                   vvv
  31                   vvv
  32                   vvv
  33                 =======
  34                 =======
  35                 i=====i
  36                 =======
  37                 =======
  38                 =======
  39                 =======
  40                 =======
  41                 i=====i
"#####;

  /// The highest step that needs no jump, and the deepest one that this
  /// test takes down, which is that into the water, in blocks.
  const STEPS: (f64, f64) = (0.6, 1.0);

  /// Half the width and the height of one who walks, in blocks.
  const BODY: (f64, f64) = (0.3, 1.8);

  /// Where one stands: x, z, and the height of the feet in sixteenths of a
  /// block.
  type Stand = (i32, i32, i32);

  /// The generator of the dream in the world of `SEED`.
  fn dream_generator() -> Generator {
    Generator::for_dimension(DimensionId::Aether, SEED, Content::get())
  }

  /// A dream without chunks.
  fn empty_dream() -> World {
    World::new_in(
      DimensionId::Aether.dimension_type(),
      SEED,
      Rng::new(1),
      Content::get(),
    )
  }

  /// All cells of the plan, asserted to come once, in their chunk, and layer
  /// by layer.
  fn all_cells() -> HashMap<BlockPos, BlockStateId> {
    let c = Content::get();
    let mut out = HashMap::new();
    for chunk in AetherPlan.chunks().positions() {
      let mut layer = i32::MIN;
      for (at, state, _) in AetherPlan.cells_in(chunk, c) {
        assert_eq!(at.chunk(), chunk, "{at:?} belongs to another chunk");
        assert!(at.y >= layer, "{at:?} comes after a higher cell");
        layer = at.y;
        assert_eq!(out.insert(at, state), None, "{at:?} came twice");
      }
    }
    out
  }

  /// The kind of the block of the plan at `at`.
  fn kind_at(
    cells: &HashMap<BlockPos, BlockStateId>,
    at: BlockPos,
  ) -> BlockKind {
    let blocks = &Content::get().blocks;
    cells.get(&at).map_or(BlockKind::Air, |&s| blocks.kind_of(s))
  }

  /// Whether a block grows on the lawn, which the drawing leaves out.
  fn is_growth(kind: BlockKind) -> bool {
    matches!(
      kind,
      BlockKind::ShortGrass | BlockKind::Flower(_) | BlockKind::PinkPetals
    )
  }

  /// The highest block of every column, with its layer. What grows on the
  /// lawn is left out.
  fn tops(
    cells: &HashMap<BlockPos, BlockStateId>,
  ) -> HashMap<(i32, i32), (i32, BlockKind)> {
    let mut out: HashMap<(i32, i32), (i32, BlockKind)> = HashMap::new();
    for &at in cells.keys() {
      let kind = kind_at(cells, at);
      if kind == BlockKind::Air || is_growth(kind) {
        continue;
      }
      let top = out.entry((at.x, at.z)).or_insert((at.y, kind));
      if at.y > top.0 {
        *top = (at.y, kind);
      }
    }
    out
  }

  /// The signs of the drawing by x and z.
  fn drawn() -> HashMap<(i32, i32), char> {
    let mut out = HashMap::new();
    for line in DRAWING.lines().filter(|line| !line.is_empty()) {
      let z: i32 = line[..4].trim().parse().expect("a row begins with z");
      for (x, sign) in (-24..).zip(line.chars()).skip(5) {
        if sign != ' ' {
          out.insert((x, z), sign);
        }
      }
    }
    out
  }

  /// The sign of a column outside the house by its highest block.
  fn sign_of(kind: BlockKind) -> char {
    match kind {
      BlockKind::GrassBlock => '"',
      BlockKind::DirtPath => ':',
      BlockKind::Leaves(LeafType::Cherry) => '*',
      BlockKind::Water => '~',
      BlockKind::EndRod => 'i',
      BlockKind::Rock(RockKind::EndStone) => '%',
      BlockKind::Rock(
        RockKind::EndStoneBricks | RockKind::PurpurBlock,
      ) => '=',
      BlockKind::RockStairs(RockKind::EndStoneBricks) => 'v',
      BlockKind::Wool(_) | BlockKind::WoolSlab(_) => 'o',
      BlockKind::ChorusFlower => 'c',
      BlockKind::WoodStairs(WoodType::Cherry)
      | BlockKind::RockStairs(RockKind::PurpurBlock) => 'h',
      BlockKind::Lantern => 'L',
      BlockKind::Rock(RockKind::Bricks) => 'M',
      BlockKind::StrippedLog(WoodType::DarkOak) => '#',
      other => panic!("{other:?} has no sign in the drawing"),
    }
  }

  #[test]
  fn r616_the_plan_from_above_is_the_drawing_of_the_design() {
    let c = Content::get();
    let house = HousePlan::dreamt(c);
    let tops = tops(&all_cells());
    let drawn = drawn();
    assert_eq!(drawn.len(), 1_532, "the signs of the drawing");
    let mut puffs = 0;
    for z in -54..=41 {
      for x in -19..=25 {
        let want = drawn.get(&(x, z)).copied();
        let got = if (-8..=10).contains(&x) && (-7..=6).contains(&z) {
          house.sign(x + 8, z + 7)
        } else if FLOWER_PLACES.contains(&(x, z)) {
          assert_eq!(tops[&(x, z)], (212, BlockKind::GrassBlock));
          Some('f')
        } else {
          tops.get(&(x, z)).map(|&(_, kind)| sign_of(kind))
        };
        if want == Some('O') {
          // A second puff, one block higher than the wool beside it.
          assert_eq!(got, Some('o'), "{x} {z}");
          let (y, _) = tops[&(x, z)];
          let beside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(dx, dz)| (x + dx, z + dz))
            .any(|at| {
              drawn.get(&at) == Some(&'o') && tops[&at].0 == y - 1
            });
          assert!(beside, "{x} {z} at layer {y}");
          puffs += 1;
          continue;
        }
        assert_eq!(got, want, "x {x}, z {z}");
      }
    }
    assert_eq!(puffs, 7);
  }

  /// Decorates `chunks` of `world` in the order given and returns what the
  /// session has to fill.
  fn decorate_in(
    g: &Generator,
    world: &mut World,
    chunks: &[ChunkPos],
  ) -> Vec<(BlockPos, ChestLoot)> {
    let mut pending = Vec::new();
    for &pos in chunks {
      let mut region = world.take_region(pos).expect("the ring is loaded");
      g.decorate(&mut region);
      pending.extend(region.take_pending_chests());
      world.put_region(region);
    }
    pending
  }

  #[test]
  fn r616_the_dream_is_whole_in_any_order_of_chunks_and_nothing_else() {
    let c = Content::get();
    let g = dream_generator();
    let house = HousePlan::dreamt(c);
    let chunks: Vec<ChunkPos> = AetherPlan.chunks().positions().collect();
    let mut reversed = chunks.clone();
    reversed.reverse();
    let mut worlds = Vec::new();
    for order in [&chunks, &reversed] {
      let mut world = empty_dream();
      let ring = AetherPlan.chunks().grown(1);
      for pos in ring.positions().filter(|pos| !chunks.contains(pos)) {
        world.insert_chunk(g.generate_terrain(pos));
      }
      for &pos in order {
        world.insert_chunk(g.generate_terrain(pos));
      }
      let stocks = decorate_in(&g, &mut world, order);
      let mut filled: HashMap<BlockPos, ChestLoot> = HashMap::new();
      for (at, loot) in stocks {
        assert_eq!(filled.insert(at, loot), None, "{at:?} filled twice");
      }
      for (stock, cell) in house.stocks() {
        let loot = filled.remove(&house_cell(cell));
        assert_eq!(loot, Some(ChestLoot::Ship(stock)), "{cell:?}");
      }
      assert!(filled.is_empty(), "{filled:?}");
      for &pos in &chunks {
        let chunk = world.chunk(pos).expect("it is loaded");
        assert_eq!(chunk.status, ChunkStatus::Decorated);
      }
      worlds.push(world);
    }
    let cells = all_cells();
    // The ring of chunks round the plan holds nothing, nor does a layer
    // under or over it.
    let rect = AetherPlan.chunks().grown(1);
    let (low, high) = (rect.lo, rect.hi);
    let all = CellBox::new(
      [low.min_block_x(), 186, low.min_block_z()],
      [high.min_block_x() + 15, 225, high.min_block_z() + 15],
    );
    for at in all.cells() {
      let want = cells.get(&at).copied().unwrap_or(BlockStateId::AIR);
      for world in &worlds {
        let state = world.block(at).expect("the ring is loaded");
        assert_eq!(state, want, "{at:?}: {:?}", c.blocks.kind_of(want));
      }
    }
    for (at, state) in &cells {
      assert!(all.contains(*at), "{at:?} is outside");
      let kind = c.blocks.kind_of(*state);
      if matches!(kind, BlockKind::ChorusPlant | BlockKind::ChorusFlower) {
        // It would fall as soon as its neighbour changes, and the ward
        // keeps every change away.
        let north = AetherPlan.wards()[4];
        assert!(north.contains(*at), "{at:?} is not guarded");
        continue;
      }
      let stands = worlds[0].can_survive(*state, *at);
      assert!(stands, "{kind:?} at {at:?} falls");
    }
  }

  #[test]
  fn r616_beyond_the_plan_the_dream_is_empty() {
    let g = dream_generator();
    for (x, z) in [(5, 0), (-8, 3), (0, 14), (-120, 77), (100_000, -9)] {
      let pos = ChunkPos::new(x, z);
      let mut bare = Chunk::new(pos, DimensionHeights::AETHER);
      for cz in 0..4 {
        for cx in 0..4 {
          bare.set_biome(cx, cz, Biome::CherryGrove);
        }
      }
      assert_eq!(g.generate_terrain(pos), bare, "{pos:?}");
      assert!(AetherPlan.cells_in(pos, Content::get()).is_empty());
    }
    let home = g.generate_terrain(ChunkPos::new(0, 0));
    assert_eq!(home.biome(3, 3), Biome::CherryGrove);
    assert_eq!(g.biome_at(3, 212, 3), Biome::CherryGrove);
  }

  /// The height of the ground under a walker whose middle is at (`cx`,
  /// `cz`) and who comes there from the height `from`. `None` where it is
  /// more than a step higher or lower, and where he does not fit. A door
  /// counts as open.
  fn settle(
    cells: &HashMap<BlockPos, BlockStateId>,
    (cx, cz): (f64, f64),
    from: f64,
  ) -> Option<f64> {
    /// So little is no overlap.
    const EDGE: f64 = 1e-6;
    let blocks = &Content::get().blocks;
    let (half, tall) = BODY;
    let (up, down) = STEPS;
    let floor = |v: f64| v.floor() as i32;
    // The room of one axis that a part of a block takes up of his.
    let meets = |low: f64, high: f64, middle: f64| {
      low < middle + half - EDGE && high > middle - half + EDGE
    };
    let mut near: Vec<(f64, f64)> = Vec::new();
    for x in floor(cx - half)..=floor(cx + half) {
      for z in floor(cz - half)..=floor(cz + half) {
        for y in floor(from) - 3..=floor(from) + 3 {
          let Some(&state) = cells.get(&BlockPos::new(x, y, z)) else {
            continue;
          };
          if matches!(blocks.kind_of(state), BlockKind::WoodDoor(_)) {
            continue;
          }
          let [x, y, z] = [x, y, z].map(f64::from);
          for part in blocks.shape(blocks.info(state).collision) {
            if meets(x + part.min.x, x + part.max.x, cx)
              && meets(z + part.min.z, z + part.max.z, cz)
            {
              near.push((y + part.min.y, y + part.max.y));
            }
          }
        }
      }
    }
    let ground = near
      .iter()
      .map(|&(_, top)| top)
      .filter(|&top| top <= from + up)
      .fold(f64::NEG_INFINITY, f64::max);
    let fits = !near
      .iter()
      .any(|&(bottom, top)| bottom < ground + tall && top > ground);
    (ground >= from - down && fits).then_some(ground)
  }

  /// Where one stands in the middle of column (`x`, `z`) at the height `h`.
  fn stand(x: i32, z: i32, h: f64) -> Stand {
    (x, z, (h * 16.0) as i32)
  }

  /// The steps from the bedside to every place that is reached on foot, and
  /// the places from which a way leads back to it. Nobody jumps. One step
  /// leads to the middle of the next column, and the feet are looked at
  /// after each quarter of it, so that one climbs a stair by its halves.
  fn walk(
    cells: &HashMap<BlockPos, BlockStateId>,
  ) -> (HashMap<Stand, u32>, HashSet<Stand>) {
    let bedside = AetherPlan.bedside();
    let start = stand(bedside.x, bedside.z, f64::from(bedside.y));
    let mut steps = HashMap::from([(start, 0)]);
    let mut from: HashMap<Stand, Vec<Stand>> = HashMap::new();
    let mut line = VecDeque::from([start]);
    while let Some(at) = line.pop_front() {
      let (x, z, h) = at;
      for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let height = (1..=4).try_fold(f64::from(h) / 16.0, |h, part| {
          let far = f64::from(part) / 4.0;
          let cx = f64::from(x) + 0.5 + f64::from(dx) * far;
          let cz = f64::from(z) + 0.5 + f64::from(dz) * far;
          settle(cells, (cx, cz), h)
        });
        let Some(height) = height else {
          continue;
        };
        let to = stand(x + dx, z + dz, height);
        from.entry(to).or_default().push(at);
        let count = steps[&at] + 1;
        if let Entry::Vacant(place) = steps.entry(to) {
          place.insert(count);
          line.push_back(to);
        }
      }
    }
    let mut back = HashSet::from([start]);
    let mut line = VecDeque::from([start]);
    while let Some(at) = line.pop_front() {
      for &before in from.get(&at).into_iter().flatten() {
        if back.insert(before) {
          line.push_back(before);
        }
      }
    }
    (steps, back)
  }

  #[test]
  fn r616_every_place_of_the_dream_is_reached_on_foot_and_left_again() {
    let (steps, back) = walk(&all_cells());
    for (name, x, z, height) in [
      ("the gear", 5, 2, 213.0),
      ("the poem", 6, 4, 213.0),
      ("the book of the dream", 4, 4, 213.0),
      ("the bare stand", 2, 4, 213.0),
      ("the food", -3, 4, 213.0),
      ("the fire", -7, -3, 213.0),
      ("the rim of the bath", 5, -3, 213.0),
      ("the door", 0, 6, 213.0),
      ("the doorstep", 0, 8, 213.0),
      ("the edge of the porch", 0, 9, 213.0),
      ("the pool, before it", -9, 2, 213.0),
      ("the cherry tree", 8, 13, 213.0),
      ("the head of the stairs", 0, 20, 212.9375),
      ("their landing", 0, 27, 208.0),
      ("the beginning of the pier", 0, 33, 204.0),
      ("the bell", 0, 71, 204.0),
      ("the end of the lawn in the north", 9, -18, 212.9375),
      ("the door without a house", 14, -33, 211.0),
      ("the yellow bench", 14, -47, 209.0),
      ("the chorus", 14, -50, 209.0),
    ] {
      let place = stand(x, z, height);
      assert!(steps.contains_key(&place), "no way to {name}");
      assert!(back.contains(&place), "no way back from {name}");
    }
    // One steps down into the water and has to jump out of it, and that is
    // so nowhere else.
    for (name, x, z) in [("the bath", 7, -4), ("the pool", -12, 2)] {
      let place = stand(x, z, 212.0);
      assert!(steps.contains_key(&place), "no way into {name}");
    }
    let (bath, pool) = (AetherPlan.bath(), AetherPlan.pool());
    for (x, z, _) in steps.keys().filter(|at| !back.contains(*at)) {
      let at = BlockPos::new(*x, AetherPlan::LAWN, *z);
      let wet = bath.contains(at) || pool.contains(at);
      assert!(wet, "nobody comes back from {x} {z}");
    }
  }

  #[test]
  fn r616_the_way_from_the_door_down_to_the_pier_is_free() {
    let cells = all_cells();
    let free = |rows: std::ops::RangeInclusive<i32>, feet: i32| {
      for z in rows {
        for x in -1..=1 {
          for y in [feet, feet + 1, feet + 2] {
            let at = BlockPos::new(x, y, z);
            assert_eq!(kind_at(&cells, at), BlockKind::Air, "{at:?}");
          }
          let floor = kind_at(&cells, BlockPos::new(x, feet - 1, z));
          assert_ne!(floor, BlockKind::Air, "{x} {z}");
        }
      }
    };
    // From the porch to the head of the stairs, whose last three rows are
    // free as well, then the landing, and the foot.
    free(7..=20, 213);
    free(26..=28, 208);
    free(33..=35, 204);
  }

  #[test]
  fn r616_the_pool_is_still_after_200_ticks() {
    let c = Content::get();
    let g = dream_generator();
    let mut world = empty_dream();
    world.rules.random_tick_speed = 0;
    let corner = |at: [i32; 3]| BlockPos::new(at[0], at[1], at[2]);
    let guard = |ward: CellBox| (corner(ward.lo), corner(ward.hi));
    world.set_wards(AetherPlan.wards().map(guard).to_vec());
    let ticking = ChunkRect::around(ChunkPos::new(-1, 0), 1);
    for pos in ticking.grown(1).positions() {
      let mut chunk = g.generate_terrain(pos);
      chunk.status = ChunkStatus::Full;
      world.insert_chunk(chunk);
    }
    let ticking: Vec<ChunkPos> = ticking.positions().collect();
    for &pos in &ticking {
      assert_eq!(world.wake_fluids(pos), 0, "{pos:?} has water that runs");
    }
    // Not even an update of each of its cells moves it.
    let water = c.blocks.id(BlockKind::Water);
    let area = AetherPlan.wards()[1];
    let of = |world: &World| -> Vec<BlockStateId> {
      let cells = area.cells();
      cells.map(|at| world.block(at).expect("loaded")).collect()
    };
    let before = of(&world);
    let mut wet = 0;
    for (at, &state) in area.cells().zip(&before) {
      if c.blocks.kind_of(state) == BlockKind::Water {
        world.schedule_tick(at, water, 1);
        wet += 1;
      }
    }
    assert_eq!(wet, 25 + 3 * 21, "the pool, and what runs over");
    for _ in 0..200 {
      world.tick_clock();
      world.tick_blocks(&ticking, &[]);
    }
    assert_eq!(of(&world), before);
    // It is the ward that holds it.
    world.set_wards(Vec::new());
    assert!(world.wake_fluids(ChunkPos::new(-1, 0)) > 0);
  }

  #[test]
  fn r616_the_named_places_are_what_their_names_say() {
    let cells = all_cells();
    let kind = |at: BlockPos| kind_at(&cells, at);
    let plan = AetherPlan;
    assert_eq!(plan.bed(), BlockPos::new(9, 213, 3));
    assert!(matches!(kind(plan.bed()), BlockKind::Bed(_)));
    assert_eq!(plan.bedside(), BlockPos::new(8, 213, 2));
    assert_eq!(cells[&plan.bedside()], BlockStateId::AIR);
    assert_eq!(plan.food_chest(), BlockPos::new(-3, 213, 5));
    assert_eq!(kind(plan.food_chest()), BlockKind::Chest);
    assert_eq!(plan.gear_chest(), BlockPos::new(5, 213, 1));
    assert_eq!(kind(plan.gear_chest()), BlockKind::Chest);
    assert_eq!(plan.fire(), BlockPos::new(-8, 213, -3));
    assert_eq!(kind(plan.fire()), BlockKind::Brazier);
    assert_eq!(kind(plan.bell()), BlockKind::Bell);
    assert_eq!(cells[&plan.doorstep()], BlockStateId::AIR);
    for (water, cells) in [(plan.bath(), 12), (plan.pool(), 25)] {
      assert_eq!(water.volume(), cells);
      assert!(water.cells().all(|at| kind(at) == BlockKind::Water));
    }
    assert_eq!(plan.bath().lo, [6, 212, -5]);
    assert_eq!(plan.house().lo, [-9, 211, -8]);
    assert_eq!(plan.house().hi, [11, 221, 10]);
    let door = kind(LONE_DOOR);
    assert_eq!(door, BlockKind::WoodDoor(WoodType::DarkOak));
    // Whoever stands on the ground of the plan is not yet in the white,
    // and no ground of it lies under the end of a fall.
    let feet = f64::from(plan.bell().y);
    assert!(feet >= AetherPlan::FADES_UNDER);
    for (at, state) in &cells {
      let blocks = &Content::get().blocks;
      let dry = !matches!(
        blocks.kind_of(*state),
        BlockKind::Water | BlockKind::Air
      );
      let low = f64::from(at.y) < AetherPlan::FALLS_UNDER;
      assert!(!(dry && low), "{at:?} is ground under the clouds");
    }
  }

  #[test]
  fn r616_there_is_a_place_for_a_flower_of_each_dream_up_to_32() {
    let cells = all_cells();
    let drawn = drawn();
    let flowers = AetherPlan.flowers();
    let places: HashSet<BlockPos> =
      flowers.iter().map(|&(at, _)| at).collect();
    assert_eq!(places.len(), 32);
    for &(at, kind) in &flowers {
      assert_eq!(at.y, 213);
      assert_eq!(drawn.get(&(at.x, at.z)), Some(&'f'), "{at:?}");
      assert!(!cells.contains_key(&at), "{at:?} is taken");
      let ground = kind_at(&cells, at.add(0, -1, 0));
      assert_eq!(ground, BlockKind::GrassBlock, "{kind:?} at {at:?}");
    }
    let marks = drawn.values().filter(|&&sign| sign == 'f').count();
    assert_eq!(marks, 32 + 1, "and the fire of the house");
    assert_eq!(flowers[0].1, SmallFlower::AzureBluet);
    assert_eq!(flowers[7].1, SmallFlower::BlueOrchid);
    assert_eq!(flowers[8].1, SmallFlower::AzureBluet, "they go round");
    assert_eq!(flowers[9].1, SmallFlower::Torchflower, "the tenth");
    assert_eq!(flowers[10].1, SmallFlower::OxeyeDaisy);
  }

  #[test]
  fn r616_grass_and_flowers_grow_on_the_lawn_but_not_beside_the_path() {
    let cells = all_cells();
    let (mut tufts, mut flowers, mut petals) = (0, 0, 0);
    for &at in cells.keys() {
      let kind = kind_at(&cells, at);
      if !is_growth(kind) {
        continue;
      }
      assert_eq!(at.y, 213, "{at:?}");
      let ground = kind_at(&cells, at.add(0, -1, 0));
      assert_eq!(ground, BlockKind::GrassBlock, "{kind:?} at {at:?}");
      if kind == BlockKind::PinkPetals {
        petals += 1;
        continue;
      }
      for dz in -1..=1 {
        for dx in -1..=1 {
          let beside = kind_at(&cells, at.add(dx, -1, dz));
          assert_ne!(beside, BlockKind::DirtPath, "{kind:?} at {at:?}");
        }
      }
      if kind == BlockKind::ShortGrass {
        tufts += 1;
      } else {
        flowers += 1;
      }
    }
    assert!((30..=90).contains(&tufts), "{tufts} tufts of grass");
    assert!((5..=30).contains(&flowers), "{flowers} flowers");
    assert!((20..=45).contains(&petals), "{petals} beds of petals");
  }
}
