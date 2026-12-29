//! RainClimate: what falls where, for 64 by 64 chunks about the eye (R710;
//! docs/sky_design.md, 3.4 and 8.7): how dry a chunk is, and from which
//! height on it snows there.
//!
//! The table is empty yet: it knows water alone.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A height over which nothing falls, so that all that falls under it is
/// rain (own value, R710).
const NO_SNOW: f64 = 600.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The table of what falls where (R710).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct RainClimate {
  /// Raised whenever the table is another one, so that the GPU knows when to
  /// take it again (`GpuRain::write`).
  revision: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RainClimate {
  /// Fills the table about `_eye` in `_world` where it is not what it should
  /// be: when a chunk has come in, or the eye is in another chunk. Returns
  /// whether it is another table now. Call it in every frame while the
  /// clouds have gathered.
  pub(crate) fn follow(&mut self, _world: &World, _eye: Vec3) -> bool {
    false
  }

  /// A number that changes whenever the table does.
  pub(crate) fn revision(&self) -> u64 {
    self.revision
  }

  /// How dry it is `_x` blocks east and `_z` blocks south of the eye, 0 or
  /// 1, and from which height on it snows there (`climate_at` in
  /// `shaders/rain_pass.wgsl`).
  pub(crate) fn at(&self, _x: f64, _z: f64) -> (f64, f64) {
    (0.0, NO_SNOW)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
