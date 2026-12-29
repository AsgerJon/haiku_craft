//! TwilightColour: the names of the colours that an evening is made of
//! (R710; docs/sky_design.md, 2.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many colours there are.
pub(crate) const COLOURS: usize = 15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the fifteen colours of a twilight, in the order of the tables
/// (`twilight_keys.rs`) and of `TwilightTones::colours` (R710).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TwilightColour {
  /// The sky straight up.
  Zenith,
  /// The sky over the sun, some 25 degrees up.
  SunHigh,
  /// The sky over the sun, some 8 degrees up.
  SunMid,
  /// The horizon under the sun.
  SunLow,
  /// The sky opposite the sun, some 25 degrees up.
  FarHigh,
  /// The sky opposite the sun, some 8 degrees up.
  FarMid,
  /// The horizon opposite the sun.
  FarLow,
  /// Far under the horizon, as one sees it from up high.
  Deep,
  /// The glow about the sun.
  Halo,
  /// A cloud in full light, on the side of the sun.
  LitNear,
  /// A cloud in full light, opposite the sun.
  LitFar,
  /// A cloud that the light reaches through some other cloud, on the side of
  /// the sun.
  EmberNear,
  /// The same opposite the sun.
  EmberFar,
  /// A cloud that no light reaches, on the side of the sun.
  ShadeNear,
  /// The same opposite the sun.
  ShadeFar,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_last_colour_is_the_fifteenth() {
    assert_eq!(TwilightColour::Zenith as usize, 0);
    assert_eq!(TwilightColour::Halo as usize, 8);
    assert_eq!(TwilightColour::ShadeFar as usize, COLOURS - 1);
  }
}
