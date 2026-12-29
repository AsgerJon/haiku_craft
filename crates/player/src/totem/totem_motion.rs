//! TotemMotion: how the picture of a totem animation moves (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::TotemKeyframe;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How the picture of a totem animation moves (the README, the field
/// `motion`).
#[derive(Clone, Debug, PartialEq)]
pub enum TotemMotion {
  /// Along these keyframes, of which there is at least one.
  Keyframes(Vec<TotemKeyframe>),
  /// At the viewer from the distance, turning, swinging and wobbling, as
  /// `TotemFlight` has it: the motion of the game's own totem.
  Flight,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemMotion {
  /// The word for a motion along keyframes, which is the default.
  pub const KEYFRAMES: &'static str = "keyframes";

  /// The word for the flight of the totem.
  pub const FLIGHT: &'static str = "vanilla_totem";

  /// The word for this motion in the file of an animation.
  pub fn name(&self) -> &'static str {
    match self {
      TotemMotion::Keyframes(_) => TotemMotion::KEYFRAMES,
      TotemMotion::Flight => TotemMotion::FLIGHT,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
