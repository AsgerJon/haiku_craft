//! BenchWeather: the weather that a `--frame-bench` run is in (R710).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A weather that the command `weather` of the game can bring (R710).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchWeather {
  /// Rain where the player is.
  Rain,
  /// Showers with open sky between them. The command has the word once the
  /// rules of the world know showers.
  Showers,
  /// A thunderstorm.
  Thunder,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BenchWeather {
  /// All of them, in the order of the usage text.
  pub const ALL: [BenchWeather; 3] =
    [BenchWeather::Rain, BenchWeather::Showers, BenchWeather::Thunder];

  /// The weather with the name `name`, or None.
  pub fn from_name(name: &str) -> Option<BenchWeather> {
    BenchWeather::ALL.into_iter().find(|own| own.name() == name)
  }

  /// Its name, as the command line and the command of the game have it.
  pub fn name(self) -> &'static str {
    match self {
      BenchWeather::Rain => "rain",
      BenchWeather::Showers => "showers",
      BenchWeather::Thunder => "thunder",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_a_bench_weather_is_found_by_its_name() {
    for own in BenchWeather::ALL {
      assert_eq!(BenchWeather::from_name(own.name()), Some(own));
    }
    assert_eq!(BenchWeather::from_name("clear"), None);
  }
}
