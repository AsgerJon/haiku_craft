//! The ritual figure: thirteen pedestals in a 5 by 5 square (design 6.2,
//! T1; R533). Pure geometry over a lookup of cells, as the End portal's
//! ring check is.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::{FigureFault, PedestalKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The twelve edge cells of the square as `(dx, dz)` from the keystone:
/// three on each side, the four corners left out (design 6.2).
pub const FIGURE_OFFSETS: [(i32, i32); 12] = [
  (-1, -2),
  (0, -2),
  (1, -2),
  (-1, 2),
  (0, 2),
  (1, 2),
  (-2, -1),
  (-2, 0),
  (-2, 1),
  (2, -1),
  (2, 0),
  (2, 1),
];

/// The half width of the square: 2 cells from the middle (design 6.2).
const HALF: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell `(dx, dy, dz)` away from `p`.
fn at(p: BlockPos, dx: i32, dy: i32, dz: i32) -> BlockPos {
  BlockPos::new(p.x + dx, p.y + dy, p.z + dz)
}

/// The twelve cells of the edge for a keystone at `keystone`, on its
/// level.
pub fn figure_cells(keystone: BlockPos) -> [BlockPos; 12] {
  FIGURE_OFFSETS.map(|(dx, dz)| at(keystone, dx, 0, dz))
}

/// The cells where a keystone would stand if a pedestal stands at `p` on
/// the edge of its figure: twelve, one per edge cell `p` may be.
pub fn keystone_candidates(p: BlockPos) -> [BlockPos; 12] {
  FIGURE_OFFSETS.map(|(dx, dz)| at(p, -dx, 0, -dz))
}

/// Checks the figure around the keystone at `keystone`, and gives its
/// twelve edge cells when it is valid (design 6.2, T1).
///
/// `kind_at` reads the pedestal kind of a cell, `None` for a cell with no
/// pedestal. The figure is valid when the twelve edge cells all hold an
/// ordinary pedestal on the keystone's level, and the four corners and
/// the eight inner cells hold none. APPROX: only the keystone's level is
/// read; a pedestal on another level inside the square is not a fault,
/// since the design speaks of pedestals on level ground.
///
/// # Errors
///
/// The first `FigureFault`: a `Missing` edge pedestal (also one a cell
/// higher), a `WrongKind` edge pedestal, or a `Stray` one.
pub fn check_figure(
  keystone: BlockPos,
  kind_at: &dyn Fn(BlockPos) -> Option<PedestalKind>,
) -> Result<[BlockPos; 12], FigureFault> {
  let ring = figure_cells(keystone);
  for cell in ring {
    match kind_at(cell) {
      None => return Err(FigureFault::Missing(cell)),
      Some(PedestalKind::Keystone) => {
        return Err(FigureFault::WrongKind(cell))
      }
      Some(PedestalKind::Ordinary) => {}
    }
  }
  for dz in -HALF..=HALF {
    for dx in -HALF..=HALF {
      if (dx, dz) == (0, 0) || FIGURE_OFFSETS.contains(&(dx, dz)) {
        continue;
      }
      let cell = at(keystone, dx, 0, dz);
      if kind_at(cell).is_some() {
        return Err(FigureFault::Stray(cell));
      }
    }
  }
  Ok(ring)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashMap;

  const KEY: BlockPos = BlockPos::new(10, 64, 10);

  /// A valid figure around `KEY`.
  fn figure() -> HashMap<BlockPos, PedestalKind> {
    let mut m = HashMap::new();
    m.insert(KEY, PedestalKind::Keystone);
    for cell in figure_cells(KEY) {
      m.insert(cell, PedestalKind::Ordinary);
    }
    m
  }

  fn check(
    m: &HashMap<BlockPos, PedestalKind>,
  ) -> Result<[BlockPos; 12], FigureFault> {
    check_figure(KEY, &|p| m.get(&p).copied())
  }

  #[test]
  fn r533_the_ring_is_twelve_distinct_edge_cells_without_corners() {
    let cells = figure_cells(KEY);
    let mut seen = std::collections::HashSet::new();
    for c in cells {
      assert!(seen.insert(c), "{c:?} repeats");
      let (dx, dz) = (c.x - KEY.x, c.z - KEY.z);
      assert_eq!(dx.abs().max(dz.abs()), 2, "{c:?} is on the edge");
      assert!(dx.abs() < 2 || dz.abs() < 2, "{c:?} is a corner");
      assert_eq!(c.y, KEY.y);
    }
  }

  #[test]
  fn r533_a_valid_figure_passes() {
    assert_eq!(check(&figure()), Ok(figure_cells(KEY)));
  }

  #[test]
  fn r533_a_missing_edge_pedestal_is_refused() {
    let mut m = figure();
    let gone = figure_cells(KEY)[4];
    m.remove(&gone);
    assert_eq!(check(&m), Err(FigureFault::Missing(gone)));
  }

  #[test]
  fn r533_a_pedestal_in_a_corner_is_refused() {
    let mut m = figure();
    let corner = at(KEY, 2, 0, 2);
    m.insert(corner, PedestalKind::Ordinary);
    assert_eq!(check(&m), Err(FigureFault::Stray(corner)));
  }

  #[test]
  fn r533_one_pedestal_a_cell_higher_is_refused() {
    let mut m = figure();
    let low = figure_cells(KEY)[7];
    m.remove(&low);
    m.insert(at(low, 0, 1, 0), PedestalKind::Ordinary);
    assert_eq!(check(&m), Err(FigureFault::Missing(low)));
  }

  #[test]
  fn r533_a_pedestal_on_an_inner_cell_is_refused() {
    let mut m = figure();
    for inner in [(1, 1), (-1, 0), (0, 1), (-1, -1)] {
      let cell = at(KEY, inner.0, 0, inner.1);
      m.insert(cell, PedestalKind::Ordinary);
      assert_eq!(check(&m), Err(FigureFault::Stray(cell)));
      m.remove(&cell);
    }
  }

  #[test]
  fn r533_a_keystone_pedestal_on_the_edge_is_refused() {
    let mut m = figure();
    let cell = figure_cells(KEY)[0];
    m.insert(cell, PedestalKind::Keystone);
    assert_eq!(check(&m), Err(FigureFault::WrongKind(cell)));
  }

  #[test]
  fn r533_every_edge_cell_has_its_keystone_among_the_candidates() {
    for cell in figure_cells(KEY) {
      assert!(keystone_candidates(cell).contains(&KEY), "{cell:?}");
    }
  }
}
