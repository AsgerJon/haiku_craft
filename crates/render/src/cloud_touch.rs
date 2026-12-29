//! CloudTouch: where a ray came into a cloud (R710; docs/sky_design.md,
//! 8.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The place at which a ray came into a cloud, for the light on it: what
/// `cloud_tone` in `shaders/cloud_light.wgsl` is given (R710).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CloudTouch {
  /// The face through which it came.
  pub(crate) face: Direction,
  /// The cell of the map, east and south.
  pub(crate) cell: (i64, i64),
  /// The unit direction of the ray.
  pub(crate) dir: Vec3,
  /// The height of the cloud on that cell in blocks, as it stands there: a
  /// tower may be 96 high.
  pub(crate) rise: f64,
  /// The distance from the eye in blocks.
  pub(crate) entry: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
