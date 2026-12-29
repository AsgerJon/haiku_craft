//! MusicDesk: the music that plays, as the game holds it
//! (docs/dragon_design.md, 10.2 and 14.6; architecture R647).
//!
//! The game says in every tick what is to be heard, a `MusicCue` or nothing,
//! and the desk does something only when that is not what it said last. The
//! same track goes on and glides. Another one begins at once, and the one
//! before it fades beside it.
//!
//! No device is needed here: the desk hands out the sources that begin, and
//! `DeviceOutput` gives them to the mixer.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use crate::music_cue::MusicCue;
use crate::music_feed::MusicFeed;
use crate::music_line::MusicLine;
use crate::music_piece::MusicPiece;
use crate::music_source::MusicSource;
use crate::music_tank::MusicTank;
use crate::music_track::MusicTrack;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The track that the volume slider of the music is tried with (APPROX,
/// R647).
const TRIAL_TRACK: MusicTrack = MusicTrack::Fight;

/// The moments that a trial lasts before it fades: four seconds (APPROX,
/// R647).
const TRIAL_MOMENTS: u32 = 4 * SAMPLE_RATE_HZ;

/// The seconds in which a trial rises, and in which one falls silent that
/// gives way to another sound (APPROX, R647).
const TRIAL_FADE: f32 = 0.1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The music that plays, as the game holds it.
pub(crate) struct MusicDesk {
  /// Where each track comes from, by `MusicTrack::index`, or `None` for one
  /// whose file is not in the folder.
  pieces: [Option<MusicPiece>; MusicTrack::COUNT],
  /// What the game asked for last.
  cue: Option<MusicCue>,
  /// The line of the track of `cue`. It stays when the track has come to its
  /// end, and there is none for a track without a file.
  now: Option<Arc<MusicLine>>,
  /// The lines of the tracks before it that still fade.
  fading: Vec<Arc<MusicLine>>,
  /// The line of the trial of the volume slider that was begun last.
  trial: Option<Arc<MusicLine>>,
  /// The level that the volume slider of the music gives.
  slider: f32,
  /// The share of its loudness that every sound has.
  share: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicDesk {
  /// A desk at which nothing plays yet, with the piece of each track. Every
  /// track is at its full loudness.
  pub(crate) fn new(
    pieces: [Option<MusicPiece>; MusicTrack::COUNT],
  ) -> MusicDesk {
    MusicDesk {
      pieces,
      cue: None,
      now: None,
      fading: Vec::new(),
      trial: None,
      slider: 1.0,
      share: 1.0,
    }
  }

  /// Has `cue` play, or nothing, from now on (see `Audio::set_music`), and
  /// returns the source of a track that begins.
  ///
  /// # Panics
  ///
  /// When a number of `cue` is not finite, or `fade` is not.
  pub(crate) fn set(
    &mut self,
    cue: Option<MusicCue>,
    fade: f32,
  ) -> Option<MusicSource> {
    assert!(fade.is_finite(), "music with a fade of {fade} seconds");
    let cue = cue.map(MusicCue::held);
    if cue == self.cue {
      return None;
    }
    let before = std::mem::replace(&mut self.cue, cue);
    let Some(cue) = cue else {
      self.fade_out(fade);
      return None;
    };
    if before.is_some_and(|before| before.track == cue.track) {
      // One that has come to its end hears nothing of it.
      if let Some(line) = &self.now {
        line.turn_to(cue, fade);
      }
      return None;
    }
    self.fade_out(fade);
    self.end_trial();
    let gain = self.slider * self.share;
    let (line, source) = self.begin(cue, fade, gain, None)?;
    self.now = Some(line);
    Some(source)
  }

  /// Sets the level that the volume slider of the music gives, and the share
  /// of its loudness that every sound has. What plays goes by them at once,
  /// and a trial by the slider alone, as those of the other groups.
  pub(crate) fn set_levels(&mut self, slider: f32, share: f32) {
    self.slider = slider;
    self.share = share;
    for line in self.now.iter().chain(&self.fading) {
      line.set_gain(slider * share);
    }
    if let Some(line) = &self.trial {
      line.set_gain(slider);
    }
  }

  /// Lets go of the lines of the tracks that have faded.
  pub(crate) fn follow(&mut self) {
    self.fading.retain(|line| !line.is_over());
  }

  /// Begins the trial of the volume slider, and returns its source. There is
  /// none while music plays, which is a trial itself, none when the slider
  /// is at 0 (L6259), and none without a file.
  pub(crate) fn try_out(&mut self) -> Option<MusicSource> {
    self.end_trial();
    if self.is_heard() || self.slider <= 0.0 {
      return None;
    }
    let cue = MusicCue::of(TRIAL_TRACK);
    let lasts = Some(TRIAL_MOMENTS);
    let begun = self.begin(cue, TRIAL_FADE, self.slider, lasts)?;
    self.trial = Some(begun.0);
    Some(begun.1)
  }

  /// Ends the trial of the volume slider, if one plays.
  pub(crate) fn end_trial(&mut self) {
    if let Some(line) = self.trial.take() {
      line.end(TRIAL_FADE);
    }
  }

  /// Whether the track of the cue plays and is not turned down to nothing.
  fn is_heard(&self) -> bool {
    let playing = self.now.as_ref().is_some_and(|line| !line.is_over());
    playing && self.cue.is_some_and(|cue| cue.level > 0.0)
  }

  /// Has the track that plays fall silent within `fade` seconds, and end.
  fn fade_out(&mut self, fade: f32) {
    self.follow();
    if let Some(line) = self.now.take() {
      line.end(fade);
      self.fading.push(line);
    }
  }

  /// Begins the track of `cue`, which is heard at `gain`: a thread that
  /// decodes it, the line to it, and its source. A trial lasts `lasts`
  /// moments. `None` for a track without a file.
  fn begin(
    &self,
    cue: MusicCue,
    fade: f32,
    gain: f32,
    lasts: Option<u32>,
  ) -> Option<(Arc<MusicLine>, MusicSource)> {
    let track = cue.track;
    let piece = self.pieces[track.index()].as_ref()?;
    let tank = Arc::new(MusicTank::new(MusicTank::FRAMES));
    MusicFeed::start(piece, track.goes_round(), &tank);
    let line = Arc::new(MusicLine::new(cue, fade, gain));
    let raise = track.raise() * piece.volume();
    let source = MusicSource::new(tank, Arc::clone(&line), raise, lasts);
    Some((line, source))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use super::*;
  use crate::music_line::glide_step;
  use crate::sound_clip::SoundClip;

  /// A desk whose files are not there, so that its threads end at once. What
  /// the desk itself does is the same.
  fn desk() -> MusicDesk {
    MusicDesk::new(MusicTrack::ALL.map(|track| {
      let name = format!("no/such/{track:?}.ogg");
      Some(MusicPiece::Listed(SoundClip {
        path: PathBuf::from(name),
        volume: 1.0,
        attenuation: 16.0,
      }))
    }))
  }

  /// The line of the track that plays.
  fn line(desk: &MusicDesk) -> Arc<MusicLine> {
    Arc::clone(desk.now.as_ref().expect("a track plays"))
  }

  /// The fight at its full loudness.
  const FIGHT: MusicCue = MusicCue {
    track: MusicTrack::Fight,
    level: 1.0,
    pitch: 1.0,
  };

  #[test]
  fn r647_a_cue_that_comes_again_starts_nothing() {
    let mut desk = desk();
    assert!(desk.set(None, 1.0).is_none(), "there was nothing before");
    let source = desk.set(Some(FIGHT), 1.5);
    assert!(source.is_some());
    let fight = line(&desk);
    for _ in 0..100 {
      // Not even another fade changes a track that is as it should be.
      assert!(desk.set(Some(FIGHT), 4.0).is_none());
      desk.follow();
    }
    assert!(Arc::ptr_eq(&fight, &line(&desk)));
    assert_eq!(fight.step(), glide_step(1.5));
    assert!(!fight.is_ending());
  }

  #[test]
  fn r647_the_same_track_glides_and_another_one_takes_its_place() {
    let mut desk = desk();
    let _fight = desk.set(Some(FIGHT), 1.5);
    let fight = line(&desk);
    let low = MusicCue {
      level: 0.5,
      pitch: 1.25,
      ..FIGHT
    };
    assert!(desk.set(Some(low), 2.0).is_none(), "it goes on");
    assert_eq!((fight.level(), fight.pitch()), (0.5, 1.25));
    assert_eq!(fight.step(), glide_step(2.0));
    let anger = MusicCue::of(MusicTrack::Anger);
    let started = desk.set(Some(anger), 1.0);
    assert!(started.is_some(), "one from the same file is another track");
    assert!(fight.is_ending() && !line(&desk).is_ending());
    assert_eq!(fight.step(), glide_step(1.0));
    assert_eq!(desk.fading.len(), 1);
    // The silence takes that one too.
    let anger = line(&desk);
    assert!(desk.set(None, 0.1).is_none());
    assert!(anger.is_ending() && desk.now.is_none());
    fight.finish();
    desk.follow();
    assert_eq!(desk.fading.len(), 1, "the one that is over is let go");
    // After it a track begins anew.
    assert!(desk.set(Some(FIGHT), 1.0).is_some());
  }

  #[test]
  fn r647_a_track_that_has_come_to_its_end_is_not_begun_again() {
    let mut desk = desk();
    let fall = MusicCue::of(MusicTrack::Fall);
    // The end of a source is told to its line.
    drop(desk.set(Some(fall), 2.0).expect("it begins"));
    assert!(line(&desk).is_over());
    let low = MusicCue {
      level: 0.35,
      ..fall
    };
    for cue in [fall, low, fall] {
      assert!(desk.set(Some(cue), 2.0).is_none());
      desk.follow();
    }
    assert!(desk.set(Some(FIGHT), 1.0).is_some(), "another one is");
    assert!(desk.set(None, 1.0).is_none());
    assert!(desk.set(Some(fall), 2.0).is_some(), "and it is, after a rest");
  }

  #[test]
  fn r647_a_track_without_a_file_is_silent() {
    let mut desk = MusicDesk::new([None, None, None]);
    for track in MusicTrack::ALL {
      assert!(desk.set(Some(MusicCue::of(track)), 1.0).is_none());
      assert!(desk.now.is_none());
    }
    assert!(desk.set(None, 1.0).is_none() && desk.try_out().is_none());
  }

  #[test]
  fn r647_slider_and_share_reach_what_plays_and_what_fades() {
    let mut desk = desk();
    let _fight = desk.set(Some(FIGHT), 1.0);
    let fight = line(&desk);
    let _fall = desk.set(Some(MusicCue::of(MusicTrack::Fall)), 1.0);
    desk.set_levels(0.5, 0.5);
    assert_eq!((fight.gain(), line(&desk).gain()), (0.25, 0.25));
    // One that begins later has them from its beginning.
    let _again = desk.set(Some(FIGHT), 1.0);
    assert_eq!(line(&desk).gain(), 0.25);
  }

  #[test]
  fn r647_a_trial_is_heard_only_while_no_music_is() {
    let mut desk = desk();
    let first = desk.try_out().expect("nothing plays");
    let trial = Arc::clone(desk.trial.as_ref().expect("it plays"));
    // It goes by its slider, and not by the share of all sounds.
    desk.set_levels(0.5, 0.0);
    assert_eq!(trial.gain(), 0.5);
    let second = desk.try_out().expect("one after the other");
    assert!(trial.is_ending(), "the first gives way");
    let trial = Arc::clone(desk.trial.as_ref().expect("it plays"));
    desk.set_levels(0.0, 1.0);
    assert!(desk.try_out().is_none(), "off is silent");
    assert!(trial.is_ending());
    drop((first, second));
    // Music ends a trial, and while it plays there is none.
    desk.set_levels(1.0, 1.0);
    let _third = desk.try_out().expect("nothing plays");
    let trial = Arc::clone(desk.trial.as_ref().expect("it plays"));
    let fight = desk.set(Some(FIGHT), 1.0).expect("it begins");
    assert!(trial.is_ending());
    assert!(desk.try_out().is_none());
    // Music that is turned down to nothing, and one that is over, are none.
    let still = MusicCue {
      level: 0.0,
      ..FIGHT
    };
    assert!(desk.set(Some(still), 1.0).is_none());
    assert!(desk.try_out().is_some());
    assert!(desk.set(Some(FIGHT), 1.0).is_none());
    drop(fight);
    assert!(desk.try_out().is_some());
  }
}
