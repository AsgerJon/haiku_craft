//! RainColumns: how high the columns about the eye reach and what falls
//! there (R710; docs/sky_design.md, 3.5 and 8.7): 48 by 48 of them, by which
//! no drop falls through a roof.
//!
//! The table is empty yet.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The table of the columns about the eye (R710).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct RainColumns {
  /// Raised whenever the table is another one, so that the GPU knows when to
  /// take it again (`GpuDrops::write`).
  revision: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RainColumns {
  /// Fills the table about `_eye` in `_world`, once for each tick of the
  /// game time. Call it in every frame in which it rains.
  pub(crate) fn follow(&mut self, _world: &World, _eye: Vec3) {}

  /// A number that changes whenever the table does.
  pub(crate) fn revision(&self) -> u64 {
    self.revision
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
