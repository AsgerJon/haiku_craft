//! BastionRemnant: a fortified piglin stronghold of blackstone, built as one
//! of four equally weighted layouts (Spec 3.10, L1326 to L1337; the start
//! at L1075) (R356).
//!
//! The spec builds the bastion from 167 templates joined by jigsaw
//! connectors (3.2 and 3.3, not built), and its start pool holds four
//! equally weighted layouts: housing units, a hoglin stable, a treasure room
//! and a bridge (L1328). The templates are not reproduced, so each layout is
//! painted here as one box of blackstone from the spec's description
//! (APPROX). The chests carry the four tables of L1333 to L1336.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The size of a bastion layout, as width, height and depth in blocks
/// (R356).
///
/// APPROX: the spec gives the templates but no size for a layout. A width of
/// 40 stays inside the origin band of the framework (`ORIGIN_SPAN`, R351).
pub(crate) const SIZE: [i32; 3] = [40, 14, 40];

/// The middle line of a layout along z (R356).
const MIDDLE: i32 = 20;

/// The number of layouts in the start pool, each equally weighted (L1328).
const LAYOUTS: u32 = 4;

/// The floor of the blackstone, polished (APPROX, the bastion of L1330).
const FLOOR: BlockKind = BlockKind::Rock(RockKind::PolishedBlackstone);

/// The walls of polished blackstone bricks (APPROX, the bastion of L1330).
const WALL: BlockKind = BlockKind::Rock(RockKind::PolishedBlackstoneBricks);

/// The posts of the stable, chiseled polished blackstone (APPROX, the stable
/// posts of L1330).
const POST: BlockKind =
  BlockKind::Rock(RockKind::ChiseledPolishedBlackstone);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a bastion from `seed`: one of the four layouts, each drawn
/// with equal weight (L1328, R356).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  match rng.below(LAYOUTS) {
    0 => housing(),
    1 => hoglin_stable(),
    2 => treasure_room(),
    3 => bridge(),
    _ => unreachable!("the layout index is below {LAYOUTS}"),
  }
}

/// The housing layout: a closed box cut into three rooms, with four chests
/// of the Other table (L1333, R356). APPROX: the spec's 29 chests are not
/// reproduced, only four.
fn housing() -> PlanGrid {
  let mut grid = PlanGrid::new(SIZE);
  shell(&mut grid);
  partition(&mut grid, 13);
  partition(&mut grid, 26);
  for (x, z) in [(6, 6), (6, 33), (20, 6), (33, 33)] {
    grid.set(x, 1, z, PlannedCell::chest(ChestLoot::BastionOther));
  }
  grid
}

/// The hoglin stable: a closed box with a row of posts, and two chests of
/// the Hoglin stable table at its ends (L1335, R356).
fn hoglin_stable() -> PlanGrid {
  let mut grid = PlanGrid::new(SIZE);
  shell(&mut grid);
  for x in [10, 20, 30] {
    for z in [10, 30] {
      grid.fill(x..=x, 1..=12, z..=z, POST);
    }
  }
  let chest = PlannedCell::chest(ChestLoot::BastionHoglinStable);
  grid.set(5, 1, MIDDLE, chest);
  grid.set(34, 1, MIDDLE, chest);
  grid
}

/// The treasure room: a closed box with a basin of lava in its floor, and
/// five chests of the Treasure table (L1336, R356). The basin is APPROX:
/// the spec names a lava basin (L1330) but not its size.
fn treasure_room() -> PlanGrid {
  let mut grid = PlanGrid::new(SIZE);
  shell(&mut grid);
  grid.fill(16..=23, 0..=0, 16..=23, BlockKind::Lava);
  for (x, z) in [(5, 5), (5, 34), (34, 5), (34, 34), (20, 32)] {
    grid.set(x, 1, z, PlannedCell::chest(ChestLoot::BastionTreasure));
  }
  grid
}

/// The bridge: a floor of polished blackstone 5 wide along x, with railings
/// along its sides and one chest of the Bridge table in its middle (L1334,
/// R356).
fn bridge() -> PlanGrid {
  let mut grid = PlanGrid::new(SIZE);
  let [w, _, _] = SIZE;
  grid.fill(0..=w - 1, 0..=0, MIDDLE - 2..=MIDDLE + 2, FLOOR);
  grid.fill(0..=w - 1, 1..=3, MIDDLE - 1..=MIDDLE + 1, BlockKind::Air);
  grid.fill(0..=w - 1, 1..=2, MIDDLE - 2..=MIDDLE - 2, WALL);
  grid.fill(0..=w - 1, 1..=2, MIDDLE + 2..=MIDDLE + 2, WALL);
  grid.set(MIDDLE, 1, MIDDLE, PlannedCell::chest(ChestLoot::BastionBridge));
  grid
}

/// Paints a closed box of `SIZE`: a floor, a roof, four walls with the
/// inside cleared to air, and a gate in the west wall (APPROX, R356).
fn shell(grid: &mut PlanGrid) {
  let [w, h, d] = SIZE;
  grid.fill(0..=w - 1, 1..=h - 2, 0..=d - 1, BlockKind::Air);
  grid.fill(0..=w - 1, 0..=0, 0..=d - 1, FLOOR);
  grid.fill(0..=w - 1, h - 1..=h - 1, 0..=d - 1, WALL);
  grid.fill(0..=0, 1..=h - 2, 0..=d - 1, WALL);
  grid.fill(w - 1..=w - 1, 1..=h - 2, 0..=d - 1, WALL);
  grid.fill(0..=w - 1, 1..=h - 2, 0..=0, WALL);
  grid.fill(0..=w - 1, 1..=h - 2, d - 1..=d - 1, WALL);
  grid.fill(0..=0, 1..=3, MIDDLE - 2..=MIDDLE + 2, BlockKind::Air);
}

/// A wall across the box at column `x`, with a doorway on the middle line
/// (R356).
fn partition(grid: &mut PlanGrid, x: i32) {
  let [_, h, d] = SIZE;
  grid.fill(x..=x, 1..=h - 2, 0..=d - 1, WALL);
  grid.fill(x..=x, 1..=3, MIDDLE - 1..=MIDDLE + 1, BlockKind::Air);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{bridge, grid, housing, hoglin_stable, treasure_room, SIZE};
  use haiku_content::BlockKind;
  use haiku_world::ChestLoot;

  use crate::plan_grid::PlanGrid;

  /// The loot of every chest of `grid`, in cell order (R356).
  fn chests(grid: &PlanGrid) -> Vec<ChestLoot> {
    let [w, h, d] = SIZE;
    let mut found = Vec::new();
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if let Some(cell) = grid.get(x, y, z) {
            if cell.kind == BlockKind::Chest {
              found.push(cell.loot.expect("a chest names its loot"));
            }
          }
        }
      }
    }
    found
  }

  #[test]
  fn r356_the_same_seed_gives_the_same_layout() {
    assert_eq!(grid(11), grid(11));
    assert_eq!(grid(902), grid(902));
  }

  #[test]
  fn r356_every_one_of_the_four_layouts_is_drawn() {
    let mut seen = [false; 4];
    for seed in 0..200_u64 {
      let loot = chests(&grid(seed));
      let first = loot.first().copied();
      let index = match first {
        Some(ChestLoot::BastionOther) => 0,
        Some(ChestLoot::BastionHoglinStable) => 1,
        Some(ChestLoot::BastionTreasure) => 2,
        Some(ChestLoot::BastionBridge) => 3,
        other => panic!("seed {seed} starts with {other:?}"),
      };
      seen[index] = true;
    }
    assert!(seen.iter().all(|&s| s), "a layout is never drawn: {seen:?}");
  }

  #[test]
  fn r356_the_housing_holds_four_other_chests() {
    let loot = chests(&housing());
    assert_eq!(loot, [ChestLoot::BastionOther; 4]);
  }

  #[test]
  fn r356_the_hoglin_stable_holds_two_hoglin_chests() {
    let loot = chests(&hoglin_stable());
    assert_eq!(loot, [ChestLoot::BastionHoglinStable; 2]);
  }

  #[test]
  fn r356_the_treasure_room_holds_five_treasure_chests_and_lava() {
    let grid = treasure_room();
    assert_eq!(chests(&grid), [ChestLoot::BastionTreasure; 5]);
    let lava = grid.get(20, 0, 20).map(|c| c.kind);
    assert_eq!(lava, Some(BlockKind::Lava), "the basin is in the floor");
  }

  #[test]
  fn r356_the_bridge_holds_one_bridge_chest() {
    assert_eq!(chests(&bridge()), [ChestLoot::BastionBridge]);
  }
}
