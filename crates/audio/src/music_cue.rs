//! MusicCue: which music is to be heard, and how (docs/dragon_design.md,
//! 14.6; architecture R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::music_track::MusicTrack;
use crate::voice_source::{PITCH_MAX, PITCH_MIN};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which music is to be heard, and how (`Audio::set_music`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MusicCue {
  /// The piece.
  pub track: MusicTrack,
  /// The share of its loudness that it has, from 0 to 1. At 0 it plays on
  /// unheard, and does not begin anew when it is raised.
  pub level: f32,
  /// How fast it is read, 1 as it was recorded, held to 0.5 to 2 (L6259).
  /// It stands for itself and is not taken times `MusicTrack::pitch`.
  pub pitch: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicCue {
  /// `track` at its full loudness and at the pitch that it has by itself.
  pub fn of(track: MusicTrack) -> MusicCue {
    MusicCue {
      track,
      level: 1.0,
      pitch: track.pitch(),
    }
  }

  /// This cue with level and pitch in the range that they are held to.
  ///
  /// # Panics
  ///
  /// When the level or the pitch is not finite: a cue that is not equal to
  /// itself would be a new one in each tick.
  pub(crate) fn held(self) -> MusicCue {
    let MusicCue {
      track,
      level,
      pitch,
    } = self;
    assert!(level.is_finite(), "{track:?} at the level {level}");
    assert!(pitch.is_finite(), "{track:?} at the pitch {pitch}");
    MusicCue {
      track,
      level: level.clamp(0.0, 1.0),
      pitch: pitch.clamp(PITCH_MIN as f32, PITCH_MAX as f32),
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
  fn r647_a_cue_is_held_to_what_a_track_can_be() {
    let cue = MusicCue::of(MusicTrack::Anger);
    assert_eq!((cue.level, cue.pitch), (1.0, 1.122));
    assert_eq!(cue.held(), cue);
    let wild = MusicCue {
      level: 7.0,
      pitch: 0.1,
      ..cue
    };
    assert_eq!((wild.held().level, wild.held().pitch), (1.0, 0.5));
    let other = MusicCue {
      level: -1.0,
      pitch: 9.0,
      ..cue
    };
    assert_eq!((other.held().level, other.held().pitch), (0.0, 2.0));
  }
}
