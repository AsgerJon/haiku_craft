//! ShipChange: one cell that the awakening of the great End ship changes
//! (docs/end_ship_design.md, 7.3 and 12.5; R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ship_change_kind::ShipChangeKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One cell that differs between the ship asleep and awake.
///
/// `GreatShip::change_state` gives the block of either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShipChange {
  /// The cell of the plan.
  pub cell: [i32; 3],
  /// The tick of the awakening at which it changes, counted from the tick
  /// in which the loom takes the fruit.
  pub tick: u32,
  /// What happens to it.
  pub kind: ShipChangeKind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
