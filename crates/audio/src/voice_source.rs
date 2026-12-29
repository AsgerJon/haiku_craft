//! VoiceSource: one voice on the audio thread (architecture R608).
//!
//! It reads its clip itself, at its pitch and for each ear by itself, and
//! gives the device a left and a right sample in turn. How it is heard it
//! takes from the atomics of its line again and again while it plays, and it
//! glides to a new value, so a sound follows its source and the look of the
//! player and nothing clicks. No lock is taken here and no memory is asked
//! for, and the samples of the clip are shared and not copied.
//!
//! WHAT A VOICE COSTS, by estimate and not measured: some 40 additions and
//! multiplications for each of 44,100 moments a second, 25 to 40 ns, which
//! is 0.1 to 0.2 percent of a core. The device layer mixes it in, and makes
//! another rate of it where the device wants one, for about as much again.
//! 32 voices are some 5 to 10 percent of a core.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;
use std::time::Duration;

use rodio::{ChannelCount, SampleRate, Source};

use crate::device_output::{channel_count, sample_rate};
use crate::heard::Heard;
use crate::step_pack::interpolate;
use crate::voice_desk::VoiceDesk;
use crate::voice_line::VoiceLine;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest playback pitch of a sound (L6259).
pub(crate) const PITCH_MIN: f64 = 0.5;

/// The highest playback pitch of a sound (L6259).
pub(crate) const PITCH_MAX: f64 = 2.0;

/// The time in which a voice goes 63 percent of the way to what it is to
/// be, in seconds: it has gone 95 percent after 15 ms and 98 after 20
/// (APPROX, own value, R608).
const GLIDE_SECONDS: f32 = 0.005;

/// The share of the way to go that a voice goes in one sample.
const GLIDE: f32 = 1.0 / (GLIDE_SECONDS * SAMPLE_RATE_HZ as f32);

/// How near to its goal a value takes it, so that no value creeps on for
/// ever.
const NEAR: f32 = 1.0e-5;

/// The moments between two looks at the atomics, 1.5 ms (APPROX, R608).
const LOOK_EVERY: u32 = 64;

/// The level below which a voice that is held or to end counts as silent,
/// 60 dB below the full one (APPROX, R608).
const SILENT: f32 = 1.0e-3;

/// Below this a low pass is empty. The numbers near 0 are slow to work with.
const TINY: f32 = 1.0e-15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One voice as the device plays it: a stereo source at `SAMPLE_RATE_HZ`.
pub(crate) struct VoiceSource {
  /// The clip, mono at `SAMPLE_RATE_HZ`.
  samples: Arc<[f32]>,
  /// How many samples of the clip go by in one moment: the pitch.
  rate: f64,
  /// The moments that have been played.
  moment: u64,
  /// What the game says of this voice.
  line: Arc<VoiceLine>,
  /// What the game says of all voices.
  desk: Arc<VoiceDesk>,
  /// How it is heard at this moment.
  now: Heard,
  /// What `now` glides to.
  goal: Heard,
  /// The moments until the atomics are read again.
  look_in: u32,
  /// Whether it is to fall silent, to wait or to end.
  hushed: bool,
  /// The low pass of the left and of the right ear.
  passed: [f32; 2],
  /// The right sample of this moment, once the left one is given.
  right: Option<f32>,
  /// Whether it has ended.
  over: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VoiceSource {
  /// The voice that plays `samples` at `pitch`, held to 0.5 to 2.0 (L6259),
  /// as `line` and `desk` have it. It begins at its level, without a glide.
  ///
  /// # Panics
  ///
  /// When `pitch` is not finite.
  pub(crate) fn new(
    samples: Arc<[f32]>,
    pitch: f32,
    line: Arc<VoiceLine>,
    desk: Arc<VoiceDesk>,
  ) -> VoiceSource {
    assert!(pitch.is_finite(), "pitch is {pitch}");
    let now = line.heard().scaled(desk.share());
    VoiceSource {
      samples,
      rate: f64::from(pitch).clamp(PITCH_MIN, PITCH_MAX),
      moment: 0,
      line,
      desk,
      now,
      goal: now,
      look_in: 0,
      hushed: false,
      passed: [0.0; 2],
      right: None,
      over: false,
    }
  }

  /// Reads the atomics.
  fn look(&mut self) {
    self.hushed = self.desk.is_held() || self.line.is_ending();
    let share = if self.hushed { 0.0 } else { self.desk.share() };
    self.goal = self.line.heard().scaled(share);
  }

  /// The samples of the next moment for both ears, or `None` at the end of
  /// the clip and once the voice was told to end. A held voice gives silence
  /// and stays where it is.
  fn play(&mut self) -> Option<(f32, f32)> {
    if self.over {
      return None;
    }
    if self.look_in == 0 {
      self.look();
      self.look_in = LOOK_EVERY;
    }
    self.look_in -= 1;
    glide(&mut self.now.gains.left, self.goal.gains.left);
    glide(&mut self.now.gains.right, self.goal.gains.right);
    glide(&mut self.now.left_lag, self.goal.left_lag);
    glide(&mut self.now.clear, self.goal.clear);
    if self.hushed && self.now.loudness() < SILENT {
      if self.line.is_ending() {
        return self.finish();
      }
      return Some((0.0, 0.0));
    }
    let lag = f64::from(self.now.left_lag);
    let (left_lag, right_lag) = (lag.max(0.0), (-lag).max(0.0));
    // The ear that hears it later is the last one to have heard all of it.
    let late = self.moment as f64 - left_lag.max(right_lag);
    if late * self.rate >= self.samples.len() as f64 {
      return self.finish();
    }
    let left = self.heard_at(0, left_lag) * self.now.gains.left;
    let right = self.heard_at(1, right_lag) * self.now.gains.right;
    self.moment += 1;
    Some((left, right))
  }

  /// Ends the voice. The device lets it go, and the game its handle.
  fn finish(&mut self) -> Option<(f32, f32)> {
    self.over = true;
    self.line.finish();
    None
  }

  /// What the ear `ear`, 0 for the left one, hears of the clip `lag`
  /// moments late: before it has reached him nothing, and all of it as
  /// clear as `now` has it.
  fn heard_at(&mut self, ear: usize, lag: f64) -> f32 {
    let at = (self.moment as f64 - lag) * self.rate;
    let sample = if at < 0.0 {
      0.0
    } else {
      interpolate(&self.samples, at)
    };
    let before = self.passed[ear];
    let passed = before + (sample - before) * self.now.clear;
    self.passed[ear] = if passed.abs() < TINY { 0.0 } else { passed };
    self.passed[ear]
  }
}

impl Iterator for VoiceSource {
  type Item = f32;

  /// The left sample of a moment and then its right one.
  fn next(&mut self) -> Option<f32> {
    if let Some(right) = self.right.take() {
      return Some(right);
    }
    let (left, right) = self.play()?;
    self.right = Some(right);
    Some(left)
  }
}

impl Source for VoiceSource {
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

  /// `None`: a voice may be held, and may be ended.
  fn total_duration(&self) -> Option<Duration> {
    None
  }
}

/// Brings `value` one sample nearer to `goal`.
fn glide(value: &mut f32, goal: f32) {
  let way = goal - *value;
  if way.abs() < NEAR {
    *value = goal;
  } else {
    *value += way * GLIDE;
  }
}

/// What one ear hears of `clip` at `pitch` from a source that is right at it
/// and full loud: the clip itself, read at that pitch.
#[cfg(test)]
pub(crate) fn one_ear(clip: &[f32], pitch: f32) -> Vec<f32> {
  use crate::gains::Gains;

  let line = VoiceLine::new(Heard {
    gains: Gains {
      left: 1.0,
      right: 0.0,
    },
    left_lag: 0.0,
    clear: 1.0,
  });
  let desk = Arc::new(VoiceDesk::new());
  let samples: Arc<[f32]> = Arc::from(clip);
  VoiceSource::new(samples, pitch, Arc::new(line), desk)
    .step_by(2)
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gains::Gains;

  /// A sound at the levels `left` and `right`, clear and in both ears at
  /// once.
  fn at(left: f32, right: f32) -> Heard {
    Heard {
      gains: Gains { left, right },
      left_lag: 0.0,
      clear: 1.0,
    }
  }

  /// A voice that plays `clip`, heard as `heard`, with the ends that the
  /// game holds.
  fn voice(
    clip: Vec<f32>,
    heard: Heard,
  ) -> (VoiceSource, Arc<VoiceLine>, Arc<VoiceDesk>) {
    let line = Arc::new(VoiceLine::new(heard));
    let desk = Arc::new(VoiceDesk::new());
    let (own, all) = (Arc::clone(&line), Arc::clone(&desk));
    (VoiceSource::new(Arc::from(clip), 1.0, own, all), line, desk)
  }

  /// The next `ms` milliseconds of `source`, each moment with its left and
  /// its right sample.
  fn listen(source: &mut VoiceSource, ms: u32) -> Vec<(f32, f32)> {
    let moments = ms * SAMPLE_RATE_HZ / 1000;
    let mut heard = Vec::new();
    for _ in 0..moments {
      let left = source.next().expect("it plays on");
      let right = source.next().expect("a left sample has a right one");
      heard.push((left, right));
    }
    heard
  }

  #[test]
  fn r608_each_ear_takes_its_own_level_and_the_clip_plays_once() {
    let (mut source, line, _desk) = voice(vec![0.5, -0.25], at(1.0, 0.5));
    let all: Vec<f32> = source.by_ref().collect();
    assert_eq!(all, [0.5, 0.25, -0.25, -0.125]);
    assert!(line.is_over());
    for _ in 0..5 {
      assert_eq!(source.next(), None, "the end stays the end");
    }
  }

  #[test]
  fn r608_the_device_gets_two_channels_at_the_rate_of_the_clips() {
    let (source, _line, _desk) = voice(vec![0.0; 4], at(1.0, 1.0));
    assert_eq!(source.channels().get(), 2);
    assert_eq!(source.sample_rate().get(), SAMPLE_RATE_HZ);
    assert_eq!(source.current_span_len(), None);
    assert_eq!(source.total_duration(), None);
    assert_eq!(source.count(), 8);
  }

  #[test]
  fn r608_a_playing_sound_goes_over_to_the_other_side_without_a_click() {
    // The fault of the owner: the hiss stayed at the side where it began.
    let (mut source, line, _desk) = voice(vec![1.0; 44_100], at(1.0, 0.25));
    let before = listen(&mut source, 100);
    assert!(before.iter().all(|pair| *pair == (1.0, 0.25)));
    line.set(Some(at(0.25, 1.0)));
    let after = listen(&mut source, 100);
    let mut last = before[before.len() - 1];
    for pair in &after {
      let step = (pair.0 - last.0).abs().max((pair.1 - last.1).abs());
      assert!(step < 0.005, "a jump of {step}");
      last = *pair;
    }
    // 10 ms later it is on its way, and 23 ms later it is there.
    let (left, right) = after[441];
    assert!(left < 0.45 && right > 0.8, "{left} {right}");
    let (left, right) = after[1014];
    assert!(left < 0.27 && right > 0.98, "{left} {right}");
    assert_eq!(after[after.len() - 1], (0.25, 1.0));
  }

  #[test]
  fn r608_a_pause_holds_a_voice_and_it_goes_on_from_there() {
    let (mut source, line, desk) = voice(vec![1.0; 44_100], at(1.0, 1.0));
    listen(&mut source, 100);
    desk.hold(true);
    let fading = listen(&mut source, 100);
    assert_eq!(fading[fading.len() - 1], (0.0, 0.0));
    let held_at = source.moment;
    let silence = listen(&mut source, 5_000);
    assert!(silence.iter().all(|pair| *pair == (0.0, 0.0)));
    assert_eq!(source.moment, held_at, "five clips long it waits");
    assert!(!line.is_over());
    desk.hold(false);
    let again = listen(&mut source, 100);
    assert_eq!(again[again.len() - 1], (1.0, 1.0));
    let rest = source.by_ref().count() as u64 / 2;
    assert_eq!(held_at + again.len() as u64 + rest, 44_100 + waited(&again));
    assert!(line.is_over());
  }

  /// The moments at the start of `again` in which a voice that goes on is
  /// still silent, since it has not looked yet.
  fn waited(again: &[(f32, f32)]) -> u64 {
    again.iter().take_while(|pair| **pair == (0.0, 0.0)).count() as u64
  }

  #[test]
  fn r608_a_voice_that_is_ended_fades_and_is_gone_also_when_held() {
    for held in [false, true] {
      let clip = vec![1.0; 44_100];
      let (mut source, line, desk) = voice(clip, at(1.0, 1.0));
      listen(&mut source, 10);
      desk.hold(held);
      listen(&mut source, 5);
      line.end();
      let last: Vec<f32> = source.by_ref().collect();
      assert!(last.len() < 2 * 44_100 / 20, "gone within 50 ms");
      let end = last[last.len() - 1];
      assert!(end.abs() < 0.002, "it ends with a click: {end}");
      assert!(line.is_over());
    }
  }

  #[test]
  fn r608_the_share_of_all_sounds_is_taken_by_a_playing_voice() {
    let (mut source, _line, desk) = voice(vec![1.0; 44_100], at(1.0, 0.5));
    listen(&mut source, 10);
    desk.set_share(0.5);
    let half = listen(&mut source, 100);
    assert_eq!(half[half.len() - 1], (0.5, 0.25));
    desk.set_share(0.0);
    let none = listen(&mut source, 100);
    assert_eq!(none[none.len() - 1], (0.0, 0.0));
    // It plays on unheard, and is not held.
    assert_eq!(source.moment, 210 * 44_100 / 1000);
  }

  #[test]
  fn r608_the_far_ear_hears_the_clip_later_and_whole() {
    let clip = vec![1.0, 0.5, 0.25];
    for (left_lag, early, late) in [(10.0, 1, 0), (-10.0, 0, 1)] {
      let heard = Heard {
        left_lag,
        ..at(1.0, 1.0)
      };
      let (source, _line, _desk) = voice(clip.clone(), heard);
      let all: Vec<f32> = source.collect();
      assert_eq!(all.len(), 2 * 13, "ten moments more than the clip");
      let ear = |ear: usize| -> Vec<f32> {
        all.iter().copied().skip(ear).step_by(2).collect()
      };
      assert_eq!(ear(early)[..4], [1.0, 0.5, 0.25, 0.0]);
      assert_eq!(ear(late)[..10], [0.0; 10]);
      assert_eq!(ear(late)[10..], [1.0, 0.5, 0.25]);
    }
  }

  #[test]
  fn r608_a_dull_sound_loses_its_treble_and_keeps_its_bass() {
    let dull = Heard {
      clear: 0.35,
      ..at(1.0, 1.0)
    };
    // The highest note that the rate holds, and the lowest: a level.
    let treble = (0..4_410).map(|i| if i % 2 == 0 { 1.0 } else { -1.0 });
    let (mut source, _line, _desk) = voice(treble.collect(), dull);
    let high = listen(&mut source, 50);
    assert!(high[2_000].0.abs() < 0.25, "{}", high[2_000].0);
    let (mut source, _line, _desk) = voice(vec![1.0; 4_410], dull);
    let low = listen(&mut source, 50);
    assert!((low[2_000].0 - 1.0).abs() < 1e-3, "{}", low[2_000].0);
  }

  #[test]
  fn r608_a_voice_reads_its_clip_at_its_pitch() {
    let clip: Vec<f32> = (0..400).map(|i| i as f32).collect();
    assert_eq!(one_ear(&clip, 1.0), clip);
    assert_eq!(one_ear(&clip, 2.0)[..3], [0.0, 2.0, 4.0]);
    assert_eq!(one_ear(&clip, 0.5)[..3], [0.0, 0.5, 1.0]);
    assert_eq!(one_ear(&clip, 0.5).len(), 800);
  }
}
