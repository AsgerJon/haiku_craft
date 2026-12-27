//! Stride: one tick of a villager's movement (R574, R577).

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

/// What `Mob::tick` does with the body of a villager in this tick, as its
/// day decided. The default is to stand still.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stride {
  /// The point to walk to and come to rest on.
  pub(crate) toward: Option<Vec3>,
  /// Whether to jump, for a step up.
  pub(crate) jump: bool,
  /// Whether to swim up, for a body in deep water.
  pub(crate) swim: bool,
  /// What to turn to while it stands.
  pub(crate) look: Option<Vec3>,
  /// Whether it runs and does not walk (villager document, 13.1; R576).
  pub(crate) hurried: bool,
  /// The speed at which it climbs up a ladder, or down when it is below 0,
  /// in blocks a tick (villager document, 16.4; R577). `None` off a ladder.
  pub(crate) lift: Option<f64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
