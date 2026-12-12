//! RespawnOutcome: where a respawn landed.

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

/// Where a respawn landed (Spec 9.9.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RespawnOutcome {
  /// The feet position of the new body.
  pub feet: Vec3,
  /// Whether the saved bed spawn was used (L4150).
  pub used_bed: bool,
  /// Whether the saved respawn anchor was used, and so lost a charge
  /// (L4152; R539).
  pub used_anchor: bool,
  /// Whether the "no home bed or charged respawn anchor" message is due
  /// (L4154): the point was missing or could not be used.
  pub bed_missing: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
