//! The Pillager Outpost of Spec 3.5: a watchtower on a base plate, with
//! two chests, planned from the seed of its start (R358).
//!
//! The spec names the outpost's pieces (a base plate, a tower pool and a
//! feature-plate pool, L1196) and its contents by name (L1198), but no
//! places or sizes. The layout here is procedural (APPROX): a plate of 9
//! blocks square, and one tower of 5 blocks square on it, with walls of
//! cobblestone, a dark oak floor and roof, and a doorway on one of its four
//! sides, chosen by the seed. Gaps: the banner, since no banner block
//! exists; the Iron Golem, the Allays in their cages and the Pillagers,
//! since mobs are absent; the feature plates (cages, logs, tent, targets),
//! since the template pools are not built (Spec 3.2, R351); the overgrown
//! overlay and every processor (Spec 3.3, R351); and the loot the game
//! lacks (see `structure_types.rs` and `loot_tables.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind, WoodType};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R358).
///
/// APPROX: the plate is 9 by 9 and the tower rises 9 blocks above it, which
/// the spec does not give. The footprint is 10 high for the roof.
pub(crate) const SIZE: [i32; 3] = [9, 10, 9];

/// The lowest column of the tower on each axis (APPROX).
const LOW: i32 = 2;

/// The highest column of the tower on each axis (APPROX).
const HIGH: i32 = 6;

/// The height of the tower's floor, which splits it into two rooms (APPROX).
const FLOOR_Y: i32 = 4;

/// The highest wall layer of the tower (APPROX).
const WALL_TOP: i32 = 8;

/// The layer of the roof (APPROX).
const ROOF_Y: i32 = 9;

/// The middle column of the tower, where each doorway sits (APPROX).
const MIDDLE: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a Pillager Outpost, grown from `seed` (R358).
///
/// The seed picks the side of the tower that holds the doorway. The lower
/// chest stands in one corner of the lower room and the upper chest in the
/// far corner of the upper room (APPROX: the spec gives no places).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let side = rng.below(4);
  let mut grid = PlanGrid::new(SIZE);
  for z in 0..SIZE[2] {
    for x in 0..SIZE[0] {
      grid.set(
        x,
        0,
        z,
        PlannedCell::block(BlockKind::Rock(RockKind::Cobblestone)),
      );
    }
  }
  for y in 1..=WALL_TOP {
    for z in LOW..=HIGH {
      for x in LOW..=HIGH {
        let ring = x == LOW || x == HIGH || z == LOW || z == HIGH;
        let kind = if ring {
          BlockKind::Rock(RockKind::Cobblestone)
        } else if y == FLOOR_Y {
          BlockKind::Planks(WoodType::DarkOak)
        } else {
          BlockKind::Air
        };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  for z in LOW..=HIGH {
    for x in LOW..=HIGH {
      let roof = BlockKind::Planks(WoodType::DarkOak);
      grid.set(x, ROOF_Y, z, PlannedCell::block(roof));
    }
  }
  for y in 1..=2 {
    let (x, z) = doorway(side);
    grid.set(x, y, z, PlannedCell::block(BlockKind::Air));
  }
  grid.set(
    LOW + 1,
    1,
    LOW + 1,
    PlannedCell::container(BlockKind::Chest, ChestLoot::PillagerOutpost),
  );
  grid.set(
    HIGH - 1,
    FLOOR_Y + 1,
    HIGH - 1,
    PlannedCell::container(BlockKind::Chest, ChestLoot::PillagerOutpost),
  );
  grid
}

/// The wall column of the doorway on `side`, which is 0 to 3 (APPROX).
///
/// Sides 0 and 1 lie on the north and south walls, sides 2 and 3 on the
/// west and east walls, each at the tower's middle column.
fn doorway(side: u32) -> (i32, i32) {
  match side {
    0 => (MIDDLE, LOW),
    1 => (MIDDLE, HIGH),
    2 => (LOW, MIDDLE),
    _ => (HIGH, MIDDLE),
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
  fn r358_the_outpost_is_nine_by_ten_by_nine() {
    assert_eq!(SIZE, [9, 10, 9]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r358_the_outpost_holds_two_chests_with_its_table() {
    for seed in 0..32 {
      let chests: Vec<PlannedCell> = filled(&grid(seed))
        .into_iter()
        .filter(|c| c.kind == BlockKind::Chest)
        .collect();
      assert_eq!(chests.len(), 2, "seed {seed}");
      for chest in chests {
        assert_eq!(chest.loot, Some(ChestLoot::PillagerOutpost));
      }
    }
  }

  #[test]
  fn r358_the_outpost_is_made_of_its_own_blocks_only() {
    for seed in 0..32 {
      for cell in filled(&grid(seed)) {
        let ok = matches!(
          cell.kind,
          BlockKind::Air
            | BlockKind::Rock(RockKind::Cobblestone)
            | BlockKind::Chest
            | BlockKind::Planks(WoodType::DarkOak)
        );
        assert!(ok, "seed {seed} holds {:?}", cell.kind);
      }
    }
  }

  #[test]
  fn r358_the_same_seed_gives_the_same_outpost() {
    assert_eq!(grid(7), grid(7));
  }

  #[test]
  fn r358_the_doorway_side_depends_on_the_seed() {
    let first = grid(0);
    assert!((1..16).any(|seed| grid(seed) != first));
  }
}
