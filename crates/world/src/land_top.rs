//! LandTop: what a map shows of one column of land, as it is seen from
//! above (docs/aether_design.md, 10.1; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockStateId, Content, StateFlags, StateInfo};
use haiku_core::DimensionHeights;

use crate::{Chunk, HeightmapKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The top layer of the roof of the Nether, 127: the last one of its
/// logical height (Spec 1.1.2).
pub(crate) const ROOF: i32 = DimensionHeights::NETHER.min_y
  + DimensionHeights::NETHER.logical_height
  - 1;

/// The highest layer in which land under a roof is cut open (APPROX, R619):
/// the layer beneath the top of the roof, so that the cut never lies in the
/// open air over it.
pub(crate) const UNDER_ROOF: i32 = ROOF - 1;

/// How many cells under a block the ground is looked for (APPROX, R619).
/// Enough for a fence on a wall or a cane of three, and few enough that a
/// bridge does not show the valley beneath it as its ground.
const GROUND_REACH: i32 = 4;

/// How many cells a cut that meets rock looks upward for an open cell
/// (APPROX, R619). A step in the floor of a cavern is seldom higher, and
/// what lies farther up is another cavern.
const LEDGE_REACH: i32 = 24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a map shows of one column of land (R619).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandTop {
  /// The block that is seen from above. In rock it is the block in the
  /// layer of the cut.
  pub top: BlockStateId,
  /// What that block stands on, or the floor under a fluid. It is `top`
  /// itself for a full cube, and where there is no ground near.
  pub ground: BlockStateId,
  /// The layer of the land: that of `top`, or for something that stops no
  /// body, such as a plant or a rail, that of what it stands on.
  pub y: i16,
  /// How deep the fluid is, in blocks; 0 where `top` is none, and 255 for
  /// all that is deeper.
  pub depth: u8,
  /// The biome of the column.
  pub biome: Biome,
  /// Whether the cut goes through rock here, with nothing open near.
  pub rock: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandTop {
  /// What is seen of column (`lx`, `lz`) of `chunk`, or `None` for a column
  /// that holds nothing.
  ///
  /// Without an `eye` it is seen from the sky. With one the land is cut open
  /// in that layer, as it is under a roof: an open column shows its first
  /// floor or fluid under the cut, one that is solid there the first ledge
  /// over it, and one with neither is rock.
  ///
  /// The layers are those of the chunk, whatever dimension it came from, so
  /// nothing that a file holds ends the thread that reads it.
  ///
  /// # Panics
  ///
  /// When `lx` or `lz` is above 15.
  pub fn of(
    chunk: &Chunk,
    lx: u8,
    lz: u8,
    eye: Option<i32>,
    c: &Content,
  ) -> Option<LandTop> {
    let Some(eye) = eye else {
      let over = chunk.height(HeightmapKind::WorldSurface, lx, lz);
      let empty = over == chunk.heights().min_y;
      return (!empty).then(|| seen_at(chunk, lx, over - 1, lz, c));
    };
    let heights = chunk.heights();
    let eye = eye.clamp(heights.min_y, heights.max_y());
    let info = |y: i32| c.blocks.info(chunk.block(lx, y, lz));
    if !stops_body(info(eye)) {
      let floor =
        (heights.min_y..=eye).rev().find(|&y| is_floor(info(y)))?;
      // A plant or a rail on that floor is seen before it.
      let top = if floor < eye && !is_air(info(floor + 1)) {
        floor + 1
      } else {
        floor
      };
      return Some(seen_at(chunk, lx, top, lz, c));
    }
    // APPROX (R619): under the roof what is open over the roof is no ledge.
    // Without that every column of rock in the upper caverns would show the
    // bare top of the roof, as a plain round the place.
    let highest = if eye > UNDER_ROOF {
      heights.max_y()
    } else {
      heights.max_y().min(UNDER_ROOF)
    };
    let limit = highest.min(eye + LEDGE_REACH);
    let open = (eye + 1..=limit).find(|&y| !stops_body(info(y)));
    let Some(open) = open else {
      let state = chunk.block(lx, eye, lz);
      return Some(LandTop {
        top: state,
        ground: state,
        y: layer(eye),
        depth: 0,
        biome: chunk.biome(lx, lz),
        rock: true,
      });
    };
    let top = if is_air(info(open)) { open - 1 } else { open };
    Some(seen_at(chunk, lx, top, lz, c))
  }
}

/// The column (`lx`, `lz`) with its block in layer `y` as the one that is
/// seen, which is not air.
fn seen_at(chunk: &Chunk, lx: u8, y: i32, lz: u8, c: &Content) -> LandTop {
  let lowest = chunk.heights().min_y;
  let state = |y: i32| chunk.block(lx, y, lz);
  let info = |y: i32| c.blocks.info(state(y));
  let near = || (lowest.max(y - GROUND_REACH)..y).rev();
  let seen = info(y);
  // The block of the ground, the layer of the land, and the depth.
  let (ground, land, depth) = if stops_body(seen) {
    let ground = if is_cube(seen) {
      Some(y)
    } else {
      near().find(|&under| is_cube(info(under)))
    };
    (ground, y, 0)
  } else if seen.fluid.is_some() {
    let floor = (lowest..y).rev().find(|&under| stops_body(info(under)));
    let depth = match floor {
      Some(floor) => y - floor,
      // It hangs over nothing at all.
      None => y - lowest + 1,
    };
    (floor, y, depth)
  } else {
    let ground = near().find(|&under| is_floor(info(under)));
    let land = match ground {
      Some(under) => under,
      // A long vine or a web in the air is its own ground.
      None => y,
    };
    (ground, land, 0)
  };
  LandTop {
    top: state(y),
    ground: ground.map_or(state(y), state),
    y: layer(land),
    depth: depth.min(i32::from(u8::MAX)) as u8,
    biome: chunk.biome(lx, lz),
    rock: false,
  }
}

/// Whether a block of these facts stops a body.
pub(crate) fn stops_body(info: &StateInfo) -> bool {
  info.flags.contains(StateFlags::MOTION_BLOCKING)
}

/// Whether a block of these facts fills its cell.
fn is_cube(info: &StateInfo) -> bool {
  info.flags.contains(StateFlags::FULL_CUBE)
}

/// Whether a block of these facts is air.
fn is_air(info: &StateInfo) -> bool {
  info.flags.contains(StateFlags::AIR)
}

/// Whether the land may end on a block of these facts: it stops a body or
/// is a fluid.
fn is_floor(info: &StateInfo) -> bool {
  stops_body(info) || info.fluid.is_some()
}

/// The layer `y` of a chunk as a map keeps it.
///
/// # Panics
///
/// When `y` does not fit an `i16`, which no layer of a chunk does: its
/// heightmaps hold them as `i16` too, and `Chunk::decode` refuses others.
fn layer(y: i32) -> i16 {
  i16::try_from(y).expect("the layers of a chunk fit an i16")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, DyeColor, LeafType, RockKind, WoodType};
  use haiku_core::ChunkPos;

  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);
  const NETHERRACK: BlockKind = BlockKind::Rock(RockKind::Netherrack);

  /// A chunk whose column (3, 5) holds these blocks, each from its first
  /// layer to its last.
  fn column(
    heights: DimensionHeights,
    blocks: &[(i32, i32, BlockKind)],
  ) -> Chunk {
    let c = Content::get();
    let mut chunk = Chunk::new(ChunkPos::new(0, 0), heights);
    chunk.set_biome(0, 1, Biome::Taiga);
    for &(from, to, kind) in blocks {
      for y in from..=to {
        chunk.set_raw(3, y, 5, c.blocks.default_state(kind), c);
      }
    }
    chunk
  }

  /// That column of the Overworld from above: the kinds of its top and its
  /// ground, its layer and its depth.
  fn above(
    blocks: &[(i32, i32, BlockKind)],
  ) -> (BlockKind, BlockKind, i16, u8) {
    let chunk = column(DimensionHeights::OVERWORLD, blocks);
    let seen = LandTop::of(&chunk, 3, 5, None, Content::get());
    told(seen.expect("the column holds something"))
  }

  /// The kinds of the top and the ground of `seen`, its layer and its
  /// depth, of a column that is not rock.
  fn told(seen: LandTop) -> (BlockKind, BlockKind, i16, u8) {
    let blocks = &Content::get().blocks;
    assert!(!seen.rock, "{seen:?}");
    assert_eq!(seen.biome, Biome::Taiga);
    let (top, ground) =
      (blocks.kind_of(seen.top), blocks.kind_of(seen.ground));
    (top, ground, seen.y, seen.depth)
  }

  /// That column of the Nether, cut open in layer `eye`.
  fn cut(eye: i32, blocks: &[(i32, i32, BlockKind)]) -> LandTop {
    let chunk = column(DimensionHeights::NETHER, blocks);
    LandTop::of(&chunk, 3, 5, Some(eye), Content::get())
      .expect("the column holds something")
  }

  #[test]
  fn r619_a_full_cube_is_its_own_ground() {
    let grass = BlockKind::GrassBlock;
    assert_eq!(
      above(&[(60, 69, STONE), (70, 70, grass)]),
      (grass, grass, 70, 0)
    );
    let leaves = BlockKind::Leaves(LeafType::Oak);
    let tree = [(70, 70, grass), (76, 78, leaves)];
    assert_eq!(above(&tree), (leaves, leaves, 78, 0));
  }

  #[test]
  fn r619_an_empty_column_is_no_land() {
    let chunk = column(DimensionHeights::OVERWORLD, &[]);
    assert_eq!(LandTop::of(&chunk, 3, 5, None, Content::get()), None);
    let chunk = column(DimensionHeights::NETHER, &[]);
    assert_eq!(LandTop::of(&chunk, 3, 5, Some(50), Content::get()), None);
  }

  #[test]
  fn r619_water_shows_its_floor_and_how_deep_it_is() {
    let (sand, water) = (BlockKind::Sand, BlockKind::Water);
    let lake = [(40, 50, sand), (51, 62, water)];
    assert_eq!(above(&lake), (water, sand, 62, 12));
    let sea = [(-60, -60, sand), (-59, 300, water)];
    assert_eq!(above(&sea), (water, sand, 300, u8::MAX));
    let hanging = [(-64, -63, water)];
    assert_eq!(above(&hanging), (water, water, -63, 2));
  }

  #[test]
  fn r619_what_is_no_full_cube_shows_the_cube_under_it() {
    let oak = WoodType::Oak;
    let slab = BlockKind::RockSlab(RockKind::Stone);
    let path = [(60, 70, STONE), (71, 71, slab)];
    assert_eq!(above(&path), (slab, STONE, 71, 0));
    let planks = BlockKind::Planks(oak);
    let carpet = BlockKind::Carpet(DyeColor::Red);
    let floor = [(70, 70, planks), (71, 71, carpet)];
    assert_eq!(above(&floor), (carpet, planks, 71, 0));
    let fence = BlockKind::Fence(oak);
    let high = [(70, 70, STONE), (71, 74, fence)];
    assert_eq!(above(&high), (fence, STONE, 74, 0), "4 cells under it");
    let higher = [(70, 70, STONE), (71, 75, fence)];
    assert_eq!(above(&higher), (fence, fence, 75, 0), "too far down");
  }

  #[test]
  fn r619_a_plant_snow_and_a_rail_lie_on_the_land() {
    let grass = BlockKind::GrassBlock;
    for thing in [
      BlockKind::ShortGrass,
      BlockKind::SnowLayer,
      BlockKind::Rail,
      BlockKind::Torch,
    ] {
      let land = [(70, 70, grass), (71, 71, thing)];
      assert_eq!(above(&land), (thing, grass, 70, 0));
    }
    let planks = BlockKind::Planks(WoodType::Oak);
    let rail = BlockKind::Rail;
    let bridge = [(50, 50, STONE), (80, 80, planks), (81, 81, rail)];
    assert_eq!(above(&bridge), (rail, planks, 80, 0));
    let slab = BlockKind::RockSlab(RockKind::Stone);
    let half = [(70, 70, STONE), (71, 71, slab), (72, 72, rail)];
    assert_eq!(above(&half), (rail, slab, 71, 0), "it stops a body");
    let vine = BlockKind::Vine;
    let hanging = [(60, 60, STONE), (70, 78, vine)];
    assert_eq!(above(&hanging), (vine, vine, 78, 0));
  }

  #[test]
  fn r619_the_nether_is_cut_open_down_to_the_floor_or_the_lava() {
    let (rock, lava) = (NETHERRACK, BlockKind::Lava);
    let bedrock = BlockKind::Bedrock;
    let roof = [(61, 126, rock), (127, 127, bedrock)];
    let hall = [&[(0, 40, rock)][..], &roof[..]].concat();
    assert_eq!(told(cut(50, &hall)), (rock, rock, 40, 0));
    assert_eq!(told(cut(41, &hall)), (rock, rock, 40, 0));
    let sea = [&[(0, 20, rock), (21, 31, lava)][..], &roof[..]].concat();
    assert_eq!(told(cut(50, &sea)), (lava, rock, 31, 11));
    // In the lava itself the cut is the surface.
    assert_eq!(told(cut(25, &sea)), (lava, rock, 25, 5));
    let torch = [&hall[..], &[(41, 41, BlockKind::Torch)][..]].concat();
    assert_eq!(told(cut(50, &torch)), (BlockKind::Torch, rock, 40, 0));
    assert_eq!(told(cut(41, &torch)), (BlockKind::Torch, rock, 40, 0));
  }

  #[test]
  fn r619_rock_in_the_cut_shows_the_ledge_over_it() {
    let rock = NETHERRACK;
    let ledge = |top: i32| cut(50, &[(0, top, rock), (100, 127, rock)]);
    assert_eq!(told(ledge(50)), (rock, rock, 50, 0));
    assert_eq!(told(ledge(73)), (rock, rock, 73, 0), "24 cells up");
    let deep = ledge(74);
    assert!(deep.rock);
    assert_eq!((deep.y, deep.depth), (50, 0));
    assert_eq!(Content::get().blocks.kind_of(deep.top), rock);
    let lava = [(0, 55, rock), (56, 57, BlockKind::Lava)];
    let pool = told(cut(50, &lava));
    assert_eq!(pool, (BlockKind::Lava, rock, 56, 1));
  }

  #[test]
  fn r619_the_cut_stays_under_the_roof_unless_it_lies_over_it() {
    let (rock, bedrock) = (NETHERRACK, BlockKind::Bedrock);
    assert_eq!((ROOF, UNDER_ROOF), (127, 126));
    // A hall that is open up to the highest cut.
    let hall = [(0, 100, rock), (127, 127, bedrock)];
    assert_eq!(told(cut(126, &hall)), (rock, rock, 100, 0));
    // Massive rock: what is open over the roof is not seen from under it.
    let massive = [(0, 126, rock), (127, 127, bedrock)];
    assert!(cut(126, &massive).rock);
    assert!(cut(110, &massive).rock);
    // On the roof: the roof itself, and a tower that is built on it.
    assert_eq!(told(cut(134, &massive)), (bedrock, bedrock, 127, 0));
    let tower = [&massive[..], &[(128, 140, STONE)][..]].concat();
    assert_eq!(told(cut(134, &tower)), (STONE, STONE, 140, 0));
  }

  #[test]
  fn r619_a_cut_outside_the_layers_of_a_chunk_is_moved_into_them() {
    let chunk = column(DimensionHeights::NETHER, &[(0, 10, STONE)]);
    let c = Content::get();
    let high = LandTop::of(&chunk, 3, 5, Some(i32::MAX), c);
    assert_eq!(told(high.expect("land")), (STONE, STONE, 10, 0));
    let low = LandTop::of(&chunk, 3, 5, Some(i32::MIN), c);
    assert_eq!(told(low.expect("land")), (STONE, STONE, 10, 0));
  }
}
