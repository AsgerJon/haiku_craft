//! Approach: the way in to a pass of the dragon (docs/dragon_design.md,
//! 6.3; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::flight_leg::FlightLeg;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The way to where the line of a pass begins, as `Chase` has laid it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Approach {
  /// The way there.
  pub(crate) leg: FlightLeg,
  /// The angle of the line that begins there (`ways::heading`), which is the
  /// side that she has chosen.
  pub(crate) side: f64,
  /// The ticks that the line will have if he goes on as he does.
  pub(crate) line: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
