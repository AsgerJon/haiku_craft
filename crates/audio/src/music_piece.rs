//! MusicPiece: where the frames of a track come from (architecture R705).
//!
//! A track is a file of the owner's sound folder, or a piece of the game's
//! own, which lies in the program itself (crates/audio/music/README.md).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::audio_error::AudioError;
use crate::music_file::MusicFile;
use crate::sound_clip::SoundClip;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the frames of a track come from.
#[derive(Clone)]
pub(crate) enum MusicPiece {
  /// A piece of the game's own.
  Own {
    /// The name of its file, for a message.
    name: &'static str,
    /// The bytes of the file.
    data: &'static [u8],
  },
  /// A file of the owner's sound folder, as his table lists it.
  Listed(SoundClip),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicPiece {
  /// Debussy's Clair de lune, played by us from a score that is in the
  /// public domain (crates/audio/music/README.md).
  pub(crate) const CLAIR_DE_LUNE: MusicPiece = MusicPiece::Own {
    name: "clair_de_lune.ogg",
    data: include_bytes!("../music/clair_de_lune.ogg"),
  };

  /// The piece from its beginning. Nothing but its head is decoded yet.
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when it cannot be read or decoded.
  pub(crate) fn open(&self) -> Result<MusicFile, AudioError> {
    match self {
      MusicPiece::Own { name, data } => MusicFile::built_in(name, data),
      MusicPiece::Listed(clip) => MusicFile::open(&clip.path),
    }
  }

  /// What the table multiplies the samples by: 1 for a piece of our own.
  pub(crate) fn volume(&self) -> f32 {
    match self {
      MusicPiece::Own { .. } => 1.0,
      MusicPiece::Listed(clip) => clip.volume,
    }
  }

  /// The name of the file, for a message.
  pub(crate) fn name(&self) -> String {
    match self {
      MusicPiece::Own { name, .. } => (*name).to_string(),
      MusicPiece::Listed(clip) => clip.path.display().to_string(),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::*;

  #[test]
  fn r705_our_own_piece_opens_without_any_folder() {
    let piece = MusicPiece::CLAIR_DE_LUNE;
    assert_eq!(piece.volume(), 1.0);
    assert_eq!(piece.name(), "clair_de_lune.ogg");
    let file = piece.open().expect("it lies in the program");
    assert_eq!(file.rate(), 44_100);
    assert!(file.take(1_000).count() == 1_000, "it has frames");
  }

  #[test]
  fn r705_a_listed_piece_is_its_file_with_the_volume_of_the_table() {
    let piece = MusicPiece::Listed(SoundClip {
      path: PathBuf::from("no/such/track.ogg"),
      volume: 0.5,
      attenuation: 16.0,
    });
    assert_eq!(piece.volume(), 0.5);
    assert_eq!(piece.name(), "no/such/track.ogg");
    assert!(piece.open().is_err(), "there is no such file");
  }

  #[test]
  fn r705_bytes_that_are_no_music_say_whose_they_are() {
    let piece = MusicPiece::Own {
      name: "noise",
      data: b"this is no music",
    };
    match piece.open() {
      Err(AudioError::Clip { path, reason }) => {
        assert_eq!(path, PathBuf::from("noise"));
        assert!(reason.contains("cannot be decoded"), "{reason}");
      }
      Err(other) => panic!("the wrong error: {other}"),
      Ok(_) => panic!("it is no music"),
    }
  }
}
