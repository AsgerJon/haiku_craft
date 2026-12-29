//! MusicTrack: the pieces of music of the story of the dragon
//! (docs/dragon_design.md, 10.2; architecture R640, R647).
//!
//! Its file is that of its event in the owner's sound table, as with every
//! other sound (`SoundBank`), or a piece of the game's own (R705).
//! Everything else about it is said here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::music_piece::MusicPiece;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A piece of music. It is streamed from its file and heard in both ears,
/// without a place (`Audio::set_music`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MusicTrack {
  /// That of the fight, as long as she rules.
  Fight,
  /// That of her anger, the same piece and higher.
  Anger,
  /// That of the fall and of what comes after it.
  Fall,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicTrack {
  /// Number of tracks, the length of `MusicTrack::ALL`.
  pub const COUNT: usize = 3;

  /// Every track, in declaration order.
  pub const ALL: [MusicTrack; MusicTrack::COUNT] =
    [MusicTrack::Fight, MusicTrack::Anger, MusicTrack::Fall];

  /// Position of this track in `ALL`.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The name of this track's event in the owner's sound table, or `None`
  /// for one that is a piece of the game's own (`own`).
  ///
  /// APPROX: which piece belongs to what is our own choice (R647). There is
  /// one track of a fight in his folder, so her anger is that one, played
  /// higher. Another file for a track is another word here.
  pub fn event(self) -> Option<&'static str> {
    match self {
      MusicTrack::Fight | MusicTrack::Anger => Some("music.dragon"),
      MusicTrack::Fall => None,
    }
  }

  /// The piece of the game's own that this track is, or `None` for one that
  /// the sound table names.
  ///
  /// The owner (28 December 2026): "For the post boss fight, I was thinking
  /// something like clair de lune?" (R705)
  pub(crate) fn own(self) -> Option<MusicPiece> {
    match self {
      MusicTrack::Fight | MusicTrack::Anger => None,
      MusicTrack::Fall => Some(MusicPiece::CLAIR_DE_LUNE),
    }
  }

  /// What the samples of the file are multiplied by.
  ///
  /// APPROX, measured (R647): the track of the fight has a loudness of -45.0
  /// LUFS in the owner's folder, which is almost silence. This brings it to
  /// -20, and her anger 1.7 dB above that. The fall was made at -19.6
  /// (R705). The highest sample comes to 0.90 with them, so nothing is cut
  /// off.
  pub fn raise(self) -> f32 {
    match self {
      MusicTrack::Fight => 18.0,
      MusicTrack::Anger => 22.0,
      MusicTrack::Fall => 1.0,
    }
  }

  /// The pitch that the track is played at, unless a `MusicCue` says
  /// otherwise: 1 as it was recorded, and for her anger two half steps
  /// higher (APPROX, R647).
  pub fn pitch(self) -> f32 {
    match self {
      MusicTrack::Fight | MusicTrack::Fall => 1.0,
      MusicTrack::Anger => 1.122,
    }
  }

  /// Whether the track begins again when it is over, without an end. The
  /// fall is told once.
  pub fn goes_round(self) -> bool {
    match self {
      MusicTrack::Fight | MusicTrack::Anger => true,
      MusicTrack::Fall => false,
    }
  }

  /// How long the file of the track lasts in seconds, at pitch 1. A test
  /// holds it against the file.
  pub fn seconds(self) -> f32 {
    match self {
      MusicTrack::Fight | MusicTrack::Anger => 344.15,
      MusicTrack::Fall => 313.16,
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
  fn r647_the_index_of_a_track_follows_the_all_order() {
    for (position, track) in MusicTrack::ALL.into_iter().enumerate() {
      assert_eq!(track.index(), position);
    }
  }

  #[test]
  fn r647_her_anger_is_the_fight_higher_and_the_fall_is_told_once() {
    let (fight, anger) = (MusicTrack::Fight, MusicTrack::Anger);
    assert_eq!(fight.event(), anger.event());
    // Two half steps, and room for two more within what a sound may have.
    let step = 2.0_f32.powf(1.0 / 12.0);
    assert!((anger.pitch() - step * step).abs() < 1e-3);
    assert!(fight.goes_round() && anger.goes_round());
    assert!(!MusicTrack::Fall.goes_round());
    assert!(MusicTrack::Fall.event().is_none());
    assert_eq!(MusicTrack::Fall.pitch(), 1.0);
  }

  #[test]
  fn r705_a_track_is_an_event_of_the_table_or_a_piece_of_our_own() {
    for track in MusicTrack::ALL {
      assert_ne!(track.event().is_some(), track.own().is_some());
    }
  }
}
