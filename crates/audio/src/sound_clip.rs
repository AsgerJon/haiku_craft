//! SoundClip: one clip file of a sound event, with its own volume and
//! range (architecture R524).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One clip file of a sound event, as the owner's sound table lists it
/// (`textures/sounds/sound_volumes.json`, field `files`).
#[derive(Clone, Debug, PartialEq)]
pub struct SoundClip {
  /// The clip file.
  pub path: PathBuf,
  /// The file's own volume, which scales the volume the sound is played
  /// at (the table's `volume`).
  pub volume: f32,
  /// The distance in blocks at which the clip falls silent when it is
  /// played at a volume of 1 or less (the table's
  /// `attenuation_distance`).
  pub attenuation: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundClip {
  /// The gain of this clip at its source when it is played at the volume
  /// `play`: the play volume times the file volume, held to 0 to 1 (the
  /// sound volume spec, "Gain chain"). A volume above 1 is no louder
  /// than 1.
  pub fn gain(&self, play: f32) -> f32 {
    (play * self.volume).clamp(0.0, 1.0)
  }

  /// The distance in blocks at which this clip falls silent when it is
  /// played at the volume `play`: the attenuation distance, times the
  /// play volume times the file volume where that is above 1 (the sound
  /// volume spec, "Distance"). A louder play carries farther.
  pub fn range(&self, play: f32) -> f64 {
    f64::from((play * self.volume).max(1.0) * self.attenuation)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A clip of the given file volume, with the default range of 16.
  fn clip(volume: f32) -> SoundClip {
    SoundClip {
      path: PathBuf::from("x.ogg"),
      volume,
      attenuation: 16.0,
    }
  }

  #[test]
  fn r524_the_gain_is_play_times_file_and_never_above_one() {
    assert_eq!(clip(1.0).gain(0.4), 0.4);
    assert_eq!(clip(0.5).gain(0.5), 0.25);
    assert_eq!(clip(1.0).gain(4.0), 1.0, "an explosion is no louder");
    assert_eq!(clip(1.0).gain(0.0), 0.0);
  }

  #[test]
  fn r524_a_volume_above_one_carries_farther() {
    // The examples of the sound volume spec: most sounds 16 blocks, a
    // note block at 3.0 carries 48, an explosion at 4.0 carries 64.
    assert_eq!(clip(1.0).range(1.0), 16.0);
    assert_eq!(clip(1.0).range(0.2), 16.0);
    assert_eq!(clip(1.0).range(3.0), 48.0);
    assert_eq!(clip(1.0).range(4.0), 64.0);
    // The file volume counts in the product.
    assert_eq!(clip(0.5).range(4.0), 32.0);
  }
}
