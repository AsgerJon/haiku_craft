//! Gains: the level of a sound in the left and right channels, and the
//! mix of a mono sound into interleaved stereo at those levels
//! (architecture R381).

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
///
/// The spec makes a non-attenuating sound always full volume and centred
/// (L6263), and `Gains::CENTRE_FULL` is that level.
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
  /// Full volume in both channels: the centred, non-attenuating level
  /// that `Audio::play` uses (L6263).
  pub(crate) const CENTRE_FULL: Gains = Gains {
    left: 1.0,
    right: 1.0,
  };

  /// These levels times `gain` in both channels, so a footstep plays at
  /// its own gain before the stereo levels of its source (R385).
  pub(crate) fn scaled(self, gain: f32) -> Gains {
    Gains {
      left: self.left * gain,
      right: self.right * gain,
    }
  }

  /// Mixes the mono samples `mono` into interleaved stereo at these
  /// levels: the left and right sample of each input sample, in turn.
  ///
  /// The result holds two samples for every input sample.
  pub(crate) fn interleave(self, mono: &[f32]) -> Vec<f32> {
    let mut stereo = Vec::with_capacity(mono.len() * 2);
    for sample in mono {
      stereo.push(*sample * self.left);
      stereo.push(*sample * self.right);
    }
    stereo
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r381_the_centre_full_gains_copy_the_mono_sound_to_both_channels() {
    let mono = [0.5_f32, -0.25];
    let stereo = Gains::CENTRE_FULL.interleave(&mono);
    assert_eq!(stereo, vec![0.5, 0.5, -0.25, -0.25]);
  }

  #[test]
  fn r381_each_channel_takes_its_own_level() {
    let gains = Gains {
      left: 1.0,
      right: 0.5,
    };
    let stereo = gains.interleave(&[0.5, -0.25]);
    assert_eq!(stereo, vec![0.5, 0.25, -0.25, -0.125]);
  }

  #[test]
  fn r381_a_stereo_mix_has_two_samples_per_mono_sample() {
    let mono = [0.1_f32; 7];
    let stereo = Gains::CENTRE_FULL.interleave(&mono);
    assert_eq!(stereo.len(), 2 * mono.len());
  }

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
  fn r381_a_silent_level_gives_silence() {
    let gains = Gains {
      left: 0.0,
      right: 0.0,
    };
    let stereo = gains.interleave(&[0.9, -0.9, 0.3]);
    assert!(stereo.iter().all(|s| *s == 0.0));
  }
}
