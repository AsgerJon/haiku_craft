//! LightRay: a beam of light (docs/dragon_design.md, 10.4; R640).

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

/// A beam from one point of the land to another, which is added to the
/// picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightRay {
  /// Where it begins: at the crystal.
  pub from: Vec3,
  /// Where it ends: at her breast.
  pub to: Vec3,
  /// Half of its width in blocks.
  pub half: f32,
  /// Its colour, with its strength in it.
  pub rgb: Rgb,
  /// How far its pulses have run from its beginning, in blocks. `None` for
  /// one that has none.
  pub flow: Option<f32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
