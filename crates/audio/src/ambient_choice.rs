//! Which looping ambience a listener hears, and at what level (R384).
//!
//! The rules are in the order they are checked. A cell under no sky
//! and below the surface is a cave. Otherwise, open sky under rain is
//! the rain bed, except in a desert, which has no rain (L250). Otherwise,
//! open desert sand at the surface is the wind bed. Anywhere else is
//! silent. The spec names no loop for plains, forest, or the other
//! biomes, so those stay silent here.
//!
//! Gaps: the underwater loop (L6342) and the Nether loops (L6339) are
//! not chosen, since the inputs have no submersion or Nether flag. The
//! additions (L6340) and the dry grass ambience (L6344) are not built.
//! The mood counter and its 6000 tick delay (L6341) are not built, so
//! the one-shot `CaveMood` is never chosen; `CaveDrone` stands in for it
//! as a continuous loop. Thunder has no loop rule, since a strike is a
//! one-shot (L6350).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::sound::Sound;
use crate::surroundings::Surroundings;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The top sky light level, which is open sky at midday (L245).
const SKY_LIGHT_TOP: u8 = 15;

/// The cave drone's level at the surface of an enclosed cell.
///
/// APPROX: the spec gives no level for the cave sound. It is a floor so
/// a shallow cave is still heard, and the level grows to 1 with depth.
const CAVE_BASE_LEVEL: f32 = 0.3;

/// The depth, in blocks below the surface, at which the cave drone
/// reaches its full level.
///
/// APPROX: the spec says the mood sound grows "the more it has built
/// up" (L6341, unverified), and gives no depth at which it is full.
const CAVE_FULL_DEPTH: f32 = 64.0;

/// The desert wind's level under full open sky.
///
/// APPROX: the spec gives no level for the desert wind (L6344).
const WIND_LEVEL: f32 = 0.6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The ambient loop a listener hears, and its level.
///
/// The level is the loop's target gain, 0 to 1, before the category
/// volume and the master volume (L6259). A silent choice has `sound`
/// `None` and level 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AmbientChoice {
  /// The looping sound to play, or `None` for silence.
  pub sound: Option<Sound>,
  /// The loop's level, from 0 to 1.
  pub level: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AmbientChoice {
  /// The loop for `place`, and its level (R384).
  ///
  /// Rules, in order:
  /// 1. Sky light 0 and depth above 0 is a cave: the cave drone, at a
  ///    level that grows with depth (L91, L6341).
  /// 2. Sky light above 0, rain above 0, and not a desert is the rain
  ///    bed, at the rain level times the sky light share, so rain
  ///    under a roof is quieter (L6350).
  /// 3. Sky light above 0, a desert, and depth 0 or less is the wind
  ///    bed, at the wind level times the sky light share (L6344).
  /// 4. Otherwise silence.
  ///
  /// # Panics
  ///
  /// When `sky_light` is above 15, or when `rain` is not a number in the
  /// range from 0 to 1. The weather and the light keep both in range, so
  /// this guards the caller.
  pub fn choose(place: Surroundings) -> AmbientChoice {
    assert!(
      place.sky_light <= SKY_LIGHT_TOP,
      "sky light {} is above {SKY_LIGHT_TOP}",
      place.sky_light
    );
    assert!(
      (0.0..=1.0).contains(&place.rain),
      "rain level {} is outside 0..=1",
      place.rain
    );
    let share = f32::from(place.sky_light) / f32::from(SKY_LIGHT_TOP);
    if place.sky_light == 0 && place.depth > 0 {
      let depth = (place.depth as f32 / CAVE_FULL_DEPTH).min(1.0);
      let level = CAVE_BASE_LEVEL + (1.0 - CAVE_BASE_LEVEL) * depth;
      return AmbientChoice::playing(Sound::CaveDrone, level);
    }
    if place.sky_light > 0 && place.rain > 0.0 && !place.desert {
      return AmbientChoice::playing(Sound::RainLoop, place.rain * share);
    }
    if place.sky_light > 0 && place.desert && place.depth <= 0 {
      return AmbientChoice::playing(Sound::WindLoop, WIND_LEVEL * share);
    }
    AmbientChoice::silent()
  }

  /// The silent choice: no loop, level 0.
  fn silent() -> AmbientChoice {
    AmbientChoice {
      sound: None,
      level: 0.0,
    }
  }

  /// The choice of `sound` at `level`.
  fn playing(sound: Sound, level: f32) -> AmbientChoice {
    AmbientChoice {
      sound: Some(sound),
      level,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A place with no desert, depth 0, and the given light and rain.
  fn plains(sky_light: u8, rain: f32) -> Surroundings {
    Surroundings {
      desert: false,
      depth: 0,
      sky_light,
      rain,
    }
  }

  #[test]
  fn r384_a_cave_cell_chooses_the_cave_loop() {
    let cave = Surroundings {
      desert: false,
      depth: 10,
      sky_light: 0,
      rain: 0.0,
    };
    let choice = AmbientChoice::choose(cave);
    assert_eq!(choice.sound, Some(Sound::CaveDrone));
    assert!(choice.level > 0.0 && choice.level <= 1.0);
  }

  #[test]
  fn r384_the_cave_level_grows_with_depth_to_full() {
    let level = |depth: i32| {
      let place = Surroundings {
        desert: false,
        depth,
        sky_light: 0,
        rain: 0.0,
      };
      AmbientChoice::choose(place).level
    };
    assert!(level(1) < level(16));
    assert!(level(16) < level(32));
    assert!(level(32) < level(64));
    assert!((level(64) - 1.0).abs() < 1e-6);
    assert!((level(500) - 1.0).abs() < 1e-6);
  }

  #[test]
  fn r384_open_sky_in_rain_chooses_the_rain_loop() {
    let choice = AmbientChoice::choose(plains(15, 1.0));
    assert_eq!(choice.sound, Some(Sound::RainLoop));
    assert_eq!(choice.level, 1.0);
  }

  #[test]
  fn r384_rain_under_a_roof_is_quieter_than_open_sky() {
    let roof = AmbientChoice::choose(plains(5, 1.0));
    let open = AmbientChoice::choose(plains(15, 1.0));
    assert_eq!(roof.sound, Some(Sound::RainLoop));
    assert!(roof.level < open.level);
  }

  #[test]
  fn r384_a_desert_has_no_rain_loop() {
    let desert = Surroundings {
      desert: true,
      depth: 0,
      sky_light: 15,
      rain: 1.0,
    };
    let choice = AmbientChoice::choose(desert);
    assert_ne!(choice.sound, Some(Sound::RainLoop));
    assert_eq!(choice.sound, Some(Sound::WindLoop));
  }

  #[test]
  fn r384_the_open_desert_surface_chooses_the_wind_loop() {
    let desert = Surroundings {
      desert: true,
      depth: 0,
      sky_light: 15,
      rain: 0.0,
    };
    let choice = AmbientChoice::choose(desert);
    assert_eq!(choice.sound, Some(Sound::WindLoop));
    assert_eq!(choice.level, WIND_LEVEL);
  }

  #[test]
  fn r384_open_plains_in_clear_weather_are_silent() {
    let choice = AmbientChoice::choose(plains(15, 0.0));
    assert_eq!(choice.sound, None);
    assert_eq!(choice.level, 0.0);
  }

  #[test]
  fn r384_the_level_is_within_zero_and_one() {
    for desert in [false, true] {
      for depth in [-5, 0, 1, 40, 200] {
        for sky_light in 0..=SKY_LIGHT_TOP {
          for rain in [0.0, 0.25, 1.0] {
            let place = Surroundings {
              desert,
              depth,
              sky_light,
              rain,
            };
            let choice = AmbientChoice::choose(place);
            assert!((0.0..=1.0).contains(&choice.level), "{place:?}");
            if choice.sound.is_none() {
              assert_eq!(choice.level, 0.0, "{place:?}");
            }
          }
        }
      }
    }
  }

  #[test]
  #[should_panic(expected = "is above 15")]
  fn r384_a_sky_light_above_fifteen_is_refused() {
    AmbientChoice::choose(plains(16, 0.0));
  }

  #[test]
  #[should_panic(expected = "outside 0..=1")]
  fn r384_a_rain_level_above_one_is_refused() {
    AmbientChoice::choose(plains(15, 1.5));
  }
}
