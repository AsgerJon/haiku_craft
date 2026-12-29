//! Gains: the level of a sound in the left and right channels
//! (architecture R381). A `VoiceSource` takes them to a playing clip
//! (R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The level of one sound in each channel, from 0 (silent) to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Gains {
  /// The level in the left channel.
  pub(crate) left: f32,
  /// The level in the right channel.
  pub(crate) right: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Gains {
  /// These levels times `gain` in both channels, so a footstep plays at
  /// its own gain before the stereo levels of its source (R385).
  pub(crate) fn scaled(self, gain: f32) -> Gains {
    Gains {
      left: self.left * gain,
      right: self.right * gain,
    }
  }

  /// These levels, held to a loudness of 1 (L6259): louder ones are turned
  /// down alike, so that the sound keeps its place between the ears (R609).
  pub(crate) fn held(self) -> Gains {
    let loudness = self.left.hypot(self.right);
    if loudness > 1.0 {
      self.scaled(1.0 / loudness)
    } else {
      self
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
  fn r385_a_footstep_gain_scales_both_channels() {
    let gains = Gains {
      left: 1.0,
      right: 0.5,
    };
    let scaled = gains.scaled(0.15);
    assert!((scaled.left - 0.15).abs() < 1e-6, "{}", scaled.left);
    assert!((scaled.right - 0.075).abs() < 1e-6, "{}", scaled.right);
  }

  #[test]
  fn r609_a_raised_sound_is_held_to_1_and_keeps_its_place() {
    let gains = Gains {
      left: 0.6,
      right: 0.8,
    };
    assert_eq!(gains.scaled(0.5).held(), gains.scaled(0.5), "a quiet one");
    let held = gains.scaled(2.0).held();
    assert!((held.left - 0.6).abs() < 1e-6, "{}", held.left);
    assert!((held.right - 0.8).abs() < 1e-6, "{}", held.right);
  }
}
