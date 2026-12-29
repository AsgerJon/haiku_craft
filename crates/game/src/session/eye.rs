//! The thrown eye of ender in the session (design 6.5; R536).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId, Vec3};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Throws an eye of ender from `from` toward the door of the Gatehouse
  /// nearest to it (design 6.5; R536). It rises, drifts, and falls as an
  /// item that can be picked up again (see `EyeFlight`).
  ///
  /// The player throws eyes in the Overworld only, where the Gatehouses
  /// stand, so the generator here is the Overworld's. A superflat world has
  /// none, and there the eye drifts nowhere: it rises over the thrower and
  /// falls back to him (APPROX, R665).
  ///
  /// # Panics
  ///
  /// When the session is not in the Overworld.
  pub(super) fn throw_eye(&mut self, from: Vec3) {
    assert_eq!(
      self.dimension,
      DimensionId::Overworld,
      "an eye is thrown in the Overworld only (R536)"
    );
    let at = BlockPos::containing(from);
    let target = if self.generator.has_strongholds() {
      self.generator.stronghold_site_nearest(at.x, at.z).door()
    } else {
      at
    };
    self.entities.shoot_eye(from, target);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
