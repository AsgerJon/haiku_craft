//! Course: where the dragon is and how she flies at one moment
//! (docs/dragon_design.md, 6.3; R645).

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

/// A place, a way and a speed. Two legs of her flight that share one join
/// without a jerk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Course {
  /// The place of her heart.
  pub at: Vec3,
  /// The way she flies, 1 long.
  pub way: Vec3,
  /// How fast, in blocks a tick.
  pub speed: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Course {
  /// She is at `at` and flies along `way`, which is not 0 long, at `speed`.
  ///
  /// # Panics
  ///
  /// When `way` has no length.
  pub fn new(at: Vec3, way: Vec3, speed: f64) -> Course {
    Course {
      at,
      way: way.normalized(),
      speed,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
