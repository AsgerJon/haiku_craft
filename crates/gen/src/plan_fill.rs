//! PlanFill: one box fill of the ordered fill list of a plan (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::cell_box::CellBox;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A box of cells that takes one role. A plan is an ordered list of
/// these, and a later fill wins over an earlier one (R529).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanFill {
  /// The cells, in world coordinates.
  pub area: CellBox,
  /// The role every cell of the box takes.
  pub role: StrongholdRole,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
