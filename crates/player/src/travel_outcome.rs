//! TravelOutcome: what one move of a body reports to its owner.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockStateId;
use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one `Body::travel` reports. The owner applies any landing
/// damage (Spec 9.5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TravelOutcome {
  /// The fall of a landing that can hurt, in blocks, before the safe
  /// distance is taken off (Spec 9.5). `None` when nothing landed, the
  /// fall was empty, or the fall was cancelled by water, a climbable
  /// block, a cobweb, or a sweet berry bush (Spec 5.3.1).
  pub landed: Option<f64>,
  /// The state touched down on this tick, `None` when there was no
  /// touchdown. Its fall damage factor is the owner's to read.
  pub landed_on: Option<BlockStateId>,
  /// The displacement made, after collisions and any step up.
  pub moved: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn outcome_is_copied_by_value() {
    let a = TravelOutcome {
      landed: Some(4.0),
      landed_on: Some(BlockStateId::AIR),
      moved: Vec3::ZERO,
    };
    let b = a;
    assert_eq!(a, b);
  }

  #[test]
  fn an_idle_outcome_reports_nothing() {
    let idle = TravelOutcome {
      landed: None,
      landed_on: None,
      moved: Vec3::ZERO,
    };
    assert!(idle.landed.is_none());
    assert!(idle.landed_on.is_none());
  }
}
