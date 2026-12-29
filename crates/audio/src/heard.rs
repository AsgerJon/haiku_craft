//! Heard: how one sound reaches the two ears of the player (architecture
//! R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f32::consts::FRAC_1_SQRT_2;

use crate::gains::Gains;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How one sound reaches the two ears at one moment. `Listener::hear`
/// works it out, and a `VoiceSource` glides to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Heard {
  /// The level in each ear.
  pub(crate) gains: Gains,
  /// How many samples later than the right ear the left one hears it. It is
  /// below 0 when the right ear is the one that hears it later.
  pub(crate) left_lag: f32,
  /// How much of each new sample the low pass takes: 1 is the clip as it
  /// was recorded, and less is duller.
  pub(crate) clear: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Heard {
  /// What the player hears of himself: the same in both ears, in the middle
  /// of the equal-power law (R381).
  pub(crate) const OWN: Heard = Heard {
    gains: Gains {
      left: FRAC_1_SQRT_2,
      right: FRAC_1_SQRT_2,
    },
    left_lag: 0.0,
    clear: 1.0,
  };

  /// This with its levels times `gain`.
  pub(crate) fn scaled(self, gain: f32) -> Heard {
    Heard {
      gains: self.gains.scaled(gain),
      ..self
    }
  }

  /// This at the level `level` of a volume slider (R609). A level above 1
  /// raises it, and what is heard is held to a loudness of 1 then, after
  /// the distance, so a creature that is as loud as can be beside the player
  /// is raised far from him (APPROX).
  pub(crate) fn raised(self, level: f32) -> Heard {
    let heard = self.scaled(level);
    if level <= 1.0 {
      return heard;
    }
    Heard {
      gains: heard.gains.held(),
      ..heard
    }
  }

  /// The level in the louder ear.
  pub(crate) fn loudness(self) -> f32 {
    self.gains.left.max(self.gains.right)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Vec3;

  use super::*;
  use crate::listener::Listener;

  #[test]
  fn r608_the_own_sounds_are_those_of_a_source_at_the_ear() {
    let ear = Vec3::new(10.0, -20.0, 30.0);
    let listener = Listener::new(ear, 135.0);
    let heard = listener.hear(ear, 16.0).expect("nothing is nearer");
    assert!((heard.loudness() - Heard::OWN.loudness()).abs() < 1e-6);
    assert!((heard.gains.left - heard.gains.right).abs() < 1e-6);
    assert_eq!((heard.left_lag, heard.clear), (0.0, 1.0));
  }

  #[test]
  fn r608_a_gain_changes_the_levels_alone() {
    let far = Heard {
      gains: Gains {
        left: 0.5,
        right: 0.25,
      },
      left_lag: -7.0,
      clear: 0.5,
    };
    let half = far.scaled(0.5);
    assert_eq!((half.gains.left, half.gains.right), (0.25, 0.125));
    assert_eq!((half.left_lag, half.clear), (-7.0, 0.5));
    assert_eq!(far.loudness(), 0.5);
  }
}
