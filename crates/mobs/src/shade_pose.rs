//! ShadePose: an Enderman of the scene as he is drawn
//! (docs/dragon_design.md, 6.7; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Turn, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the figures who stand on the island and run from the dragon, at
/// one moment. They are no creatures of the store.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadePose {
  /// The place of the feet.
  pub feet: Vec3,
  /// The way the body faces, in radians: 0 is south, and it grows toward
  /// the east, the left of one who looks south, as a `Turn` does. So he
  /// looks along (sin yaw, 0, cos yaw).
  pub yaw: f64,
  /// How the head is turned against the body.
  pub head: Turn,
  /// How far he is into his stride, in radians: its sine swings the limbs.
  /// 0 for one who stands.
  pub step: f64,
  /// How far the jaw has dropped, 0 to 1.
  pub jaw: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
