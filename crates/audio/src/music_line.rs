//! MusicLine: what the game and the audio thread tell each other about a
//! track that plays, and how a value glides (docs/dragon_design.md, 10.2;
//! architecture R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::music_cue::MusicCue;
use crate::voice_line::{bits, put, take};
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What is left of the way to go once a glide has taken its time: it has
/// done 95 percent then (docs/dragon_design.md, 14.6).
const LEFT: f64 = 0.05;

/// How near to its goal a value takes it, so that no value creeps on for
/// ever.
const NEAR: f64 = 1.0e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the game and the audio thread tell each other about one track that
/// plays. The game writes how it is to be heard, how fast it comes to that,
/// and whether it is to end; the thread writes that it is over.
///
/// Every value is an atomic of its own, as in a `VoiceLine`, and for the
/// same reason: who reads some new and some old ones has them all 1.5 ms
/// later.
#[derive(Debug)]
pub(crate) struct MusicLine {
  /// The bits of `MusicCue::level`.
  level: AtomicU32,
  /// The bits of `MusicCue::pitch`.
  pitch: AtomicU32,
  /// The bits of the seconds in which level and pitch go 95 percent of
  /// their way.
  fade: AtomicU32,
  /// The bits of the level that the volume slider and the share of all
  /// sounds give. It has its own quick glide, so a slider is heard at once.
  gain: AtomicU32,
  /// Whether the track is to fall silent and end.
  ending: AtomicBool,
  /// Whether it has ended.
  over: AtomicBool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicLine {
  /// The line of a track that begins as `cue` has it, rises to its level
  /// within `fade` seconds, and is heard at `gain`.
  pub(crate) fn new(cue: MusicCue, fade: f32, gain: f32) -> MusicLine {
    MusicLine {
      level: bits(cue.level),
      pitch: bits(cue.pitch),
      fade: bits(fade),
      gain: bits(gain),
      ending: AtomicBool::new(false),
      over: AtomicBool::new(false),
    }
  }

  /// Has the track glide to the level and the pitch of `cue` within `fade`
  /// seconds.
  pub(crate) fn turn_to(&self, cue: MusicCue, fade: f32) {
    put(&self.fade, fade);
    put(&self.level, cue.level);
    put(&self.pitch, cue.pitch);
  }

  /// Sets what volume slider and share give.
  pub(crate) fn set_gain(&self, gain: f32) {
    put(&self.gain, gain);
  }

  /// Has the track fall silent within `fade` seconds, and end.
  pub(crate) fn end(&self, fade: f32) {
    put(&self.fade, fade);
    put(&self.level, 0.0);
    self.ending.store(true, Ordering::Relaxed);
  }

  /// The level that the track is to have, from 0 to 1.
  pub(crate) fn level(&self) -> f64 {
    f64::from(take(&self.level))
  }

  /// The pitch that it is to have.
  pub(crate) fn pitch(&self) -> f64 {
    f64::from(take(&self.pitch))
  }

  /// The share of the way to them that it goes in one moment.
  pub(crate) fn step(&self) -> f64 {
    glide_step(take(&self.fade))
  }

  /// What volume slider and share give.
  pub(crate) fn gain(&self) -> f64 {
    f64::from(take(&self.gain))
  }

  /// Whether the track is to end.
  pub(crate) fn is_ending(&self) -> bool {
    self.ending.load(Ordering::Relaxed)
  }

  /// Tells that the track has ended.
  pub(crate) fn finish(&self) {
    self.over.store(true, Ordering::Relaxed);
  }

  /// Whether the track has ended.
  pub(crate) fn is_over(&self) -> bool {
    self.over.load(Ordering::Relaxed)
  }
}

/// The share of the way to go that a value goes in each moment of
/// `SAMPLE_RATE_HZ`, to have done 95 percent of it after `fade` seconds. A
/// fade of 0 is no glide but a cut.
pub(crate) fn glide_step(fade: f32) -> f64 {
  let moments = f64::from(fade) * f64::from(SAMPLE_RATE_HZ);
  if moments > 0.0 {
    1.0 - LEFT.powf(1.0 / moments)
  } else {
    1.0
  }
}

/// Brings `value` the share `step` of the way nearer to `goal`.
pub(crate) fn glide(value: &mut f64, goal: f64, step: f64) {
  let way = goal - *value;
  if way.abs() < NEAR {
    *value = goal;
  } else {
    *value += way * step;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::music_track::MusicTrack;

  #[test]
  fn r647_95_percent_of_a_glide_are_done_after_its_time() {
    // The shortest and the longest fade of the score, up and down.
    for (fade, from, to) in [(0.1, 1.0, 0.0), (4.0, 0.35, 1.0)] {
      let step = glide_step(fade);
      let mut value: f64 = from;
      let moments = (fade * SAMPLE_RATE_HZ as f32) as u32;
      for _ in 0..moments {
        glide(&mut value, to, step);
      }
      let done = (value - from) / (to - from);
      assert!((done - 0.95).abs() < 1e-3, "{fade}: {done}");
      for _ in 0..5 * moments {
        glide(&mut value, to, step);
      }
      assert_eq!(value, to, "it arrives");
    }
    let mut value = 0.25;
    glide(&mut value, 0.75, glide_step(0.0));
    assert_eq!(value, 0.75, "a cut");
  }

  #[test]
  fn r647_a_line_gives_what_was_written_last() {
    let cue = MusicCue::of(MusicTrack::Anger);
    let line = MusicLine::new(cue, 1.0, 0.5);
    assert_eq!((line.level(), line.gain()), (1.0, 0.5));
    assert_eq!(line.pitch(), f64::from(1.122_f32));
    assert_eq!(line.step(), glide_step(1.0));
    let low = MusicCue {
      level: 0.25,
      pitch: 1.5,
      ..cue
    };
    line.turn_to(low, 2.0);
    line.set_gain(0.75);
    assert_eq!((line.level(), line.pitch()), (0.25, 1.5));
    assert_eq!((line.step(), line.gain()), (glide_step(2.0), 0.75));
    assert!(!line.is_ending() && !line.is_over());
    line.end(0.5);
    assert_eq!((line.level(), line.step()), (0.0, glide_step(0.5)));
    assert_eq!(line.pitch(), 1.5, "it keeps its pitch to the end");
    assert!(line.is_ending() && !line.is_over());
    line.finish();
    assert!(line.is_over());
  }
}
