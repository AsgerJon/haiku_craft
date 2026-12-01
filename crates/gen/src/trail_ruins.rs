//! The Trail Ruins of Spec 3.9: two mud brick houses on a gravel road,
//! with suspicious gravel in the houses, planned from the seed of its start
//! (R358).
//!
//! The spec gives the ruins' pools by name (L1321) and its archaeology by
//! rule (L1322 to L1324), but no places, so the layout is procedural
//! (APPROX): a road of gravel across the footprint, and two houses of 13
//! blocks square with mud brick walls, a gravel floor and a packed mud
//! roof. The walls are mud bricks, as the spec names them. Gaps: brushing,
//! which is absent (R241), so the suspicious gravel holds no loot and the
//! archaeology tables (L1322 to L1324) are not built; the towers, halls and
//! rooms of the spec's pools, since the template pools are not built (Spec
//! 3.2, R351); and the decorations of the pools (L1321). The ruins have no
//! chest, since the spec gives none.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R358).
///
/// APPROX: the ruins are 41 blocks square (narrower than the 48 block band
/// of a drawn origin, R351) and 6 high, which the spec does not give.
pub(crate) const SIZE: [i32; 3] = [41, 6, 41];

/// How far below the raw ground the start lies, in blocks (L1319, R358).
///
/// Spec 3.9 starts Trail Ruins 15 blocks below the surface.
pub(crate) const START_DEPTH: i32 = 15;

/// The first and last row of the gravel road, along z (APPROX).
const ROAD: (i32, i32) = (18, 22);

/// The side of a house, in blocks (APPROX).
const HOUSE: i32 = 13;

/// The first column of the west house, which is also its first row
/// (APPROX).
const WEST: i32 = 2;

/// The first column of the east house, which is also its first row
/// (APPROX).
const EAST: i32 = 26;

/// The highest wall layer of a house (APPROX).
const WALL_TOP: i32 = 4;

/// The roof layer of a house (APPROX).
const ROOF_Y: i32 = 5;

/// The suspicious gravel of the west house, as (x, z) columns (APPROX: the
/// spec gives up to 6 per building piece, L1322, and the places are ours).
const WEST_GRAVEL: [(i32, i32); 3] = [(5, 5), (9, 9), (6, 11)];

/// The suspicious gravel of the east house, as (x, z) columns (APPROX).
const EAST_GRAVEL: [(i32, i32); 3] = [(29, 29), (33, 33), (36, 30)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of the Trail Ruins (R358).
///
/// The plan has no random choice: the houses and the road are fixed, so
/// every seed gives the same ruins (APPROX: the spec's pools are not built).
pub(crate) fn grid(_seed: u64) -> PlanGrid {
  let mut grid = PlanGrid::new(SIZE);
  road(&mut grid);
  house(&mut grid, WEST, WEST, WEST_GRAVEL);
  house(&mut grid, EAST, EAST, EAST_GRAVEL);
  grid
}

/// Paints the gravel road across the footprint, along the x axis (APPROX).
fn road(grid: &mut PlanGrid) {
  let gravel = BlockKind::Gravel;
  for z in ROAD.0..=ROAD.1 {
    for x in 0..SIZE[0] {
      grid.set(x, 0, z, PlannedCell::block(gravel));
    }
  }
}

/// Paints a house of `HOUSE` blocks square at `x0`, `z0`: a gravel floor,
/// mud brick walls, air inside, and a packed mud roof (APPROX). The columns
/// of `gravel` hold suspicious gravel in place of the floor (Spec 3.9,
/// L1322).
fn house(grid: &mut PlanGrid, x0: i32, z0: i32, gravel: [(i32, i32); 3]) {
  let x1 = x0 + HOUSE - 1;
  let z1 = z0 + HOUSE - 1;
  let bricks = BlockKind::Rock(RockKind::MudBricks);
  for z in z0..=z1 {
    for x in x0..=x1 {
      let edge = x == x0 || x == x1 || z == z0 || z == z1;
      grid.set(x, 0, z, PlannedCell::block(BlockKind::Gravel));
      grid.set(x, ROOF_Y, z, PlannedCell::block(BlockKind::PackedMud));
      for y in 1..=WALL_TOP {
        let kind = if edge { bricks } else { BlockKind::Air };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  let suspicious = PlannedCell::block(BlockKind::SuspiciousGravel);
  for (x, z) in gravel {
    grid.set(x, 0, z, suspicious);
  }
  let doorway = if x0 == WEST { x1 } else { x0 };
  let mid = (z0 + z1) / 2;
  for y in 1..=2 {
    grid.set(doorway, y, mid, PlannedCell::block(BlockKind::Air));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, SIZE, START_DEPTH};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::BlockKind;

  /// The filled cells of `grid`, in order.
  fn filled(grid: &PlanGrid) -> Vec<PlannedCell> {
    let [w, h, d] = grid.size();
    let mut out = Vec::new();
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          out.extend(grid.get(x, y, z));
        }
      }
    }
    out
  }

  #[test]
  fn r358_the_ruins_are_forty_one_by_six_by_forty_one() {
    assert_eq!(SIZE, [41, 6, 41]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r358_the_ruins_start_fifteen_blocks_below_the_ground() {
    assert_eq!(START_DEPTH, 15, "L1319");
  }

  #[test]
  fn r358_the_ruins_place_suspicious_gravel_without_loot() {
    let cells = filled(&grid(3));
    let sand = cells
      .iter()
      .filter(|c| c.kind == BlockKind::SuspiciousGravel)
      .count();
    assert_eq!(sand, 6);
    assert!(cells.iter().all(|c| c.loot.is_none()));
  }

  #[test]
  fn r358_the_ruins_hold_no_chest_or_barrel() {
    for cell in filled(&grid(3)) {
      assert!(
        !matches!(cell.kind, BlockKind::Chest | BlockKind::Barrel),
        "a container of {:?}",
        cell.kind
      );
    }
  }

  #[test]
  fn r358_the_ruins_are_the_same_for_every_seed() {
    assert_eq!(grid(1), grid(2));
  }
}
