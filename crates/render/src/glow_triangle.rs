//! GlowTriangle: one triangle of light in world space, recorded before it is
//! added to the picture (docs/dragon_design.md, 10.4; R646).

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

/// A triangle that is added to the picture, with a light of its own at each
/// corner. Black adds nothing, which is how a soft edge is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlowTriangle {
  /// The three world-space corners, in the order they were recorded.
  pub(crate) corners: [Vec3; 3],
  /// The red, green and blue at each corner, 1 for all that a channel holds.
  /// It may be more, and then the light is white over a wider part of it.
  pub(crate) light: [[f32; 3]; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
