//! PlanGrid: the cells of a planned footprint, built once from the plan
//! seed of a start (R355).
//!
//! A planned footprint is a box of cells whose blocks depend on the seed
//! of its start (Spec 3.1.4, L1048). The start stage builds the grid once
//! for each chunk that the start reaches, and writes the centre chunk's
//! columns from it, so every chunk derives the same cells.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::RangeInclusive;

use haiku_content::BlockKind;

use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells of a footprint of `size`, each filled or empty (R355).
///
/// Local x runs from the footprint's west edge, local y from its floor and
/// local z from its north edge, as for `CellRule` (structure_type.rs). An
/// empty cell leaves the terrain as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlanGrid {
  /// The width along x, the height and the depth along z, in blocks.
  size: [i32; 3],
  /// The cells, ordered by y, then z, then x.
  cells: Vec<Option<PlannedCell>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanGrid {
  /// An empty grid of `size`, where every cell keeps the terrain.
  ///
  /// # Panics
  ///
  /// When a side of `size` is not positive.
  pub(crate) fn new(size: [i32; 3]) -> PlanGrid {
    assert!(size.iter().all(|&s| s > 0), "a grid needs positive sides");
    let [w, h, d] = size;
    let count = usize::try_from(w * h * d).expect("a grid size fits usize");
    PlanGrid {
      size,
      cells: vec![None; count],
    }
  }

  /// The size of the grid, as width, height and depth in blocks.
  pub(crate) fn size(&self) -> [i32; 3] {
    self.size
  }

  /// The cell at local `x`, `y` and `z`, or `None` when it is empty or
  /// lies outside the grid.
  pub(crate) fn get(&self, x: i32, y: i32, z: i32) -> Option<PlannedCell> {
    if !self.inside(x, y, z) {
      return None;
    }
    self.cells[self.index(x, y, z)]
  }

  /// Fills the cell at local `x`, `y` and `z` with `cell`.
  ///
  /// # Panics
  ///
  /// When the cell lies outside the grid.
  pub(crate) fn set(&mut self, x: i32, y: i32, z: i32, cell: PlannedCell) {
    assert!(
      self.inside(x, y, z),
      "the cell ({x}, {y}, {z}) lies outside the grid"
    );
    let i = self.index(x, y, z);
    self.cells[i] = Some(cell);
  }

  /// Fills every cell of the box `xs` by `ys` by `zs` with the block
  /// `kind`, and no loot.
  ///
  /// # Panics
  ///
  /// When the box lies outside the grid.
  pub(crate) fn fill(
    &mut self,
    xs: RangeInclusive<i32>,
    ys: RangeInclusive<i32>,
    zs: RangeInclusive<i32>,
    kind: BlockKind,
  ) {
    for y in ys.clone() {
      for z in zs.clone() {
        for x in xs.clone() {
          self.set(x, y, z, PlannedCell::block(kind));
        }
      }
    }
  }

  /// Calls `f` on every filled cell, in grid order (R357).
  ///
  /// A village's abandoned form changes its cells this way, once the
  /// layout is painted.
  pub(crate) fn for_each_filled(
    &mut self,
    mut f: impl FnMut(&mut PlannedCell),
  ) {
    for cell in self.cells.iter_mut().flatten() {
      f(cell);
    }
  }

  /// Whether local `x`, `y` and `z` lie inside the grid.
  fn inside(&self, x: i32, y: i32, z: i32) -> bool {
    let [w, h, d] = self.size;
    (0..w).contains(&x) && (0..h).contains(&y) && (0..d).contains(&z)
  }

  /// The index of a cell that lies inside the grid.
  fn index(&self, x: i32, y: i32, z: i32) -> usize {
    let [w, _, d] = self.size;
    let i = y * w * d + z * w + x;
    usize::try_from(i).expect("an inside cell has a positive index")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::PlanGrid;
  use crate::planned_cell::PlannedCell;
  use haiku_content::BlockKind;
  use haiku_world::ChestLoot;

  #[test]
  fn r355_a_new_grid_keeps_the_terrain_everywhere() {
    let grid = PlanGrid::new([3, 2, 4]);
    assert_eq!(grid.size(), [3, 2, 4]);
    for y in 0..2 {
      for z in 0..4 {
        for x in 0..3 {
          assert_eq!(grid.get(x, y, z), None);
        }
      }
    }
  }

  #[test]
  fn r355_a_set_cell_reads_back_at_its_place_only() {
    let mut grid = PlanGrid::new([3, 2, 4]);
    grid.set(2, 1, 3, PlannedCell::block(BlockKind::Air));
    assert_eq!(grid.get(2, 1, 3), Some(PlannedCell::block(BlockKind::Air)));
    assert_eq!(grid.get(2, 0, 3), None, "the cell below is empty");
    assert_eq!(grid.get(1, 1, 3), None, "the cell beside is empty");
  }

  #[test]
  fn r355_a_chest_cell_keeps_its_loot() {
    let mut grid = PlanGrid::new([2, 2, 2]);
    grid.set(0, 1, 1, PlannedCell::chest(ChestLoot::Mineshaft));
    let cell = grid.get(0, 1, 1).expect("the chest was set");
    assert_eq!(cell.kind, BlockKind::Chest);
    assert_eq!(cell.loot, Some(ChestLoot::Mineshaft));
  }

  #[test]
  fn r355_a_cell_outside_the_grid_reads_as_empty() {
    let grid = PlanGrid::new([2, 2, 2]);
    assert_eq!(grid.get(2, 0, 0), None);
    assert_eq!(grid.get(0, -1, 0), None);
    assert_eq!(grid.get(0, 0, 5), None);
  }

  #[test]
  fn r355_fill_sets_every_cell_of_its_box() {
    let mut grid = PlanGrid::new([4, 3, 4]);
    grid.fill(1..=2, 0..=1, 1..=3, BlockKind::Air);
    for y in 0..3 {
      for z in 0..4 {
        for x in 0..4 {
          let inside = (1..=2).contains(&x)
            && (0..=1).contains(&y)
            && (1..=3).contains(&z);
          let want = inside.then_some(PlannedCell::block(BlockKind::Air));
          assert_eq!(grid.get(x, y, z), want, "cell ({x}, {y}, {z})");
        }
      }
    }
  }

  #[test]
  #[should_panic(expected = "lies outside the grid")]
  fn r355_a_cell_outside_the_grid_is_refused() {
    let mut grid = PlanGrid::new([2, 2, 2]);
    grid.set(2, 0, 0, PlannedCell::block(BlockKind::Air));
  }

  #[test]
  #[should_panic(expected = "needs positive sides")]
  fn r355_a_grid_without_sides_is_refused() {
    PlanGrid::new([3, 0, 3]);
  }
}
