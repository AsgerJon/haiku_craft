//! NetherFossil: a fossil of bone blocks in Soul Sand Valley (Spec 3.18,
//! L1412 to L1415) (R356).
//!
//! The spec gives 14 templates of 1 to 7 blocks per side, and no contents.
//! The templates are not reproduced (the clean-room rule forbids them), so
//! the fourteen boxes below stand in for them: each is a solid box of bone
//! blocks, one to seven blocks per side (APPROX). The box sits at a seeded
//! place in a 7 cube.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::Rng;

use crate::plan_grid::PlanGrid;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The size of a fossil's cube, as width, height and depth (R356).
///
/// Spec 3.18 (L1414) gives a fossil of 1 to 7 blocks per side, so a 7 cube
/// holds every variant.
pub(crate) const SIZE: [i32; 3] = [7, 7, 7];

/// The fourteen boxes that stand in for the fourteen templates (R356).
///
/// APPROX: the sizes are ours. Each side is from 1 to 7 blocks (L1414).
const VARIANTS: [[i32; 3]; 14] = [
  [7, 4, 7],
  [6, 3, 5],
  [5, 5, 5],
  [4, 2, 6],
  [3, 3, 3],
  [7, 2, 4],
  [2, 2, 2],
  [6, 6, 2],
  [5, 3, 7],
  [4, 4, 4],
  [1, 5, 1],
  [7, 7, 1],
  [3, 6, 4],
  [2, 4, 6],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plan of a fossil from `seed`: one of the variant boxes, of bone
/// blocks, at a seeded place in the cube (R356).
///
/// # Panics
///
/// Never for the constants above, since every variant fits the cube.
pub(crate) fn grid(seed: u64) -> PlanGrid {
  let mut rng = Rng::new(seed);
  let index = usize::try_from(rng.below(14))
    .expect("a variant index below 14 fits usize");
  let [w, h, d] = VARIANTS[index];
  let [cw, ch, cd] = SIZE;
  let x0 = rng.range_i32(0, cw - w);
  let y0 = rng.range_i32(0, ch - h);
  let z0 = rng.range_i32(0, cd - d);
  let mut grid = PlanGrid::new(SIZE);
  grid.fill(
    x0..=x0 + w - 1,
    y0..=y0 + h - 1,
    z0..=z0 + d - 1,
    BlockKind::BoneBlock,
  );
  grid
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{grid, SIZE, VARIANTS};
  use haiku_content::BlockKind;

  /// The number of cells of `seed`'s fossil that hold bone blocks.
  fn bone_cells(seed: u64) -> usize {
    let g = grid(seed);
    let [w, h, d] = SIZE;
    let mut n = 0;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if g.get(x, y, z).map(|c| c.kind) == Some(BlockKind::BoneBlock) {
            n += 1;
          }
        }
      }
    }
    n
  }

  #[test]
  fn r356_there_are_fourteen_variants_of_one_to_seven_per_side() {
    assert_eq!(VARIANTS.len(), 14, "L1414 names 14 variants");
    for [w, h, d] in VARIANTS {
      for side in [w, h, d] {
        assert!((1..=7).contains(&side), "a side of {side}");
      }
    }
  }

  #[test]
  fn r356_a_fossil_holds_bone_blocks_and_nothing_else() {
    let g = grid(17);
    let [w, h, d] = SIZE;
    for y in 0..h {
      for z in 0..d {
        for x in 0..w {
          if let Some(cell) = g.get(x, y, z) {
            assert_eq!(cell.kind, BlockKind::BoneBlock);
            assert_eq!(cell.loot, None, "a fossil has no contents");
          }
        }
      }
    }
  }

  #[test]
  fn r356_a_fossil_fills_exactly_its_variant_box() {
    let seed = 23;
    let want: Vec<usize> = VARIANTS
      .iter()
      .map(|[w, h, d]| {
        usize::try_from(*w * *h * *d).expect("a volume is positive")
      })
      .collect();
    let got = bone_cells(seed);
    assert!(want.contains(&got), "{got} bone blocks is no variant");
  }

  #[test]
  fn r356_the_same_seed_gives_the_same_fossil() {
    assert_eq!(grid(99), grid(99));
    let first = grid(0);
    assert!(
      (1..16_u64).any(|seed| grid(seed) != first),
      "different seeds must not all give one fossil"
    );
  }
}
