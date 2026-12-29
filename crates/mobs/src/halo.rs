//! Halo: a round light (docs/dragon_design.md, 10.4; R640).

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

/// A soft disc of light that faces the eye and is added to the picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Halo {
  /// Its middle.
  pub at: Vec3,
  /// How far it reaches from its middle, in blocks.
  pub reach: f32,
  /// The share of the distance from the eye that it reaches at least, so
  /// that it is seen from afar; 0 for one that may get as small as it is.
  pub least: f32,
  /// Its colour in the middle.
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
