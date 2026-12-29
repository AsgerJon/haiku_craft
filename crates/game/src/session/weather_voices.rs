//! The sounds of the weather (R710; docs/sky_design.md, 3.7): the voices of
//! the rain about the player, and the thunder that is on its way to him.
//!
//! Nothing sounds yet. `Session::tick_weather_voices` is called in every
//! tick, right after the weather of the world has moved.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the sounds of the weather keep from tick to tick (R710). Runtime
/// only: a load begins with none of it.
#[derive(Debug, Default, PartialEq)]
pub(super) struct WeatherVoices {}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Lets the weather of this tick be heard (R710).
  pub(super) fn tick_weather_voices(&mut self) {
    assert_eq!(
      self.weather_voices,
      WeatherVoices::default(),
      "the weather has no voice yet"
    );
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
