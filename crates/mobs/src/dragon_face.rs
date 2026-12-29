//! DragonFace: what the face of the dragon does (docs/dragon_design.md,
//! 6.2; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Five numbers from 0 to 1. The default is a face that does nothing, with
/// the mouth shut.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragonFace {
  /// How far the jaw is open, 35 degrees at 1. In a dive it is 36.
  pub jaw: f32,
  /// How far the corners of the mouth are raised.
  pub corners: f32,
  /// How far the lower lids have come up over the eyes.
  pub lids: f32,
  /// How far the head is sunk, 20 degrees at 1.
  pub bow: f32,
  /// How far the head is held to her right, 12 degrees at 1.
  pub tilt: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonFace {
  /// This face `share` of the way to `to`, number by number.
  pub fn mix(self, to: DragonFace, share: f32) -> DragonFace {
    let part = |a: f32, b: f32| a + (b - a) * share;
    DragonFace {
      jaw: part(self.jaw, to.jaw),
      corners: part(self.corners, to.corners),
      lids: part(self.lids, to.lids),
      bow: part(self.bow, to.bow),
      tilt: part(self.tilt, to.tilt),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
