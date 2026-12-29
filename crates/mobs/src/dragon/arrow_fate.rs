//! ArrowFate: what becomes of an arrow that meets the dragon
//! (docs/dragon_design.md, 6.4, 6.5 and 14.4; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What becomes of an arrow that has met her. One that has met nothing has
/// none and flies on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArrowFate {
  /// It rings on her, does no harm and falls down, to be picked up.
  Rings {
    /// Where it met her.
    at: Vec3,
    /// Its speed from then on, in blocks a tick.
    velocity: Vec3,
  },
  /// It has struck her heart and is used up.
  Heart,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
