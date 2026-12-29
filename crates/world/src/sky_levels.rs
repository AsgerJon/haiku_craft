//! SkyLevels: what the picture takes of the weather (R710;
//! docs/sky_design.md, 5.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The levels of the weather at one moment, as `Weather::shown` gives them
/// (R710).
///
/// `gather` is never under `rain`, nor `tower` under `thunder`, so rain
/// never falls out of a small white cloud.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyLevels {
  /// How hard it rains, from 0 to 1 (`Weather::rain`).
  pub rain: f32,
  /// How hard it thunders, from 0 to 1, scaled by the rain already
  /// (`Weather::thunder`).
  pub thunder: f32,
  /// How far the clouds have gathered to rain clouds, from 0 to 1. It takes
  /// minutes, before a rain and after it.
  pub gather: f32,
  /// How far they have grown to thunderclouds, from 0 to 1.
  pub tower: f32,
  /// The share of the land under rain clouds once they have gathered. At 1
  /// and over it is all of it, and over `MOST_COVER` nothing changes.
  pub cover: f32,
  /// The last thin rain that hangs in the air while the clouds break up,
  /// from 0 to 1. It wets nothing and is not drawn: it only holds a rainbow.
  pub trace: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SkyLevels {
  /// No weather at all.
  pub const CLEAR: SkyLevels = SkyLevels {
    rain: 0.0,
    thunder: 0.0,
    gather: 0.0,
    tower: 0.0,
    cover: 0.0,
    trace: 0.0,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
