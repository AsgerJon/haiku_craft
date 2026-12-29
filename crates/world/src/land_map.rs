//! LandMap: the land round one point, as the dream shows it on an island of
//! its own (docs/aether_design.md, 10.1; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::RangeInclusive;

use haiku_content::{Biome, BlockStateId, Content};
use haiku_core::{BlockPos, ChunkPos, CHUNK_WIDTH};

use crate::land_top::{stops_body, LandTop, ROOF, UNDER_ROOF};
use crate::{Chunk, HeightmapKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far over the point land under a roof is cut open, in blocks (APPROX,
/// R619): over the head of one who stands there and over a common ceiling,
/// and low enough that the cut stays in the cavern of the point.
const EYE_OVER: i32 = 6;

/// How many blocks that stop a body may lie over a point that still counts
/// as one of the surface (APPROX, R619). The floors, the roof and the attic
/// of a house are fewer.
const COVERED_BY: usize = 12;

/// Columns along one side of the square that holds the map (structural:
/// `REACH` to both sides and the middle one).
const SIDE: i64 = 2 * LandMap::REACH as i64 + 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The land within `REACH` blocks of a point: one `LandTop` for each of its
/// 12,853 columns that was read and holds something (R619).
///
/// It is filled from chunks, in any order, and never makes land: a column of
/// a chunk that nobody gave it stays empty, and is drawn as cloud.
#[derive(Clone, Debug, PartialEq)]
pub struct LandMap {
  /// The point.
  centre: BlockPos,
  /// The layer in which the land is cut open, for land under a roof.
  eye: Option<i32>,
  /// The columns, row by row from the north west corner of the square. Those
  /// outside the circle stay empty.
  tops: Vec<Option<LandTop>>,
  /// The block at the point, once its own chunk was taken.
  mark: Option<BlockStateId>,
  /// The biome at the point, once its own chunk was taken.
  biome: Option<Biome>,
  /// How deep the point lies under its land, 0 for one of the surface.
  depth: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandMap {
  /// How far the map reaches from its point, in blocks (APPROX, R619). It
  /// makes an island of 129 texels, one to a block.
  pub const REACH: i32 = 64;

  /// A map round `centre` that holds no land yet. `roofed` is true in a
  /// dimension with a ceiling, whose land is cut open over the point.
  ///
  /// The cut never lies above the layer under the top of the roof, unless
  /// the point itself lies over the roof.
  pub fn new(centre: BlockPos, roofed: bool) -> LandMap {
    let over = centre.y.saturating_add(EYE_OVER);
    let eye = if centre.y > ROOF {
      over
    } else {
      over.min(UNDER_ROOF)
    };
    LandMap {
      centre,
      eye: roofed.then_some(eye),
      tops: vec![None; (SIDE * SIDE) as usize],
      mark: None,
      biome: None,
      depth: 0,
    }
  }

  /// The chunks that hold a column of a map round `centre`, row by row: 62
  /// to 69 of them, by where in its chunk the point lies.
  pub fn chunks(centre: BlockPos) -> Vec<ChunkPos> {
    let mut found = Vec::new();
    for z in chunk_span(centre.z) {
      for x in chunk_span(centre.x) {
        // The column of the chunk that is nearest to the point.
        let (dx, dz) = (gap(centre.x, x), gap(centre.z, z));
        if slot(dx, dz).is_some() {
          found.push(ChunkPos::new(x, z));
        }
      }
    }
    found
  }

  /// Takes in the columns of `chunk` that lie on the map, and what the point
  /// itself is when it lies in that chunk.
  pub fn take(&mut self, chunk: &Chunk, c: &Content) {
    let first = |chunk: i32, centre: i32| {
      i64::from(chunk) * i64::from(CHUNK_WIDTH) - i64::from(centre)
    };
    let west = first(chunk.pos.x, self.centre.x);
    let north = first(chunk.pos.z, self.centre.z);
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        let at = slot(west + i64::from(lx), north + i64::from(lz));
        if let Some(at) = at {
          self.tops[at] = LandTop::of(chunk, lx, lz, self.eye, c);
        }
      }
    }
    if chunk.pos == self.centre.chunk() {
      self.take_point(chunk, c);
    }
  }

  /// Takes in what the point itself is, which lies in `chunk`.
  fn take_point(&mut self, chunk: &Chunk, c: &Content) {
    let lx = self.centre.x.rem_euclid(CHUNK_WIDTH) as u8;
    let lz = self.centre.z.rem_euclid(CHUNK_WIDTH) as u8;
    self.biome = Some(chunk.biome(lx, lz));
    let y = self.centre.y;
    if !chunk.heights().contains_y(y) {
      // Nothing is built there, and the chunk was read all the same.
      self.mark = Some(BlockStateId::AIR);
      return;
    }
    self.mark = Some(chunk.block(lx, y, lz));
    // Land that is cut open over the point does not cover it.
    if self.eye.is_some() {
      return;
    }
    let surface = chunk.height(HeightmapKind::OceanFloor, lx, lz) - 1;
    let cover = (y + 1..=surface)
      .filter(|&over| stops_body(c.blocks.info(chunk.block(lx, over, lz))))
      .count();
    self.depth = if cover > COVERED_BY { surface - y } else { 0 };
  }

  /// The column `dx` blocks east and `dz` blocks south of the point. `None`
  /// where the map does not reach, and for land that nobody has seen.
  pub fn top(&self, dx: i32, dz: i32) -> Option<LandTop> {
    self.tops[slot(i64::from(dx), i64::from(dz))?]
  }

  /// The point that the map lies round.
  pub fn centre(&self) -> BlockPos {
    self.centre
  }

  /// Whether the land lies under a roof, as in the Nether, so that the map
  /// shows it cut open.
  pub fn is_roofed(&self) -> bool {
    self.eye.is_some()
  }

  /// The block at the point, a bed or an anchor as long as it stands there.
  /// `None` only when the chunk of the point was not taken: then nobody can
  /// say what is there.
  pub fn mark(&self) -> Option<BlockStateId> {
    self.mark
  }

  /// The biome at the point, `None` as in `mark`.
  pub fn biome(&self) -> Option<Biome> {
    self.biome
  }

  /// How many blocks the point lies under the surface of its column, or 0
  /// when no more than 12 blocks that stop a body lie over it: a bed in a
  /// house is one of the surface. It is 0 in land under a roof, which is cut
  /// open over the point.
  pub fn depth_of_point(&self) -> i32 {
    self.depth
  }
}

/// The place in the list of the column `dx` east and `dz` south of the
/// point, or `None` outside the circle.
fn slot(dx: i64, dz: i64) -> Option<usize> {
  let reach = i64::from(LandMap::REACH);
  let near = -reach..=reach;
  if !near.contains(&dx) || !near.contains(&dz) {
    return None;
  }
  if dx * dx + dz * dz > reach * reach {
    return None;
  }
  Some(((dz + reach) * SIDE + dx + reach) as usize)
}

/// The chunk indices along one axis that a map round `centre` may meet.
fn chunk_span(centre: i32) -> RangeInclusive<i32> {
  let first = centre.saturating_sub(LandMap::REACH);
  let last = centre.saturating_add(LandMap::REACH);
  first.div_euclid(CHUNK_WIDTH)..=last.div_euclid(CHUNK_WIDTH)
}

/// How far the blocks of the chunk index `chunk` lie from the block `at`
/// along one axis, 0 when it is one of them.
fn gap(at: i32, chunk: i32) -> i64 {
  let at = i64::from(at);
  let first = i64::from(chunk) * i64::from(CHUNK_WIDTH);
  let last = first + i64::from(CHUNK_WIDTH) - 1;
  (first - at).max(at - last).max(0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, DyeColor, LeafType, RockKind, WoodType};
  use haiku_core::DimensionHeights;
  use std::collections::BTreeSet;

  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);
  const NETHERRACK: BlockKind = BlockKind::Rock(RockKind::Netherrack);
  const GRASS: BlockKind = BlockKind::GrassBlock;
  const PLANKS: BlockKind = BlockKind::Planks(WoodType::Oak);
  const LEAVES: BlockKind = BlockKind::Leaves(LeafType::Oak);
  const BED: BlockKind = BlockKind::Bed(DyeColor::White);

  /// Blocks of one kind in a column, from the first layer to the last.
  type Run = (i32, i32, BlockKind);

  /// The point of the small land of the tests, far from the origin and
  /// beside a border of its chunk.
  const POINT: BlockPos = BlockPos::new(-1_000, 22, 2_047);

  /// The chunks of a map round `centre`, whose column `dx` east and `dz`
  /// south of it holds the blocks that `land` names.
  fn build(
    centre: BlockPos,
    heights: DimensionHeights,
    land: fn(i32, i32) -> Vec<Run>,
  ) -> Vec<Chunk> {
    let c = Content::get();
    let made = |pos: ChunkPos| {
      let mut chunk = Chunk::new(pos, heights);
      for lz in 0..16_u8 {
        for lx in 0..16_u8 {
          let dx = pos.min_block_x() + i32::from(lx) - centre.x;
          let dz = pos.min_block_z() + i32::from(lz) - centre.z;
          for (from, to, kind) in land(dx, dz) {
            let state = c.blocks.default_state(kind);
            for y in from..=to {
              chunk.set_raw(lx, y, lz, state, c);
            }
          }
        }
      }
      chunk
    };
    LandMap::chunks(centre).into_iter().map(made).collect()
  }

  /// A small land of the Overworld: a hill in the north, a lake in the
  /// south, a tree in the east, snow in the west, a rail on a bridge over
  /// the lake, and a bed in a hole deep under it all.
  fn small_land(dx: i32, dz: i32) -> Vec<Run> {
    if dx == 0 && dz == 0 {
      let bed = (POINT.y, POINT.y, BED);
      return vec![(20, 21, STONE), bed, (25, 69, STONE), (70, 70, GRASS)];
    }
    if dz >= 20 {
      let lake = vec![(50, 50, BlockKind::Sand), (51, 69, BlockKind::Water)];
      let bridge = vec![(74, 74, PLANKS), (75, 75, BlockKind::Rail)];
      return if dx == 10 { [lake, bridge].concat() } else { lake };
    }
    let height = if dz <= -10 { 70 + (-dz - 10) / 4 } else { 70 };
    let mut land = vec![(height, height, GRASS)];
    if (30..=34).contains(&dx) && dz.abs() <= 2 {
      land.push((76, 78, LEAVES));
    } else if dx <= -40 {
      land.push((height + 1, height + 1, BlockKind::SnowLayer));
    }
    land
  }

  /// The kinds of top and ground, the layer and the depth of a column.
  fn told(
    map: &LandMap,
    dx: i32,
    dz: i32,
  ) -> (BlockKind, BlockKind, i16, u8) {
    let blocks = &Content::get().blocks;
    let seen = map.top(dx, dz).expect("the column was read");
    assert!(!seen.rock, "{seen:?}");
    let (top, ground) =
      (blocks.kind_of(seen.top), blocks.kind_of(seen.ground));
    (top, ground, seen.y, seen.depth)
  }

  /// A map round `centre` that has taken in `chunks`, in their order.
  fn taken(centre: BlockPos, roofed: bool, chunks: &[Chunk]) -> LandMap {
    let mut map = LandMap::new(centre, roofed);
    for chunk in chunks {
      map.take(chunk, Content::get());
    }
    map
  }

  #[test]
  fn r619_a_map_needs_62_to_69_chunks_and_no_other() {
    let mut met = BTreeSet::new();
    for x in 0..16 {
      for z in 0..16 {
        met.insert(LandMap::chunks(BlockPos::new(x, 70, z)).len());
      }
    }
    assert_eq!((met.first(), met.last()), (Some(&62), Some(&69)));
    for centre in [
      BlockPos::new(0, 70, 0),
      BlockPos::new(7, 70, -9),
      BlockPos::new(-1, 70, 1_600),
    ] {
      let mut columns = 0;
      let mut wanted = BTreeSet::new();
      for dz in -64..=64 {
        for dx in -64..=64 {
          if dx * dx + dz * dz <= 64 * 64 {
            columns += 1;
            wanted.insert(centre.add(dx, 0, dz).chunk());
          }
        }
      }
      assert_eq!(columns, 12_853);
      let chunks = LandMap::chunks(centre);
      let found: BTreeSet<ChunkPos> = chunks.iter().copied().collect();
      assert_eq!(found.len(), chunks.len(), "none is named twice");
      assert_eq!(found, wanted);
    }
  }

  #[test]
  fn r619_a_map_shows_hill_lake_tree_snow_and_bridge() {
    let chunks = build(POINT, DimensionHeights::OVERWORLD, small_land);
    let map = taken(POINT, false, &chunks);
    assert_eq!(map.centre(), POINT);
    let water = BlockKind::Water;
    assert_eq!(told(&map, 5, 5), (GRASS, GRASS, 70, 0));
    assert_eq!(told(&map, 0, -50), (GRASS, GRASS, 80, 0), "the hill");
    assert_eq!(told(&map, 0, 40), (water, BlockKind::Sand, 69, 19));
    assert_eq!(told(&map, 10, 40), (BlockKind::Rail, PLANKS, 74, 0));
    assert_eq!(told(&map, 32, 0), (LEAVES, LEAVES, 78, 0));
    assert_eq!(told(&map, -50, 0), (BlockKind::SnowLayer, GRASS, 70, 0));
    // Its rim, and what lies beyond it.
    for (dx, dz) in [(64, 0), (-64, 0), (0, 64), (0, -64)] {
      assert!(map.top(dx, dz).is_some(), "({dx}, {dz})");
    }
    for (dx, dz) in [(65, 0), (0, -65), (46, 46), (i32::MIN, i32::MAX)] {
      assert_eq!(map.top(dx, dz), None, "({dx}, {dz})");
    }
    let columns = (-64..=64)
      .flat_map(|dz| (-64..=64).map(move |dx| (dx, dz)))
      .filter(|&(dx, dz)| map.top(dx, dz).is_some())
      .count();
    assert_eq!(columns, 12_853, "every column was read");
  }

  #[test]
  fn r619_a_bed_deep_under_the_ground_tells_how_deep() {
    let chunks = build(POINT, DimensionHeights::OVERWORLD, small_land);
    let map = taken(POINT, false, &chunks);
    let mark = map.mark().expect("its chunk was read");
    assert_eq!(Content::get().blocks.kind_of(mark), BED);
    assert_eq!(map.biome(), Some(Biome::Plains));
    assert_eq!(map.depth_of_point(), 48, "from layer 22 up to layer 70");
    assert!(!map.is_roofed());
    // The land over it is seen, and not the hole.
    assert_eq!(told(&map, 0, 0), (GRASS, GRASS, 70, 0));
  }

  #[test]
  fn r619_a_house_over_a_bed_does_not_make_it_deep() {
    let house = |_: i32, _: i32| {
      vec![(68, 69, STONE), (70, 70, BED), (74, 85, PLANKS)]
    };
    let at = BlockPos::new(8, 70, 8);
    let chunks = build(at, DimensionHeights::OVERWORLD, house);
    let map = taken(at, false, &chunks);
    assert_eq!(map.depth_of_point(), 0, "12 cells lie over it");
    let below = BlockPos::new(8, 68, 8);
    let map = taken(below, false, &chunks);
    assert_eq!(map.depth_of_point(), 17, "14 cells lie over this one");
  }

  #[test]
  fn r619_the_order_of_the_chunks_changes_nothing() {
    let mut chunks = build(POINT, DimensionHeights::OVERWORLD, small_land);
    let map = taken(POINT, false, &chunks);
    chunks.reverse();
    assert_eq!(taken(POINT, false, &chunks), map);
    chunks.rotate_left(17);
    assert_eq!(taken(POINT, false, &chunks), map);
    // A chunk that lies beside the map brings nothing.
    let mut more = map.clone();
    let mut far = chunks[0].clone();
    far.pos = ChunkPos::new(0, 0);
    more.take(&far, Content::get());
    assert_eq!(more, map);
  }

  #[test]
  fn r619_only_the_chunk_of_the_point_says_what_is_there() {
    let chunks = build(POINT, DimensionHeights::OVERWORLD, small_land);
    let own = POINT.chunk();
    let mut outside = chunks.clone();
    outside.retain(|chunk| chunk.pos != own);
    let mut inside = chunks;
    inside.retain(|chunk| chunk.pos == own);
    assert_eq!(inside.len(), 1);
    let map = taken(POINT, false, &outside);
    assert_eq!((map.mark(), map.biome()), (None, None));
    assert_eq!(map.depth_of_point(), 0);
    assert_eq!(map.top(0, 0), None, "land that nobody has read");
    assert!(map.top(0, 40).is_some());
    let map = taken(POINT, false, &inside);
    assert!(map.mark().is_some());
    assert_eq!(map.top(0, 40), None);
    // A point over all layers is nothing, and that is known.
    let sky = BlockPos::new(POINT.x, 4_000, POINT.z);
    let map = taken(sky, false, &inside);
    assert_eq!(map.mark(), Some(BlockStateId::AIR));
  }

  /// A hall of the Nether round the point, 20 blocks wide, in rock with a
  /// ledge in the west and the roof over all.
  fn nether(dx: i32, dz: i32) -> Vec<Run> {
    let roof = (127, 127, BlockKind::Bedrock);
    if dx.abs() <= 10 && dz.abs() <= 10 {
      return vec![(39, 40, NETHERRACK), (60, 126, NETHERRACK), roof];
    }
    if dx < -10 {
      return vec![(39, 55, NETHERRACK), (70, 126, NETHERRACK), roof];
    }
    vec![(39, 126, NETHERRACK), roof]
  }

  #[test]
  fn r619_the_nether_is_cut_open_six_blocks_over_the_point() {
    let at = BlockPos::new(3, 41, -5);
    let chunks = build(at, DimensionHeights::NETHER, nether);
    let map = taken(at, true, &chunks);
    assert!(map.is_roofed());
    let rock = NETHERRACK;
    assert_eq!(told(&map, 0, 0), (rock, rock, 40, 0), "the floor");
    assert_eq!(told(&map, -20, 0), (rock, rock, 55, 0), "the ledge");
    let massive = map.top(20, 0).expect("it was read");
    assert!(massive.rock);
    assert_eq!(massive.y, 47, "the layer of the cut");
    assert_eq!(map.depth_of_point(), 0, "it is cut open over the point");
    // High under the roof the cut stops at layer 126, over it it does not.
    let rock_at = |y: i32| {
      let at = BlockPos::new(3, y, -5);
      taken(at, true, &chunks).top(20, 0).expect("it was read")
    };
    assert_eq!((rock_at(120).rock, rock_at(120).y), (true, 126));
    assert_eq!((rock_at(127).rock, rock_at(127).y), (true, 126));
    assert_eq!((rock_at(128).rock, rock_at(128).y), (false, 127));
  }

  #[test]
  fn r619_a_point_at_the_end_of_all_numbers_ends_no_thread() {
    let c = Content::get();
    for at in [i32::MIN, i32::MAX] {
      let point = BlockPos::new(at, at, at);
      let chunks = LandMap::chunks(point);
      assert!(chunks.contains(&point.chunk()));
      let mut map = LandMap::new(point, true);
      for pos in chunks {
        map.take(&Chunk::new(pos, DimensionHeights::NETHER), c);
      }
      assert_eq!(map.mark(), Some(BlockStateId::AIR));
    }
  }
}
