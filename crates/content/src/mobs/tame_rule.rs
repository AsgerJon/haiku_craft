//! TameRule: the items that tame a mob, and the chance of each use
//! (Spec 8.5.2; R433).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How items tame a mob (Spec 8.5.2; R433). A mob with no rule is not
/// tamed by items (horses are tamed by riding, which is a separate rule).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TameRule {
  /// The items that tame the mob. Each use uses one, whether or not the
  /// roll succeeds.
  pub foods: &'static [ItemKind],
  /// Each use succeeds with chance 1 in `one_in`. 1 is every use.
  pub one_in: u32,
  /// The maximum health once tamed, in points (Spec 8.3.1).
  pub tamed_health: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
