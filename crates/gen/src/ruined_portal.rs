//! RuinedPortal: broken Nether portal frames with a loot chest (Spec 3.16,
//! L1388 to L1403) (R356).
//!
//! The seven variants share one plan shape, built from the variant's pad
//! material, its mossiness, whether an air pocket is cut around it, and
//! whether the opening holds Nether Portal blocks. The frame is a ring of
//! Obsidian with a 2 by 3 opening, on a pad of stone, with one chest beside
//! it (L1402). The spec names the frame's material and the chest, but not
//! the frame's size, so the size is ours (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, MineralKind, RockKind};
use haiku_core::Rng;
use haiku_world::ChestLoot;

use crate::plan_grid::PlanGrid;
use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The size of a ruined portal, as width, height and depth in blocks (R356).
///
/// APPROX: the spec names the frame, its pad and the chest, but no size.
pub(crate) const SIZE: [i32; 3] = [6, 7, 3];

/// The chance that a gold block of the pad is replaced by air (R356).
///
/// Spec 3.16 (L1402): "Gold Blocks are replaced by air with probability
/// 0.3", the weathering the program applies after the frame is built.
const GOLD_LOSS: f64 = 0.3;

/// The stone of the standard pad, and its mossy form (R356).
///
/// APPROX: the spec gives the mossiness of each variant (L1392) but not the
/// stone, so the stone bricks are ours.
const STONE: BlockKind = BlockKind::Rock(RockKind::StoneBricks);

/// The mossy form of the stone pad (R356).
const MOSSY: BlockKind = BlockKind::Rock(RockKind::MossyStoneBricks);

/// The desert pad (R356). APPROX: sandstone, for the desert's sand.
const SANDSTONE: BlockKind = BlockKind::Rock(RockKind::Sandstone);

/// The Nether pad, where the stone is replaced by Blackstone (L1400).
const BLACKSTONE: BlockKind = BlockKind::Rock(RockKind::Blackstone);

/// The chance of an air pocket around the portal on the coin of the
/// standard and mountain variants (R356).
///
/// APPROX: the spec gives the air pocket as "1.0 or 0.0" (L1392), so an
/// even coin chooses between the two.
const POCKET_COIN: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The standard variant (L1392): stone pad, mossiness 0.2, and the air
/// pocket coin.
pub(crate) fn standard_grid(seed: u64) -> PlanGrid {
  build(seed, STONE, MOSSY, 0.2, true, false)
}

/// The desert variant (L1392): a sandstone pad, mossiness 0 and no air
/// pocket. It is partly buried by its vertical rule.
pub(crate) fn desert_grid(seed: u64) -> PlanGrid {
  build(seed, SANDSTONE, SANDSTONE, 0.0, false, false)
}

/// The jungle variant (L1392): stone pad, mossiness 0.8, no air pocket.
pub(crate) fn jungle_grid(seed: u64) -> PlanGrid {
  build(seed, STONE, MOSSY, 0.8, false, false)
}

/// The swamp variant (L1392): stone pad, mossiness 0.5, no air pocket.
pub(crate) fn swamp_grid(seed: u64) -> PlanGrid {
  build(seed, STONE, MOSSY, 0.5, false, false)
}

/// The mountain variant (L1392): stone pad, mossiness 0.2 and the air
/// pocket coin, as the standard variant.
pub(crate) fn mountain_grid(seed: u64) -> PlanGrid {
  build(seed, STONE, MOSSY, 0.2, true, false)
}

/// The ocean variant (L1392): stone pad, mossiness 0.8, no air pocket.
pub(crate) fn ocean_grid(seed: u64) -> PlanGrid {
  build(seed, STONE, MOSSY, 0.8, false, false)
}

/// The Nether variant (L1392, L1400): Blackstone pad, no mossiness, no air
/// pocket, and Nether Portal blocks in the opening (R249, R356).
pub(crate) fn nether_grid(seed: u64) -> PlanGrid {
  build(seed, BLACKSTONE, BLACKSTONE, 0.0, false, true)
}

/// Builds one ruined portal of `SIZE` from `seed`.
///
/// `pocket` is whether the variant has the air pocket coin, and `lit`
/// whether the opening holds Nether Portal blocks instead of air. Each pad
/// stone is mossy with the chance `mossiness`. Every draw comes from `seed`,
/// so one seed gives one portal.
fn build(
  seed: u64,
  pad: BlockKind,
  moss: BlockKind,
  mossiness: f64,
  pocket: bool,
  lit: bool,
) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let mut grid = PlanGrid::new(SIZE);
  let air_pocket = pocket && rng.chance(POCKET_COIN);
  if air_pocket {
    grid.fill(0..=5, 1..=6, 0..=2, BlockKind::Air);
  }
  for z in 0..=2 {
    for x in 0..=5 {
      let kind = if rng.chance(mossiness) { moss } else { pad };
      grid.set(x, 0, z, PlannedCell::block(kind));
    }
  }
  frame(&mut grid);
  let opening = if lit { BlockKind::NetherPortal } else { BlockKind::Air };
  grid.fill(2..=3, 2..=4, 1..=1, opening);
  grid.set(0, 1, 1, PlannedCell::chest(ChestLoot::RuinedPortal));
  for (x, z) in [(0, 0), (5, 2)] {
    let kind = if rng.chance(GOLD_LOSS) {
      BlockKind::Air
    } else {
      BlockKind::MineralBlock(MineralKind::Gold)
    };
    grid.set(x, 1, z, PlannedCell::block(kind));
  }
  grid
}

/// Lays the Obsidian ring of the frame in the middle plane (R356).
///
/// The ring is 4 wide and 5 tall: a bottom and a top row, and two sides
/// between them, which is 14 blocks.
fn frame(grid: &mut PlanGrid) {
  for x in 1..=4 {
    grid.set(x, 1, 1, PlannedCell::block(BlockKind::Obsidian));
    grid.set(x, 5, 1, PlannedCell::block(BlockKind::Obsidian));
  }
  for y in 2..=4 {
    grid.set(1, y, 1, PlannedCell::block(BlockKind::Obsidian));
    grid.set(4, y, 1, PlannedCell::block(BlockKind::Obsidian));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    desert_grid, jungle_grid, nether_grid, ocean_grid, standard_grid,
    swamp_grid, SIZE,
  };
  use haiku_content::{BlockKind, MineralKind, RockKind};
  use haiku_world::ChestLoot;

  use crate::plan_grid::PlanGrid;

  /// The block kind of the cell at local `x`, `y` and `z`, if it has one.
  fn kind_at(grid: &PlanGrid, x: i32, y: i32, z: i32) -> Option<BlockKind> {
    grid.get(x, y, z).map(|c| c.kind)
  }

  /// How many cells of `grid` hold `kind`.
  fn count(grid: &PlanGrid, kind: BlockKind) -> usize {
    let [w, h, d] = SIZE;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if kind_at(grid, x, y, z) == Some(kind) {
            n += 1;
          }
        }
      }
    }
    n
  }

  #[test]
  fn r356_the_frame_is_obsidian_and_holds_a_chest() {
    let grid = standard_grid(3);
    assert_eq!(count(&grid, BlockKind::Obsidian), 14, "a 4 by 5 ring");
    assert_eq!(kind_at(&grid, 1, 5, 1), Some(BlockKind::Obsidian));
    let chest = grid.get(0, 1, 1).expect("the chest cell");
    assert_eq!(chest.kind, BlockKind::Chest);
    assert_eq!(chest.loot, Some(ChestLoot::RuinedPortal));
  }

  #[test]
  fn r356_the_nether_variant_lights_its_opening_and_the_others_do_not() {
    let lit = nether_grid(3);
    assert_eq!(kind_at(&lit, 2, 2, 1), Some(BlockKind::NetherPortal));
    assert_eq!(count(&lit, BlockKind::NetherPortal), 6, "a 2 by 3 hole");
    let dark = standard_grid(3);
    assert_eq!(count(&dark, BlockKind::NetherPortal), 0);
    assert_eq!(kind_at(&dark, 2, 2, 1), Some(BlockKind::Air));
  }

  #[test]
  fn r356_the_nether_pad_is_blackstone() {
    let grid = nether_grid(8);
    let blackstone = BlockKind::Rock(RockKind::Blackstone);
    for x in 0..=5 {
      assert_eq!(kind_at(&grid, x, 0, 1), Some(blackstone), "x {x}");
    }
  }

  #[test]
  fn r356_the_same_seed_gives_the_same_portal() {
    assert_eq!(standard_grid(41), standard_grid(41));
    assert_eq!(nether_grid(41), nether_grid(41));
    assert_eq!(swamp_grid(41), swamp_grid(41));
  }

  #[test]
  fn r356_a_jungle_pad_is_mossier_than_a_standard_pad() {
    let mossy = BlockKind::Rock(RockKind::MossyStoneBricks);
    let mut jungle = 0;
    let mut standard = 0;
    for seed in 0..60_u64 {
      jungle += count(&jungle_grid(seed), mossy);
      standard += count(&standard_grid(seed), mossy);
    }
    assert!(jungle > standard, "jungle {jungle}, standard {standard}");
  }

  #[test]
  fn r356_the_desert_pad_is_sandstone_and_never_mossy() {
    let sand = BlockKind::Rock(RockKind::Sandstone);
    let mossy = BlockKind::Rock(RockKind::MossyStoneBricks);
    let grid = desert_grid(12);
    assert_eq!(count(&grid, sand), 18, "the 6 by 3 pad");
    assert_eq!(count(&grid, mossy), 0);
  }

  #[test]
  fn r356_the_ocean_variant_holds_the_gold_or_air_of_the_weathering() {
    let gold = BlockKind::MineralBlock(MineralKind::Gold);
    for seed in 0..30_u64 {
      let grid = ocean_grid(seed);
      let placed = count(&grid, gold);
      assert!(placed <= 2, "seed {seed} has {placed} gold blocks");
    }
  }
}
