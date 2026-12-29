//! Test helpers: maps of land that is made up here, for the pictures of the
//! islands (docs/aether_design.md, 10; R619). Compiled for tests only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, DyeColor, LeafType, WoodType};
use haiku_core::{BlockPos, DimensionHeights};
use haiku_world::{Chunk, LandMap};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The head of the bed in the house of `hill_with_house`.
pub(crate) const BED_IN_HOUSE: BlockPos = BlockPos::new(-37, 91, 118);

/// The layer of the plain round the hill.
const PLAIN: i32 = 70;

/// The layer of the ground under the house, on the top of the hill.
const HILL_TOP: i32 = 90;

/// How far the house reaches from the bed, in blocks: it is 9 by 9.
const HOUSE_REACH: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Blocks of one kind in a column, from the first layer to the last.
pub(crate) type Run = (i32, i32, BlockKind);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The map round `centre` of land whose column `dx` blocks east and `dz`
/// blocks south of it holds the blocks that `land` names. Later runs write
/// over earlier ones. The biome is Plains everywhere.
pub(crate) fn map_of(
  centre: BlockPos,
  roofed: bool,
  land: impl Fn(i32, i32) -> Vec<Run>,
) -> LandMap {
  let c = Content::get();
  let heights = if roofed {
    DimensionHeights::NETHER
  } else {
    DimensionHeights::OVERWORLD
  };
  let mut map = LandMap::new(centre, roofed);
  for pos in LandMap::chunks(centre) {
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
    map.take(&chunk, c);
  }
  map
}

/// The map of a green hill, 20 blocks high, with a house on its top and the
/// bed `BED_IN_HOUSE` in the house. A lake lies in the south west of the
/// plain round it, and three trees stand in the east.
///
/// The house has walls of oak, 3 blocks high, and a flat roof of dark oak in
/// layer 94, with an eave of one block.
pub(crate) fn hill_with_house() -> LandMap {
  map_of(BED_IN_HOUSE, false, hill)
}

/// The columns of `hill_with_house`.
fn hill(dx: i32, dz: i32) -> Vec<Run> {
  let grass = BlockKind::GrassBlock;
  let (east, south) = (dx.abs(), dz.abs());
  if (dx + 38).pow(2) + (dz - 30).pow(2) <= 14 * 14 {
    let (sand, water) = (BlockKind::Sand, BlockKind::Water);
    return vec![(PLAIN - 5, PLAIN - 5, sand), (PLAIN - 4, PLAIN, water)];
  }
  // Flat under the house and its eave, then down like a flight of steps, so
  // that the plain begins 25 blocks from the bed.
  let away = east.max(south) - HOUSE_REACH - 1;
  let ground = (HILL_TOP - away.max(0)).max(PLAIN);
  let mut runs = vec![(ground, ground, grass)];
  if (east, south) == (0, 0) {
    let bed = BlockKind::Bed(DyeColor::Red);
    runs.push((BED_IN_HOUSE.y, BED_IN_HOUSE.y, bed));
  }
  if east.max(south) == HOUSE_REACH {
    let wall = BlockKind::Planks(WoodType::Oak);
    runs.push((HILL_TOP + 1, HILL_TOP + 3, wall));
  }
  if away <= 0 {
    let roof = BlockKind::Planks(WoodType::DarkOak);
    runs.push((HILL_TOP + 4, HILL_TOP + 4, roof));
  }
  for (x, z) in [(48, -12), (52, 4), (47, 20)] {
    if (dx - x).abs() <= 2 && (dz - z).abs() <= 2 {
      let leaves = BlockKind::Leaves(LeafType::Oak);
      runs.push((PLAIN + 4, PLAIN + 6, leaves));
    }
  }
  runs
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r619_the_hill_of_the_tests_has_its_house_its_bed_and_its_lake() {
    let map = hill_with_house();
    let blocks = &Content::get().blocks;
    let bed = map.mark().expect("the chunk of the bed is there");
    assert_eq!(blocks.kind_of(bed), BlockKind::Bed(DyeColor::Red));
    assert_eq!(map.depth_of_point(), 0, "a roof does not make it deep");
    let seen = |dx: i32, dz: i32| {
      let top = map.top(dx, dz).expect("there is land");
      (blocks.kind_of(top.top), i32::from(top.y), top.depth)
    };
    let roof = BlockKind::Planks(WoodType::DarkOak);
    for (dx, dz) in [(0, 0), (4, -4), (-5, 5)] {
      assert_eq!(seen(dx, dz), (roof, HILL_TOP + 4, 0), "({dx}, {dz})");
    }
    let grass = BlockKind::GrassBlock;
    assert_eq!(seen(6, 0), (grass, HILL_TOP - 1, 0));
    assert_eq!(seen(0, 15), (grass, HILL_TOP - 10, 0));
    assert_eq!(seen(-25, 0), (grass, PLAIN, 0));
    assert_eq!(seen(0, -60), (grass, PLAIN, 0));
    assert_eq!(seen(-38, 30), (BlockKind::Water, PLAIN, 5));
    let leaves = BlockKind::Leaves(LeafType::Oak);
    assert_eq!(seen(52, 4), (leaves, PLAIN + 6, 0));
  }
}
