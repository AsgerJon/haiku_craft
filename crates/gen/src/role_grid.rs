//! RoleGrid: the dense cell table behind a plan's `role_at` (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::cell_box::CellBox;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A role for every cell of one box, stored densely (R529).
///
/// The plan paints its ordered fills into this table once, so a query is
/// one index and not a scan of the fill list.
#[derive(Clone, Debug)]
pub(crate) struct RoleGrid {
  /// The cells the table holds.
  area: CellBox,
  /// The cells along x, y and z.
  size: [usize; 3],
  /// The roles, x fastest, then z, then y.
  cells: Vec<StrongholdRole>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RoleGrid {
  /// A table over `area` with every cell `role`.
  pub(crate) fn new(area: CellBox, role: StrongholdRole) -> RoleGrid {
    let size = area
      .size()
      .map(|s| usize::try_from(s).expect("a box side is positive"));
    RoleGrid {
      area,
      size,
      cells: vec![role; size[0] * size[1] * size[2]],
    }
  }

  /// The box the table covers.
  pub(crate) fn area(&self) -> CellBox {
    self.area
  }

  /// The index of `p`, which must lie in the table.
  fn index(&self, p: BlockPos) -> usize {
    let at = |c: i32, a: usize| {
      usize::try_from(c - self.area.lo[a]).expect("inside the table")
    };
    (at(p.y, 1) * self.size[2] + at(p.z, 2)) * self.size[0] + at(p.x, 0)
  }

  /// The role of `p`, or `None` when `p` lies outside the table.
  pub(crate) fn get(&self, p: BlockPos) -> Option<StrongholdRole> {
    self.area.contains(p).then(|| self.cells[self.index(p)])
  }

  /// Gives every cell of `b` that lies in the table the role `role`.
  pub(crate) fn paint(&mut self, b: &CellBox, role: StrongholdRole) {
    let Some(inside) = b.clip(&self.area) else {
      return;
    };
    for y in inside.lo[1]..=inside.hi[1] {
      for z in inside.lo[2]..=inside.hi[2] {
        let from = self.index(BlockPos::new(inside.lo[0], y, z));
        let to = self.index(BlockPos::new(inside.hi[0], y, z));
        self.cells[from..=to].fill(role);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::RoleGrid;
  use crate::cell_box::CellBox;
  use crate::stronghold_role::StrongholdRole;
  use haiku_core::BlockPos;

  #[test]
  fn r529_a_later_paint_wins_and_outside_is_none() {
    let mut g = RoleGrid::new(
      CellBox::new([0, 0, 0], [3, 3, 3]),
      StrongholdRole::Air,
    );
    g.paint(&CellBox::new([1, 1, 1], [5, 2, 2]), StrongholdRole::Fill);
    g.paint(&CellBox::new([2, 1, 1], [2, 1, 1]), StrongholdRole::Grate);
    assert_eq!(g.get(BlockPos::new(1, 1, 1)), Some(StrongholdRole::Fill));
    assert_eq!(g.get(BlockPos::new(2, 1, 1)), Some(StrongholdRole::Grate));
    assert_eq!(g.get(BlockPos::new(3, 2, 2)), Some(StrongholdRole::Fill));
    assert_eq!(g.get(BlockPos::new(0, 0, 0)), Some(StrongholdRole::Air));
    assert_eq!(g.get(BlockPos::new(4, 1, 1)), None);
  }
}
