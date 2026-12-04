//! LayoutFill: one fill of a planned layout, either a block over an
//! inclusive box or a support column that runs down from a piece.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::planned_cell::PlannedCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One fill of a planned layout, applied in order by the chunk writer.
///
/// A block fill sets every cell of an inclusive layout-local box to one
/// cell. A support fill names a column at layout-local `(x, z)` whose
/// walk starts at layout-local height `top` (Nether Fortress spec 7.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayoutFill {
  /// Every cell of the inclusive box from `lo` to `hi` takes `cell`.
  Block {
    /// The low corner of the box, inclusive, layout-local.
    lo: [i32; 3],
    /// The high corner of the box, inclusive, layout-local.
    hi: [i32; 3],
    /// The cell that every position of the box takes.
    cell: PlannedCell,
  },
  /// A support column at layout-local `(x, z)`.
  Support {
    /// The layout-local x of the column.
    x: i32,
    /// The layout-local z of the column.
    z: i32,
    /// The layout-local height where the walk starts. It lies one cell
    /// under the lowest cell of the owning piece, so it is -1 or above.
    top: i32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
