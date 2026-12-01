//! The Abandoned Camp of Spec 3.6: a campsite with a campfire and one
//! container, beside a tent with a barrel, planned from the seed of its
//! start (R358).
//!
//! Eighteen structure types share this plan, one for each biome of Spec
//! 3.1.3 (`structure_types.rs`). The spec gives the camp's parts by name
//! (L1206 to L1209) and its three kinds of camp (L1207), but no places, so
//! the layout is procedural (APPROX): a campsite of 10 blocks square, with
//! a campfire, beside a tent of 8 blocks square with a bed and a barrel.
//! Gaps: the trees that the connectors place (L1208, connectors are not
//! built, Spec 3.2); the Cushion entities (L1209); the lit state of the
//! campfire (R253); the four biome-specific camps (L1207), whose content
//! the spec does not give, so they are not drawn; and the tent's height of
//! 8 to 13 blocks (L1206), which is 4 here (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, CopperStage, DyeColor, WoodType};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The footprint's size, as width, height and depth in blocks (R358).
///
/// The campsite is 10 by 10 and the tent 8 by 8, side by side with one
/// block between them (APPROX). The height is 6, for the tent's roof.
pub(crate) const SIZE: [i32; 3] = [19, 6, 10];

/// The side of the campsite, which is 10 blocks (L1207).
const CAMP_SIDE: i32 = 10;

/// The first column of the tent, one block past the campsite (APPROX).
const TENT_X: i32 = 11;

/// The side of the tent, which is 8 blocks (L1206).
const TENT_SIDE: i32 = 8;

/// The layer of the floors (APPROX).
const FLOOR_Y: i32 = 0;

/// The lowest air layer of the campsite and the tent (APPROX).
const AIR_LOW: i32 = 1;

/// The highest wall layer of the tent (APPROX).
const WALL_TOP: i32 = 3;

/// The layer of the tent's roof (APPROX).
const ROOF_Y: i32 = 4;

/// The column of the campfire, in the middle of the campsite (APPROX).
const FIRE: (i32, i32) = (4, 4);

/// The spot of the camp's container, in a corner of the campsite (APPROX).
const CONTAINER: (i32, i32) = (1, 1);

/// The spot of the tent's barrel, in a corner of the tent (APPROX).
const TENT_BARREL: (i32, i32) = (17, 6);

/// The spot of the tent's bed (APPROX).
const TENT_BED: (i32, i32) = (13, 2);

/// The number of camp containers the seed chooses from: chest, barrel and
/// the hidden copper chest of the special camps (L1207).
const CONTAINERS: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of an Abandoned Camp, grown from `seed` (R358).
///
/// The seed picks the camp's own container, one of the three kinds of
/// camp of L1207 in equal shares (APPROX: the four biome-specific camps are
/// not drawn). The tent always holds a barrel (L1206).
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let mut grid = PlanGrid::new(SIZE);
  campsite(&mut grid);
  let chest = BlockKind::Chest;
  let barrel = BlockKind::Barrel;
  let camp = match rng.below(CONTAINERS) {
    0 => PlannedCell::container(chest, ChestLoot::AbandonedCampChest),
    1 => PlannedCell::container(barrel, ChestLoot::AbandonedCampBarrel),
    _ => special_camp(&mut grid),
  };
  let (x, z) = CONTAINER;
  grid.set(x, AIR_LOW, z, camp);
  tent(&mut grid);
  grid
}

/// Paints the campsite: a floor of 10 by 10 with a campfire in the middle
/// (L1207).
fn campsite(grid: &mut PlanGrid) {
  let floor = BlockKind::Planks(WoodType::Oak);
  for z in 0..CAMP_SIDE {
    for x in 0..CAMP_SIDE {
      grid.set(x, FLOOR_Y, z, PlannedCell::block(floor));
    }
  }
  let (x, z) = FIRE;
  grid.set(x, AIR_LOW, z, PlannedCell::block(BlockKind::Campfire));
}

/// The container of a special camp: a hidden oxidized copper chest, with an
/// oxidized copper lantern above it (L1207). Returns the chest's cell, and
/// sets the lantern in `grid` (APPROX: the spec gives no place for it).
fn special_camp(grid: &mut PlanGrid) -> PlannedCell {
  let (x, z) = CONTAINER;
  let lantern = BlockKind::CopperLantern(CopperStage::Oxidized);
  grid.set(x, AIR_LOW + 1, z, PlannedCell::block(lantern));
  PlannedCell::container(
    BlockKind::CopperChest(CopperStage::Oxidized),
    ChestLoot::AbandonedCampSecret,
  )
}

/// Paints the tent beside the campsite: a floor, walls of wool stairs, a
/// roof of wool, a doorway, a bed and a barrel (L1206).
fn tent(grid: &mut PlanGrid) {
  let colour = DyeColor::Brown;
  let floor = BlockKind::Planks(WoodType::Oak);
  let far = TENT_X + TENT_SIDE - 1;
  for z in 0..TENT_SIDE {
    for x in TENT_X..=far {
      grid.set(x, FLOOR_Y, z, PlannedCell::block(floor));
      grid.set(x, ROOF_Y, z, PlannedCell::block(BlockKind::Wool(colour)));
      let wall = x == TENT_X || x == far || z == 0 || z == TENT_SIDE - 1;
      for y in AIR_LOW..=WALL_TOP {
        let kind = if wall {
          BlockKind::WoolStairs(colour)
        } else {
          BlockKind::Air
        };
        grid.set(x, y, z, PlannedCell::block(kind));
      }
    }
  }
  for z in 3..=4 {
    for y in AIR_LOW..=2 {
      grid.set(TENT_X, y, z, PlannedCell::block(BlockKind::Air));
    }
  }
  let (bx, bz) = TENT_BED;
  let bed = BlockKind::Bed(DyeColor::Red);
  grid.set(bx, AIR_LOW, bz, PlannedCell::block(bed));
  let (rx, rz) = TENT_BARREL;
  let barrel = PlannedCell::container(
    BlockKind::Barrel,
    ChestLoot::AbandonedCampBarrel,
  );
  grid.set(rx, AIR_LOW, rz, barrel);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, SIZE};
  use crate::plan_grid::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::BlockKind;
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
  fn r358_the_camp_is_nineteen_by_six_by_ten() {
    assert_eq!(SIZE, [19, 6, 10]);
    assert_eq!(grid(1).size(), SIZE);
  }

  #[test]
  fn r358_a_camp_holds_its_own_container_and_a_tent_barrel() {
    for seed in 0..32 {
      let containers: Vec<PlannedCell> = filled(&grid(seed))
        .into_iter()
        .filter(|c| c.loot.is_some())
        .collect();
      assert_eq!(containers.len(), 2, "seed {seed}");
      let tent = containers
        .iter()
        .filter(|c| c.loot == Some(ChestLoot::AbandonedCampBarrel))
        .count();
      assert!(tent >= 1, "seed {seed} has no tent barrel");
    }
  }

  #[test]
  fn r358_the_camp_container_is_a_chest_a_barrel_or_a_copper_chest() {
    let mut seen = [false; 3];
    for seed in 0..64 {
      let loots: Vec<ChestLoot> =
        filled(&grid(seed)).iter().filter_map(|c| c.loot).collect();
      assert_eq!(loots.len(), 2, "seed {seed}");
      let barrels = loots
        .iter()
        .filter(|l| **l == ChestLoot::AbandonedCampBarrel)
        .count();
      let camp = if barrels == 2 {
        ChestLoot::AbandonedCampBarrel
      } else {
        *loots
          .iter()
          .find(|l| **l != ChestLoot::AbandonedCampBarrel)
          .expect("the camp holds a container")
      };
      match camp {
        ChestLoot::AbandonedCampChest => seen[0] = true,
        ChestLoot::AbandonedCampBarrel => seen[1] = true,
        ChestLoot::AbandonedCampSecret => seen[2] = true,
        other => panic!("seed {seed} names {other:?}"),
      }
    }
    assert_eq!(seen, [true; 3], "every kind of camp is drawn");
  }

  #[test]
  fn r358_the_same_seed_gives_the_same_camp() {
    assert_eq!(grid(5), grid(5));
  }

  #[test]
  fn r358_the_campfire_stands_in_the_campsite() {
    let cells = filled(&grid(2));
    let fires = cells
      .iter()
      .filter(|c| c.kind == BlockKind::Campfire)
      .count();
    assert_eq!(fires, 1);
  }
}
