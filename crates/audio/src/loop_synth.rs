//! Renders a looping sound to mono PCM, seamlessly (architecture R384).
//!
//! Every voice is periodic over the loop: a tone has a whole number of
//! cycles in it, and noise is averaged over a window that wraps round
//! the loop. The swell is whole cycles too. So the last sample flows
//! into the first, and the loop can repeat with no click at the seam.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{mix64, Rng};

use crate::loop_recipe::LoopRecipe;
use crate::loop_table::loop_recipe;
use crate::loop_voice::LoopVoice;
use crate::sound::Sound;
use crate::synth::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Length of every loop in milliseconds, so it repeats every 4 seconds.
///
/// APPROX: the spec gives no loop length (L5960 gives no sound files).
/// Four seconds is our own choice, and it makes each tone's cycle count
/// a whole number for the table's hertz values.
pub(crate) const LOOP_MS: u64 = 4_000;

/// Milliseconds in one second, for the loop length.
const MILLIS_PER_SECOND: u64 = 1_000;

/// Domain tag of the noise seeds, the ASCII bytes of "loop".
///
/// It differs from the one-shot tag of `synth.rs`, so a loop and a
/// one-shot never share a noise stream.
const LOOP_DOMAIN: u64 = 0x6C6F_6F70_0000_0000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Number of samples in one loop at `SAMPLE_RATE_HZ`.
pub(crate) fn loop_samples() -> usize {
  let rate = u64::from(SAMPLE_RATE_HZ);
  (LOOP_MS * rate / MILLIS_PER_SECOND) as usize
}

/// Renders the loop `sound` to mono PCM at `SAMPLE_RATE_HZ`.
///
/// The loop repeats exactly: sample `loop_samples()` would equal sample
/// 0. Pure: the same loop gives the same samples on every call. Every
/// sample lies within the loop's peak, which is at most 1.
///
/// # Panics
///
/// When `sound` is not a loop, or a recipe has a peak outside (0, 1]
/// or renders silence. The table tests check every row.
pub(crate) fn render_loop(sound: Sound) -> Vec<f32> {
  let spec = loop_recipe(sound);
  assert!(
    spec.peak > 0.0 && spec.peak <= 1.0,
    "{sound:?} has a peak outside (0, 1]"
  );
  let count = loop_samples();
  let seed = LOOP_DOMAIN ^ sound.index() as u64;
  let mut raw = vec![0.0_f64; count];
  for (k, voice) in spec.voices.iter().enumerate() {
    let part = render_voice(voice, count, mix64(seed ^ k as u64));
    for (sum, value) in raw.iter_mut().zip(part) {
      *sum += value;
    }
  }
  for (i, sample) in raw.iter_mut().enumerate() {
    *sample *= swell(i, count, spec);
  }
  let peak_raw = raw.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
  assert!(peak_raw > 0.0, "{sound:?} renders silence");
  let scale = f64::from(spec.peak) / peak_raw;
  raw.iter().map(|x| (x * scale) as f32).collect()
}

/// One voice of a loop, `count` samples long, before the swell.
fn render_voice(voice: &LoopVoice, count: usize, seed: u64) -> Vec<f64> {
  match *voice {
    LoopVoice::Tone { cycles, gain } => {
      let turns = TAU * f64::from(cycles) / count as f64;
      let gain = f64::from(gain);
      (0..count)
        .map(|i| (turns * i as f64).sin() * gain)
        .collect()
    }
    LoopVoice::Noise { window, gain } => {
      let mut rng = Rng::new(seed);
      let white: Vec<f64> =
        (0..count).map(|_| rng.next_f64() * 2.0 - 1.0).collect();
      let gain = f64::from(gain);
      circular_mean(&white, window)
        .into_iter()
        .map(|x| x * gain)
        .collect()
    }
  }
}

/// The mean of each run of `window` samples, ending at each sample and
/// wrapping from the end of the slice to its start.
///
/// The output has the input's length, and the value at each index
/// depends only on the samples before it on the loop, so the result is
/// periodic with the input.
///
/// # Panics
///
/// When `window` is 0 or longer than the slice.
fn circular_mean(white: &[f64], window: usize) -> Vec<f64> {
  let n = white.len();
  assert!(
    (1..=n).contains(&window),
    "window {window} is outside 1..={n}"
  );
  let width = window as f64;
  let mut sum: f64 = (0..window).map(|j| white[(n - j) % n]).sum();
  let mut out = Vec::with_capacity(n);
  for i in 0..n {
    out.push(sum / width);
    let entering = white[(i + 1) % n];
    let leaving = white[(i + 1 + n - window) % n];
    sum += entering - leaving;
  }
  out
}

/// The swell at sample `i` of a loop of `count` samples.
///
/// It is 1 at sample 0 and dips to `1 - swell_depth` half way through
/// each swell cycle. It is periodic over the loop.
fn swell(i: usize, count: usize, spec: &LoopRecipe) -> f64 {
  let turns = TAU * f64::from(spec.swell_cycles) * i as f64 / count as f64;
  1.0 - f64::from(spec.swell_depth) * (0.5 - 0.5 * turns.cos())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Every loop, in bank order.
  fn loops() -> Vec<Sound> {
    Sound::ALL.into_iter().filter(|s| s.is_loop()).collect()
  }

  #[test]
  fn r384_a_loop_is_four_seconds_at_the_bank_rate() {
    assert_eq!(loop_samples(), 176_400);
    for sound in loops() {
      assert_eq!(render_loop(sound).len(), 176_400, "{sound:?}");
    }
  }

  #[test]
  fn r384_every_loop_is_seamless() {
    for sound in loops() {
      let buffer = render_loop(sound);
      let largest_step = buffer
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0_f32, f32::max);
      let seam = (buffer[0] - buffer[buffer.len() - 1]).abs();
      assert!(seam <= largest_step + 1e-6, "{sound:?}: seam {seam}");
    }
  }

  #[test]
  fn r384_the_largest_sample_is_the_loop_peak() {
    for sound in loops() {
      let buffer = render_loop(sound);
      let largest = buffer.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
      let expected = loop_recipe(sound).peak;
      assert!((largest - expected).abs() < 1e-4, "{sound:?}: {largest}");
    }
  }

  #[test]
  fn r384_every_sample_is_within_minus_one_and_one() {
    for sound in loops() {
      for sample in render_loop(sound) {
        assert!((-1.0..=1.0).contains(&sample), "{sound:?}: {sample}");
      }
    }
  }

  #[test]
  fn r384_the_same_loop_gives_the_same_samples_on_every_call() {
    for sound in loops() {
      assert_eq!(render_loop(sound), render_loop(sound), "{sound:?}");
    }
  }

  #[test]
  fn r384_the_swell_is_periodic_over_the_loop() {
    let spec = loop_recipe(Sound::RainLoop);
    let count = loop_samples();
    let start = swell(0, count, spec);
    let again = swell(count, count, spec);
    assert!((start - again).abs() < 1e-12);
    assert_eq!(start, 1.0);
  }

  #[test]
  fn r384_the_mean_wraps_round_the_loop() {
    let white = [0.0, 0.0, 0.0, 4.0];
    let mean = circular_mean(&white, 2);
    assert_eq!(mean, vec![2.0, 0.0, 0.0, 2.0]);
  }

  #[test]
  fn r384_a_tone_of_whole_cycles_meets_its_own_start() {
    let voice = LoopVoice::Tone {
      cycles: 220,
      gain: 1.0,
    };
    let wave = render_voice(&voice, loop_samples(), 0);
    let largest_step = wave
      .windows(2)
      .map(|w| (w[1] - w[0]).abs())
      .fold(0.0_f64, f64::max);
    let seam = (wave[0] - wave[wave.len() - 1]).abs();
    assert!(seam <= largest_step + 1e-9, "seam {seam}");
    assert!(wave[0].abs() < 1e-12);
  }

  #[test]
  fn r384_a_window_of_one_is_the_noise_itself() {
    let white = [0.5, -0.25, 1.0];
    assert_eq!(circular_mean(&white, 1), white.to_vec());
  }
}
