//! The Woodland Mansion of Spec 3.17.1: a two-storey house of dark oak and
//! cobblestone, with nine rooms on each floor, ten chests and one spawner,
//! planned on a fixed footprint (R358).
//!
//! The spec assembles the mansion from 73 templates on a room grid
//! (L1407), without giving their places. The layout here is procedural
//! (APPROX): a square of 47 blocks, outer walls of cobblestone with glass
//! at the middle of each side, a dark oak floor, a second floor and a roof,
//! and partition walls that make a 3 by 3 grid of rooms on each floor, with
//! a doorway in each partition. Gaps: the vindicators, evokers and allays
//! (L1407), since mobs are absent; the spider spawner is placed, but it
//! spawns nothing, as the mineshaft's does (R355); the discs, Lead, the
//! Enchanted Book and the Vex Armor Trim of the chest table (L1407), since
//! the game lacks them; the stairs, the wall segments and the rooms of the
//! templates, since the template pools are not built (Spec 3.2, R351); and
//! the terrain under the mansion, which the spec leaves unchanged (L1065),
//! so a footprint on a slope floats or is partly buried (APPROX: no
//! foundation).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind, WoodType};
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R358).
///
/// APPROX: the mansion is 47 blocks square, centred on its candidate, and
/// 10 high for two floors and a roof, which the spec does not give.
pub(crate) const SIZE: [i32; 3] = [47, 10, 47];

/// The last column on each axis, which is the outer wall (APPROX).
const LAST: i32 = 46;

/// The middle column on each axis, where the doors and windows sit (APPROX).
const MID: i32 = 23;

/// The columns of the partition walls along x and along z (APPROX).
const PARTITIONS: [i32; 2] = [15, 31];

/// The centres of the nine rooms on each axis (APPROX).
const CENTRES: [i32; 3] = [7, 23, 39];

/// The floor of the upper storey (APPROX).
const UPPER: i32 = 5;

/// The roof of the mansion (APPROX).
const ROOF: i32 = 9;

/// The highest layer of the ground storey's walls (APPROX).
const LOWER_TOP: i32 = 4;

/// The highest layer of the upper storey's walls (APPROX).
const UPPER_TOP: i32 = 8;

/// The layers of the first doorway, from the floor up (APPROX).
const DOOR_HIGH: i32 = 2;

/// The room that holds the spawner instead of a chest (APPROX).
const SPAWNER: (i32, i32) = (39, 39);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a Woodland Mansion (R358).
///
/// The plan has no random choice, so every seed gives the same mansion
/// (APPROX: the spec's templates are not built).
pub(crate) fn grid(_seed: u64) -> PlanGrid {
  let mut grid = PlanGrid::new(SIZE);
  air_and_floors(&mut grid);
  outer_walls(&mut grid);
  partitions(&mut grid);
  rooms(&mut grid);
  grid
}

/// Whether `y` is a layer inside either storey, which holds walls or air
/// rather than a floor (APPROX).
fn storey_layer(y: i32) -> bool {
  (1..=LOWER_TOP).contains(&y) || (UPPER + 1..=UPPER_TOP).contains(&y)
}

/// Paints the air of both storeys, the floors and the roof (APPROX).
fn air_and_floors(grid: &mut PlanGrid) {
  let planks = BlockKind::Planks(WoodType::DarkOak);
  for z in 0..=LAST {
    for x in 0..=LAST {
      grid.set(x, 0, z, PlannedCell::block(planks));
      grid.set(x, UPPER, z, PlannedCell::block(planks));
      grid.set(x, ROOF, z, PlannedCell::block(planks));
      for y in 1..ROOF {
        if !storey_layer(y) {
          continue;
        }
        grid.set(x, y, z, PlannedCell::block(BlockKind::Air));
      }
    }
  }
}

/// Paints the outer walls of cobblestone, with a glass window at the middle
/// of each side and a doorway in the south wall (Spec 3.17.1, APPROX).
fn outer_walls(grid: &mut PlanGrid) {
  let stone = BlockKind::Rock(RockKind::Cobblestone);
  let glass = BlockKind::Glass;
  for z in 0..=LAST {
    for x in 0..=LAST {
      let edge = x == 0 || x == LAST || z == 0 || z == LAST;
      if !edge {
        continue;
      }
      for y in 1..ROOF {
        if !storey_layer(y) {
          continue;
        }
        let window = (x == 0 || x == LAST || z == 0 || z == LAST)
          && (x == MID || z == MID)
          && (y == 2 || y == UPPER + 2);
        let kind = if window { glass } else { stone };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  for y in 1..=DOOR_HIGH {
    grid.set(MID, y, LAST, PlannedCell::block(BlockKind::Air));
  }
}

/// Paints the partition walls of both storeys, with a doorway in each
/// (APPROX). The walls split the mansion into a 3 by 3 grid of rooms.
fn partitions(grid: &mut PlanGrid) {
  let planks = BlockKind::Planks(WoodType::DarkOak);
  for part in PARTITIONS {
    for across in 1..LAST {
      for y in 1..ROOF {
        if !storey_layer(y) {
          continue;
        }
        grid.set(part, y, across, PlannedCell::block(planks));
        grid.set(across, y, part, PlannedCell::block(planks));
      }
      for y in [1, 2, UPPER + 1, UPPER + 2] {
        if across == MID {
          grid.set(part, y, MID, PlannedCell::block(BlockKind::Air));
          grid.set(MID, y, part, PlannedCell::block(BlockKind::Air));
        }
      }
    }
  }
}

/// Places the chests of the nine rooms, the upper storey's chests, and the
/// spawner (Spec 3.17.1, L1407).
///
/// Eight rooms of the ground storey hold a chest in the middle, the ninth
/// the spawner, and the upper storey holds two more chests (APPROX: the
/// spec gives 10 chest markers and no places).
fn rooms(grid: &mut PlanGrid) {
  let (sx, sz) = SPAWNER;
  for z in CENTRES {
    for x in CENTRES {
      if (x, z) == (sx, sz) {
        grid.set(x, 1, z, PlannedCell::block(BlockKind::Spawner));
        continue;
      }
      let chest = BlockKind::Chest;
      let cell = PlannedCell::container(chest, ChestLoot::WoodlandMansion);
      grid.set(x, 1, z, cell);
    }
  }
  for x in [CENTRES[0], sx] {
    let chest = BlockKind::Chest;
    let cell = PlannedCell::container(chest, ChestLoot::WoodlandMansion);
    grid.set(x, UPPER + 1, CENTRES[0], cell);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, SIZE};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::{BlockKind, RockKind, WoodType};
  use haiku_world::ChestLoot;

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
  fn r358_the_mansion_is_forty_seven_by_ten_by_forty_seven() {
    assert_eq!(SIZE, [47, 10, 47]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r358_the_mansion_holds_ten_chests_of_its_table() {
    let cells = filled(&grid(1));
    let chests: Vec<PlannedCell> = cells
      .iter()
      .filter(|c| c.kind == BlockKind::Chest)
      .copied()
      .collect();
    assert_eq!(chests.len(), 10, "the ten chest markers of L1407");
    for chest in chests {
      assert_eq!(chest.loot, Some(ChestLoot::WoodlandMansion));
    }
  }

  #[test]
  fn r358_the_mansion_has_one_spawner_and_its_own_blocks_only() {
    let cells = filled(&grid(1));
    let spawners = cells
      .iter()
      .filter(|c| c.kind == BlockKind::Spawner)
      .count();
    assert_eq!(spawners, 1, "one spider spawner (L1407)");
    for cell in cells {
      let ok = matches!(
        cell.kind,
        BlockKind::Air
          | BlockKind::Chest
          | BlockKind::Spawner
          | BlockKind::Glass
          | BlockKind::Rock(RockKind::Cobblestone)
          | BlockKind::Planks(WoodType::DarkOak)
      );
      assert!(ok, "the mansion holds {:?}", cell.kind);
    }
  }

  #[test]
  fn r358_the_same_seed_gives_the_same_mansion() {
    assert_eq!(grid(4), grid(4));
  }
}
