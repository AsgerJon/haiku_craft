//! FlatTriangle: one flat-coloured triangle of entity geometry in world
//! space, recorded before it is rasterized.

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

/// A flat-coloured triangle in world space (architecture section 8).
///
/// The colour is final: the face shade is already applied (L6016).
#[derive(Clone, Copy, Debug)]
pub(crate) struct FlatTriangle {
  /// The three world-space corners, in the order they were recorded.
  pub(crate) corners: [Vec3; 3],
  /// The shaded colour of the whole triangle.
  pub(crate) colour: Rgb,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
