//! MusicFile: the frames of a track as they are decoded from its file
//! (docs/dragon_design.md, 10.2; architecture R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use rodio::{Decoder, Source};

use crate::audio_error::AudioError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A track that is read from its file, frame after frame: a left and a right
/// sample each.
pub(crate) struct MusicFile {
  /// The decoder, by the samples that it gives: those of all channels of a
  /// frame, and then those of the next one.
  samples: Box<dyn Iterator<Item = f32>>,
  /// How many channels a frame of the file has.
  channels: u16,
  /// How many frames a second has.
  rate: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicFile {
  /// Opens the track `path` at its beginning. Nothing but the head of the
  /// file is decoded yet.
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when the file cannot be read or decoded.
  pub(crate) fn open(path: &Path) -> Result<MusicFile, AudioError> {
    let file = File::open(path)
      .map_err(|e| no_track(path, format!("cannot be read: {e}")))?;
    let decoder = Decoder::try_from(file)
      .map_err(|e| no_track(path, format!("cannot be decoded: {e}")))?;
    Ok(MusicFile::of(decoder))
  }

  /// As `open`, for a file that lies in the program: its bytes are `data`,
  /// and an error calls it `name` (R705).
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when the bytes cannot be decoded.
  pub(crate) fn built_in(
    name: &str,
    data: &'static [u8],
  ) -> Result<MusicFile, AudioError> {
    let decoder = Decoder::try_from(Cursor::new(data)).map_err(|e| {
      no_track(Path::new(name), format!("cannot be decoded: {e}"))
    })?;
    Ok(MusicFile::of(decoder))
  }

  /// The track whose samples `decoder` gives.
  fn of<R: Read + Seek + 'static>(decoder: Decoder<R>) -> MusicFile {
    let channels = decoder.channels().get();
    let rate = decoder.sample_rate().get();
    MusicFile {
      samples: Box::new(decoder),
      channels,
      rate,
    }
  }

  /// How many frames a second has.
  pub(crate) fn rate(&self) -> u32 {
    self.rate
  }
}

impl Iterator for MusicFile {
  type Item = [f32; 2];

  /// The next frame, or `None` at the end of the file. A track with one
  /// channel is heard in both ears, and of more than two the first two are
  /// (APPROX, R647).
  fn next(&mut self) -> Option<[f32; 2]> {
    let left = self.samples.next()?;
    let mut frame = [left, left];
    for channel in 1..self.channels {
      let sample = self.samples.next()?;
      if channel == 1 {
        frame[1] = sample;
      }
    }
    Some(frame)
  }
}

/// The error of a track `path` that does not open, for `reason`.
fn no_track(path: &Path, reason: String) -> AudioError {
  AudioError::Clip {
    path: path.to_path_buf(),
    reason,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::*;
  use crate::music_feed::FOLD_FRAMES;
  use crate::music_reel::MusicReel;
  use crate::music_track::MusicTrack;
  use crate::sound_bank::SoundBank;

  /// The sound folder of the repository, found from this crate.
  fn sound_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures/sounds")
  }

  /// The loudness in decibels of a track that is handed over frame after
  /// frame, and what else is to be known of it.
  ///
  /// It is the energy of the parts of 0.4 seconds that are not silent and
  /// not 10 decibels quieter than the others, as in the usual measure of
  /// loudness, but without its weighting of the ear.
  #[derive(Default)]
  struct Measure {
    /// The frames so far.
    frames: usize,
    /// The energy of the part that is not whole yet.
    part: f64,
    /// The mean energy of a frame of each whole part.
    parts: Vec<f64>,
    /// The highest sample.
    peak: f32,
    /// The last frame.
    last: Option<[f32; 2]>,
    /// The largest step between two frames.
    step: f32,
  }

  impl Measure {
    /// The frames of a part at 44,100 hertz.
    const PART: usize = 17_640;

    /// Takes the next frame.
    fn take(&mut self, frame: [f32; 2]) {
      for (ear, sample) in frame.into_iter().enumerate() {
        self.peak = self.peak.max(sample.abs());
        self.part += f64::from(sample) * f64::from(sample);
        if let Some(last) = self.last {
          self.step = self.step.max((sample - last[ear]).abs());
        }
      }
      self.last = Some(frame);
      self.frames += 1;
      if self.frames.is_multiple_of(Measure::PART) {
        self.parts.push(self.part / Measure::PART as f64);
        self.part = 0.0;
      }
    }

    /// The mean of the parts above `least` in decibels.
    fn above(&self, least: f64) -> f64 {
      let loud: Vec<f64> = self
        .parts
        .iter()
        .copied()
        .filter(|energy| 10.0 * energy.log10() > least)
        .collect();
      10.0 * (loud.iter().sum::<f64>() / loud.len() as f64).log10()
    }

    /// The loudness of the whole.
    fn loudness(&self) -> f64 {
      self.above(self.above(-70.0) - 10.0)
    }
  }

  #[test]
  fn r647_the_tracks_are_as_long_and_as_loud_as_their_figures_say() {
    let bank = SoundBank::open(&sound_folder()).expect("it opens");
    let pieces = bank.track_pieces();
    let mut loud = Vec::new();
    for track in [MusicTrack::Fight, MusicTrack::Fall] {
      let piece = pieces[track.index()].as_ref().expect("it is there");
      let file = piece.open().expect("it opens");
      assert_eq!((file.channels, file.rate()), (2, 44_100), "{track:?}");
      let mut whole = Measure::default();
      file.for_each(|frame| whole.take(frame));
      let seconds = whole.frames as f32 / 44_100.0;
      assert!((seconds - track.seconds()).abs() < 0.1, "{seconds}");
      let raise = track.raise() * piece.volume();
      assert!(whole.peak * raise < 1.0, "{track:?} is cut off");
      loud.push(whole.loudness() + 20.0 * f64::from(raise).log10());
      if !track.goes_round() {
        continue;
      }
      // Over its seam it has no step that is larger than its own.
      let again = || piece.open().ok();
      let first = again().expect("it opens");
      let reel = MusicReel::new(first, Some(again), FOLD_FRAMES);
      let mut seam = Measure::default();
      let before = whole.frames - 2 * FOLD_FRAMES;
      reel
        .skip(before)
        .take(4 * FOLD_FRAMES)
        .for_each(|frame| seam.take(frame));
      assert_eq!(seam.frames, 4 * FOLD_FRAMES, "it goes on");
      assert!(seam.step <= whole.step, "{} {}", seam.step, whole.step);
      assert!(seam.peak * raise < 1.0);
    }
    let apart = (loud[0] - loud[1]).abs();
    assert!(apart < 1.0, "{loud:?}: {apart} dB lie between them");
    // Her anger is the fight at a level of its own, 1.7 dB above it.
    let (fight, anger) = (MusicTrack::Fight, MusicTrack::Anger);
    let more = 20.0 * (anger.raise() / fight.raise()).log10();
    assert!((1.5..2.0).contains(&more), "{more}");
  }

  #[test]
  fn r647_a_file_that_is_no_track_says_why() {
    let missing = Path::new("no/such/track.ogg");
    match MusicFile::open(missing) {
      Err(AudioError::Clip { path, reason }) => {
        assert_eq!(path, missing);
        assert!(reason.contains("cannot be read"), "{reason}");
      }
      Err(other) => panic!("the wrong error: {other}"),
      Ok(_) => panic!("there is no such file"),
    }
    let table = sound_folder().join("sound_volumes.json");
    assert!(MusicFile::open(&table).is_err(), "a table is no track");
  }
}
