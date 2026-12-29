//! RainMet: what a ray meets of the falling rain (R710; docs/sky_design.md,
//! 3.4 and 8.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rain along one ray, as `struct Met` in `shaders/rain.wgsl` (R710).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RainMet {
  /// The optical depth of the rain that is drawn.
  pub(crate) veil: f64,
  /// The same with the last thin rain, which only holds a bow.
  pub(crate) thick: f64,
  /// How far away it is in the mean, in blocks.
  pub(crate) distance: f64,
  /// The share of what one sees of it that the sun reaches.
  pub(crate) sunlit: f64,
  /// The share that is water and not snow.
  pub(crate) liquid: f64,
  /// The light of the lightning on it.
  pub(crate) flashed: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RainMet {
  /// No rain at all.
  pub(crate) const NONE: RainMet = RainMet {
    veil: 0.0,
    thick: 0.0,
    distance: 0.0,
    sunlit: 0.0,
    liquid: 1.0,
    flashed: 0.0,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
