//! LightRing: a ring of light on the ground, in a well or over the stage
//! (docs/dragon_design.md, 10.4 and 24.2; R640, R703).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A ring of light, which is added to the picture. It is level, or leans.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightRing {
  /// Its middle.
  pub at: Vec3,
  /// The blocks from its middle to the middle of its band.
  pub radius: f32,
  /// How wide its band is, in blocks.
  pub width: f32,
  /// How much higher it lies for each block to the east and for each block
  /// to the south of its middle; twice 0 for one that is level (R703).
  pub slope: (f32, f32),
  /// Its colour.
  pub rgb: Rgb,
  /// How strong it is, 1 for the full colour.
  pub strength: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
