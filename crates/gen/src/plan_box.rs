//! PlanBox: one named box of a plan with its level and floor (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::cell_box::CellBox;
use crate::plan_part::PlanPart;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A named box of a plan: a room's inside, a door, a window, a gate.
///
/// For a room, `area` is its inside, `feet` the level of the feet on its
/// main floor (the figure of table 8.2) and `clear` the number of free
/// cells above any floor cell of the room. A room with a stepped floor
/// (a corner stair room, a reward room) has floor cells below `feet`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlanBox {
  /// What the box is.
  pub part: PlanPart,
  /// The level number, 1 to 5, or 0 for a box of no level.
  pub level: u8,
  /// A number that tells boxes of one part and level apart.
  pub slot: u8,
  /// The cells of the box, in world coordinates.
  pub area: CellBox,
  /// The level of the feet on the main floor, or 0 when not a room.
  pub feet: i32,
  /// The free height above each floor cell, or 0 when not a room.
  pub clear: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
