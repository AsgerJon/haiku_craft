//! MusicSource: a track on the audio thread (docs/dragon_design.md, 10.2;
//! architecture R647).
//!
//! It takes the frames of its track out of a `MusicTank` and reads between
//! them, so that the rate of the file and the pitch cost nothing. How it is
//! heard it takes from the atomics of its line again and again, and glides
//! to it, as a `VoiceSource` does. No lock is taken here, no memory is asked
//! for, and nobody is waited for: when the frames run low the track falls
//! silent before the last one is gone, waits for a stock of new ones, and
//! comes back where it was. So a computer that is too slow for a moment
//! makes a gap and no click.
//!
//! It is held by no pause (L6332), unlike the voices.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;
use std::time::Duration;

use rodio::{ChannelCount, SampleRate, Source};

use crate::device_output::{channel_count, sample_rate};
use crate::music_line::{glide, glide_step, MusicLine};
use crate::music_tank::MusicTank;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The time in which a slider that was moved is heard, and in which a track
/// without frames falls silent and comes back, in seconds: 95 percent of the
/// way, as with the voices (APPROX, R647).
const QUICK_SECONDS: f32 = 0.015;

/// The moments between two looks at the atomics, 1.5 ms (APPROX, R647).
const LOOK_EVERY: u32 = 64;

/// The level below which a track counts as silent, 60 dB below the full one
/// (APPROX, R647).
const SILENT: f64 = 1.0e-3;

/// With fewer frames than these in the tank the track falls silent. It takes
/// 35 ms for that, which are 3,100 frames at the highest pitch (APPROX,
/// R647).
const LOW: usize = 4096;

/// The frames that a track waits for at its beginning, and after it has
/// fallen silent for want of them: 0.4 seconds (APPROX, R647).
const READY: usize = 16_384;

/// The seconds in which a trial falls silent when its time is up (APPROX,
/// R647).
const TRIAL_END: f32 = 0.2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One track as the device plays it: a stereo source at `SAMPLE_RATE_HZ`.
pub(crate) struct MusicSource {
  /// The frames of the track.
  tank: Arc<MusicTank>,
  /// What the game says of the track.
  line: Arc<MusicLine>,
  /// What its samples are multiplied by.
  raise: f64,
  /// The moments that are left until it ends by itself, for a trial.
  left: Option<u32>,
  /// The frame before the place where the track is read.
  here: [f32; 2],
  /// The frame behind that place.
  next: [f32; 2],
  /// How far the place lies on the way from the one to the other. From 1 on
  /// the track has to go on to the next frame first.
  at: f64,
  /// How many frames behind the end of the track were read, as silence.
  past: u32,
  /// The frames that go by in one moment at pitch 1.
  pace: f64,
  /// The level of its cue at this moment, and what it glides to.
  level: (f64, f64),
  /// The pitch at this moment, and what it glides to.
  pitch: (f64, f64),
  /// The share of their way that level and pitch go in a moment.
  step: f64,
  /// What volume slider and share give at this moment, and what it glides
  /// to.
  gain: (f64, f64),
  /// 1 while there are frames and 0 while it waits for them, with a glide
  /// between the two.
  flow: f64,
  /// The share of their way that `gain` and `flow` go in a moment.
  quick: f64,
  /// Whether it waits for frames.
  waits: bool,
  /// Whether it is to end.
  ending: bool,
  /// The moments until the atomics are read again.
  look_in: u32,
  /// The right sample of this moment, once the left one is given.
  right: Option<f32>,
  /// Whether it has ended.
  over: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MusicSource {
  /// The track whose frames come through `tank`, times `raise` and as `line`
  /// has it. It rises from silence. A trial ends by itself after `lasts`
  /// moments.
  pub(crate) fn new(
    tank: Arc<MusicTank>,
    line: Arc<MusicLine>,
    raise: f32,
    lasts: Option<u32>,
  ) -> MusicSource {
    let (level, pitch) = (line.level(), line.pitch());
    let (gain, step) = (line.gain(), line.step());
    MusicSource {
      tank,
      line,
      raise: f64::from(raise),
      left: lasts,
      here: [0.0; 2],
      next: [0.0; 2],
      // Both frames are read before the first moment.
      at: 2.0,
      past: 0,
      pace: 1.0,
      level: (0.0, level),
      pitch: (pitch, pitch),
      step,
      gain: (gain, gain),
      flow: 0.0,
      quick: glide_step(QUICK_SECONDS),
      waits: true,
      ending: false,
      look_in: 0,
      right: None,
      over: false,
    }
  }

  /// Reads the atomics, and looks how many frames there are.
  fn look(&mut self) {
    self.level.1 = self.line.level();
    self.pitch.1 = self.line.pitch();
    self.step = self.line.step();
    self.gain.1 = self.line.gain();
    self.ending = self.line.is_ending();
    self.pace = f64::from(self.tank.rate()) / f64::from(SAMPLE_RATE_HZ);
    let ended = self.tank.is_ended();
    let held = self.tank.held();
    if self.waits {
      self.waits = !ended && held < READY;
    } else if !ended && held < LOW {
      self.waits = true;
      self.tank.tell_dry();
    }
  }

  /// The samples of the next moment for both ears, or `None` at the end of
  /// the track and once it was told to end and is silent. While it waits for
  /// frames it gives silence and stays where it is.
  fn play(&mut self) -> Option<[f32; 2]> {
    if self.over {
      return None;
    }
    if self.look_in == 0 {
      self.look();
      self.look_in = LOOK_EVERY;
    }
    self.look_in -= 1;
    glide(&mut self.gain.0, self.gain.1, self.quick);
    let flow = if self.waits { 0.0 } else { 1.0 };
    glide(&mut self.flow, flow, self.quick);
    if self.waits && self.flow < SILENT {
      if self.ending {
        return self.finish();
      }
      return Some([0.0; 2]);
    }
    glide(&mut self.level.0, self.level.1, self.step);
    glide(&mut self.pitch.0, self.pitch.1, self.step);
    let silent = self.ending && self.level.0 < SILENT;
    if silent || !self.go_on() {
      return self.finish();
    }
    self.count_down();
    let loud = self.raise * self.level.0 * self.gain.0 * self.flow;
    let (at, loud) = (self.at as f32, loud as f32);
    let ear = |ear: usize| {
      let (here, next) = (self.here[ear], self.next[ear]);
      (here + (next - here) * at) * loud
    };
    let frame = [ear(0), ear(1)];
    self.at += self.pitch.0 * self.pace;
    Some(frame)
  }

  /// Brings `here` and `next` to the two frames around the place where the
  /// track is read, and returns whether that lies in the track. Behind its
  /// last frame there is silence, and one frame later it is over.
  fn go_on(&mut self) -> bool {
    while self.at >= 1.0 {
      // Asked first: what was put in before the end is in the tank then.
      let ended = self.tank.is_ended();
      let frame = match self.tank.take() {
        Some(frame) => frame,
        None if ended => {
          self.past += 1;
          [0.0; 2]
        }
        None => {
          // It should have fallen silent before. The last frame holds.
          self.at = 1.0;
          return true;
        }
      };
      self.here = self.next;
      self.next = frame;
      self.at -= 1.0;
    }
    self.past < 2
  }

  /// Counts the moments of a trial, and has it end after the last one.
  fn count_down(&mut self) {
    match self.left {
      Some(0) => {
        self.line.end(TRIAL_END);
        self.left = None;
      }
      Some(left) => self.left = Some(left - 1),
      None => {}
    }
  }

  /// Ends the track. The device lets it go, its thread ends, and the game
  /// forgets its line.
  fn finish(&mut self) -> Option<[f32; 2]> {
    self.over = true;
    self.leave();
    None
  }

  /// Tells the thread of the track and the game that nobody plays it.
  fn leave(&self) {
    self.tank.close();
    self.line.finish();
  }
}

impl Drop for MusicSource {
  /// A device that is closed drops its sources before their end.
  fn drop(&mut self) {
    self.leave();
  }
}

impl Iterator for MusicSource {
  type Item = f32;

  /// The left sample of a moment and then its right one.
  fn next(&mut self) -> Option<f32> {
    if let Some(right) = self.right.take() {
      return Some(right);
    }
    let [left, right] = self.play()?;
    self.right = Some(right);
    Some(left)
  }
}

impl Source for MusicSource {
  /// `None`: channels and rate stay the same up to the end.
  fn current_span_len(&self) -> Option<usize> {
    None
  }

  fn channels(&self) -> ChannelCount {
    channel_count()
  }

  fn sample_rate(&self) -> SampleRate {
    sample_rate()
  }

  /// `None`: a track may go round, and may be ended.
  fn total_duration(&self) -> Option<Duration> {
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::music_cue::MusicCue;
  use crate::music_track::MusicTrack;

  /// The moments of a second.
  const SECOND: usize = SAMPLE_RATE_HZ as usize;

  /// A cue at `level` and `pitch`.
  fn cue(level: f32, pitch: f32) -> MusicCue {
    MusicCue {
      track: MusicTrack::Fight,
      level,
      pitch,
    }
  }

  /// A tank that holds `count` frames of the levels 0.5 and -0.25.
  fn tank(count: usize) -> Arc<MusicTank> {
    let tank = MusicTank::new(MusicTank::FRAMES);
    assert_eq!(tank.put(&vec![[0.5, -0.25]; count]), count);
    Arc::new(tank)
  }

  /// A source that plays `tank` as `cue` has it, from its first moment on.
  fn source(
    tank: &Arc<MusicTank>,
    cue: MusicCue,
  ) -> (MusicSource, Arc<MusicLine>) {
    let line = Arc::new(MusicLine::new(cue, 0.0, 1.0));
    let own = (Arc::clone(tank), Arc::clone(&line));
    (MusicSource::new(own.0, own.1, 1.0, None), line)
  }

  /// The next `moments` moments of `source`, each with both its samples.
  fn listen(source: &mut MusicSource, moments: usize) -> Vec<(f32, f32)> {
    let mut heard = Vec::with_capacity(moments);
    for _ in 0..moments {
      let left = source.next().expect("it plays on");
      let right = source.next().expect("a left sample has a right one");
      heard.push((left, right));
    }
    heard
  }

  /// Whether `a` and `b` cannot be told apart.
  fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 2e-3
  }

  #[test]
  fn r647_the_device_gets_two_channels_at_its_rate() {
    let tank = tank(10);
    tank.end();
    let (source, line) = source(&tank, cue(1.0, 1.0));
    assert_eq!(source.channels().get(), 2);
    assert_eq!(source.sample_rate().get(), SAMPLE_RATE_HZ);
    assert_eq!(source.current_span_len(), None);
    assert_eq!(source.total_duration(), None);
    assert!(!line.is_over() && !tank.is_closed());
    drop(source);
    assert!(line.is_over() && tank.is_closed(), "both are told");
  }

  #[test]
  fn r647_a_track_is_read_at_its_pitch_and_rate_up_to_its_end() {
    let frames = SECOND / 2;
    for (pitch, rate, wanted) in [
      (1.0, SAMPLE_RATE_HZ, frames),
      (2.0, SAMPLE_RATE_HZ, frames / 2),
      (0.5, SAMPLE_RATE_HZ, frames * 2),
      (1.0, SAMPLE_RATE_HZ / 2, frames * 2),
    ] {
      let tank = tank(frames);
      tank.set_rate(rate);
      tank.end();
      let (mut source, line) = source(&tank, cue(1.0, pitch));
      let all: Vec<f32> = source.by_ref().collect();
      assert_eq!(all.len(), 2 * wanted, "{pitch} {rate}");
      let left = wanted / 2 * 2;
      let middle = (all[left], all[left + 1]);
      assert!(near(middle.0, 0.5) && near(middle.1, -0.25), "{middle:?}");
      assert!(line.is_over() && tank.is_closed());
      assert_eq!(source.next(), None, "the end stays the end");
    }
  }

  #[test]
  fn r647_what_is_read_is_the_track_in_its_order() {
    // A ramp shows every frame that is lost or read twice.
    let count = 20_000;
    let ramp: Vec<[f32; 2]> =
      (0..count).map(|at| [at as f32 / 20_000.0, 0.0]).collect();
    let tank = Arc::new(MusicTank::new(MusicTank::FRAMES));
    tank.put(&ramp);
    tank.end();
    let (mut source, _line) = source(&tank, cue(1.0, 1.5));
    let heard = listen(&mut source, 13_000);
    // It rises from silence in the first moments.
    for (at, (left, _)) in heard.iter().enumerate().skip(4_000) {
      let wanted = at as f32 * 1.5 / 20_000.0;
      assert!((left - wanted).abs() < 1e-4, "{at}: {left}");
    }
  }

  #[test]
  fn r647_level_and_pitch_glide_within_the_time_that_they_are_given() {
    let tank = tank(MusicTank::FRAMES);
    let line = Arc::new(MusicLine::new(cue(1.0, 1.0), 0.5, 1.0));
    let own = (Arc::clone(&tank), Arc::clone(&line));
    let mut source = MusicSource::new(own.0, own.1, 1.0, None);
    let heard = listen(&mut source, SECOND / 2);
    let end = heard[heard.len() - 1].0;
    assert!(near(end, 0.95 * 0.5), "it rises from silence: {end}");
    line.turn_to(cue(0.2, 1.0), 0.1);
    let heard = listen(&mut source, SECOND / 10);
    let end = heard[heard.len() - 1].0;
    assert!((end - 0.12).abs() < 0.01, "and falls: {end}");
    line.turn_to(cue(0.2, 2.0), 0.0);
    let before = tank.held();
    listen(&mut source, 5_000);
    let read = before - tank.held();
    assert!((9_900..=10_000).contains(&read), "twice as fast: {read}");
  }

  #[test]
  fn r647_a_slider_is_heard_at_once_and_however_slow_the_fade_is() {
    let tank = tank(MusicTank::FRAMES);
    let (mut source, line) = source(&tank, cue(1.0, 1.0));
    listen(&mut source, 5_000);
    line.turn_to(cue(1.0, 1.0), 4.0);
    line.set_gain(0.5);
    let heard = listen(&mut source, 5_000);
    let end = heard[heard.len() - 1];
    assert!(near(end.0, 0.25) && near(end.1, -0.125), "{end:?}");
    line.set_gain(0.0);
    let heard = listen(&mut source, 5_000);
    assert!(near(heard[heard.len() - 1].0, 0.0));
    assert!(!line.is_over(), "it plays on unheard");
  }

  #[test]
  fn r647_a_track_that_is_ended_fades_and_is_gone() {
    let tank = tank(MusicTank::FRAMES);
    let (mut source, line) = source(&tank, cue(1.0, 1.0));
    listen(&mut source, 5_000);
    line.end(0.1);
    let last: Vec<f32> = source.by_ref().step_by(2).collect();
    assert!(last.len() < SECOND / 4, "{} moments", last.len());
    assert!(near(last[SECOND / 10], 0.05 * 0.5), "{}", last[SECOND / 10]);
    assert!(near(last[last.len() - 1], 0.0), "without a click");
    assert!(line.is_over() && tank.is_closed());
  }

  #[test]
  fn r647_a_tank_that_runs_dry_gives_silence_and_a_glide_back() {
    let tank = tank(READY + 1_000);
    let (mut source, line) = source(&tank, cue(1.0, 1.0));
    let dry = listen(&mut source, READY + 5_000);
    assert!(tank.ran_dry(), "it says so");
    let held = tank.held();
    assert!(held > 0 && held < LOW, "it stops before the last frame");
    assert_eq!(dry[dry.len() - 1], (0.0, 0.0));
    tank.put(&vec![[0.5, -0.25]; READY - held - 1]);
    let still = listen(&mut source, 1_000);
    assert!(still.iter().all(|pair| *pair == (0.0, 0.0)), "not yet");
    tank.put(&vec![[0.5, -0.25]; 20_000]);
    let back = listen(&mut source, 5_000);
    assert!(near(back[back.len() - 1].0, 0.5));
    let mut last = (0.0, 0.0);
    for pair in dry.iter().chain(&still).chain(&back) {
      let step = (pair.0 - last.0).abs();
      assert!(step < 0.005, "a jump of {step}");
      last = *pair;
    }
    assert!(!line.is_over());
  }

  #[test]
  fn r647_a_track_waits_for_its_first_frames_and_may_end_before_them() {
    let tank = tank(0);
    let (mut source, line) = source(&tank, cue(1.0, 1.0));
    let heard = listen(&mut source, 1_000);
    assert!(heard.iter().all(|pair| *pair == (0.0, 0.0)));
    assert!(!tank.ran_dry(), "it has not begun");
    line.end(1.0);
    assert!(source.count() <= 2 * LOOK_EVERY as usize, "nothing to fade");
    // One whose file is missing has no frame at all.
    let empty = tank_without_a_frame();
    let (mut source, line) = self::source(&empty, cue(1.0, 1.0));
    assert_eq!(source.next(), None);
    assert!(line.is_over());
  }

  /// The tank of a track whose file did not open.
  fn tank_without_a_frame() -> Arc<MusicTank> {
    let empty = tank(0);
    empty.end();
    empty
  }

  #[test]
  fn r647_a_trial_ends_by_itself_when_its_time_is_up() {
    let tank = tank(MusicTank::FRAMES);
    let line = Arc::new(MusicLine::new(cue(1.0, 1.0), 0.0, 1.0));
    let own = (Arc::clone(&tank), Arc::clone(&line));
    let lasts = Some(SAMPLE_RATE_HZ / 2);
    let source = MusicSource::new(own.0, own.1, 1.0, lasts);
    let moments = source.count() / 2;
    assert!(moments > SECOND / 2 && moments < SECOND + 200, "{moments}");
    assert!(line.is_over());
  }
}
