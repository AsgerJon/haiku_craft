//! SkyFlash: the lightnings of a moment as the picture shows them (R710;
//! docs/sky_design.md, 3.6 and 8.7): the strikes of the world, and those
//! inside of clouds, which need no rule and no state.
//!
//! There is none yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_world::{SkyLevels, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// No lightning, as `SkyHour::flashes` has it.
pub(crate) const NO_FLASHES: [[f32; 4]; 2] = [[0.0; 4]; 2];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The two strongest lightnings in `_world` at the moment `_partial` of the
/// way to the next tick, the strongest first, with the weather at `_levels`:
/// for each its place from the eye at `_eye`, east and south, its height
/// over the underside of the clouds, all in blocks, and its strength from 0
/// to 1.
///
/// `_strikes` are the feet of the bolts that stand in this moment.
pub(crate) fn flashes_of(
  _world: &World,
  _levels: SkyLevels,
  _eye: Vec3,
  _strikes: &[Vec3],
  _partial: f32,
) -> [[f32; 4]; 2] {
  NO_FLASHES
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
