//! Departure: a trip that is asked for and has not begun (R720).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::DimensionId;

use crate::arrival::Arrival;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A trip through a portal that waits until nothing holds it up any more: a
/// save that is under way, light that is still to spread, plans that are not
/// drawn (`Session::may_leave_for`).
///
/// He is held in the portal until then, and the picture goes on. No
/// `Arrival` waits yet, so the world can be saved and left as at any other
/// time, and a world that opens again has him in the portal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Departure {
  /// The dimension that he goes to. It is the one that he is in for a gate
  /// that leads to another place of the End (R640).
  pub(crate) to: DimensionId,
  /// Where the trip ends.
  pub(crate) arrival: Arrival,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
