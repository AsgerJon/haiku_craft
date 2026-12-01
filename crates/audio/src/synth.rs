//! Renders a sound recipe to mono PCM (architecture R378).
//!
//! The voices of a recipe are summed, shaped by the attack and decay
//! envelope, normalised so the largest sample equals the recipe peak,
//! and then faded to silence over the last `RELEASE_MS`. The fade runs
//! after normalisation, so the tail is silent whatever the voices do.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{mix64, Rng};

use crate::layer::Layer;
use crate::loop_synth::render_loop;
use crate::recipe::SoundRecipe;
use crate::recipe_table::recipe;
use crate::sound::Sound;
use crate::wave::Wave;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Sample rate of every generated buffer, in hertz.
///
/// APPROX: the spec names no sample rate and gives no sound files
/// (L5960). 44,100 Hz, the CD rate, is our own choice.
pub const SAMPLE_RATE_HZ: u32 = 44_100;

/// Milliseconds in one second, for the recipe times.
const MILLIS_PER_SECOND: u64 = 1_000;

/// Length of the fade to silence at the end of every sound, in ms.
///
/// APPROX: the spec gives no fade; 10 ms ends a sound without a click
/// (our own value, since L5960 gives no sound files or envelopes).
const RELEASE_MS: u64 = 10;

/// Domain tag of the noise seeds, the ASCII bytes of "audio".
///
/// Each sound and each voice of it takes its own noise stream from
/// this tag, so the same sound always gets the same noise.
const SOUND_DOMAIN: u64 = 0x6175_6469_6F00_0000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Renders `sound` to mono PCM at `SAMPLE_RATE_HZ`.
///
/// A one-shot is rendered from its recipe. A loop is rendered by
/// `loop_synth`, so its last sample flows into its first (R384).
///
/// Pure: it needs no sound device, and the same sound gives the same
/// samples on every call. Every sample lies within the recipe peak,
/// which is at most 1.
///
/// # Panics
///
/// Panics if a recipe has no decay, a peak outside (0, 1], or no
/// signal. The table tests check every row, so this guards a bug in
/// the table, not a runtime condition.
pub fn generate(sound: Sound) -> Vec<f32> {
  if sound.is_loop() {
    return render_loop(sound);
  }
  let spec = recipe(sound);
  assert!(spec.decay_ms > 0, "{sound:?} has no decay");
  assert!(
    spec.peak > 0.0 && spec.peak <= 1.0,
    "{sound:?} has a peak outside (0, 1]"
  );
  let count = sample_count(spec.duration_ms);
  let seed = SOUND_DOMAIN ^ sound.index() as u64;
  let mut raw = vec![0.0_f64; count];
  for (k, layer) in spec.layers.iter().enumerate() {
    let voice = render_layer(layer, count, mix64(seed ^ k as u64));
    for (sum, value) in raw.iter_mut().zip(voice) {
      *sum += value;
    }
  }
  for (i, sample) in raw.iter_mut().enumerate() {
    *sample *= envelope(i, spec);
  }
  let peak_raw = raw.iter().fold(0.0_f64, |m, x| m.max(x.abs()));
  assert!(peak_raw > 0.0, "{sound:?} renders silence");
  let scale = f64::from(spec.peak) / peak_raw;
  let release = release_samples();
  raw
    .iter()
    .enumerate()
    .map(|(i, x)| (x * scale * release_gain(i, count, release)) as f32)
    .collect()
}

/// Number of samples in a sound of `duration_ms` milliseconds.
fn sample_count(duration_ms: u32) -> usize {
  let rate = u64::from(SAMPLE_RATE_HZ);
  (u64::from(duration_ms) * rate / MILLIS_PER_SECOND) as usize
}

/// Number of samples in the fade to silence.
fn release_samples() -> usize {
  (RELEASE_MS * u64::from(SAMPLE_RATE_HZ) / MILLIS_PER_SECOND) as usize
}

/// The attack and decay envelope at sample `i` of a recipe.
///
/// The envelope rises linearly from 0 over the attack, then decays
/// exponentially with the decay time constant.
fn envelope(i: usize, spec: &SoundRecipe) -> f64 {
  let rate = f64::from(SAMPLE_RATE_HZ);
  let t = i as f64 * MILLIS_PER_SECOND as f64 / rate;
  let attack = f64::from(spec.attack_ms);
  let decay = f64::from(spec.decay_ms);
  if t < attack {
    t / attack
  } else {
    (-(t - attack) / decay).exp()
  }
}

/// The fade to silence at sample `i` of a sound of `count` samples.
///
/// It is 1 until the last `release` samples, then falls linearly to 0
/// at the final sample, which is exactly silent.
fn release_gain(i: usize, count: usize, release: usize) -> f64 {
  let remaining = (count - 1 - i) as f64;
  (remaining / release as f64).min(1.0)
}

/// One voice of a sound, `count` samples long, before the envelope.
///
/// A tone steps its phase by its frequency each sample, so a sweep is
/// continuous. Noise is white, passed through a one-pole low-pass whose
/// cutoff follows the same sweep.
fn render_layer(layer: &Layer, count: usize, seed: u64) -> Vec<f64> {
  let rate = f64::from(SAMPLE_RATE_HZ);
  let start = f64::from(layer.start_hz);
  let end = f64::from(layer.end_hz);
  let gain = f64::from(layer.gain);
  let mut rng = Rng::new(seed);
  let mut phase = 0.0_f64;
  let mut smooth = 0.0_f64;
  let mut out = Vec::with_capacity(count);
  for i in 0..count {
    let progress = i as f64 / count as f64;
    let hz = start + (end - start) * progress;
    let wave = match layer.wave {
      Wave::Sine => (TAU * phase).sin(),
      Wave::Square => {
        if phase.fract() < 0.5 {
          1.0
        } else {
          -1.0
        }
      }
      Wave::Noise => {
        let white = rng.next_f64() * 2.0 - 1.0;
        let alpha = 1.0 - (-TAU * hz / rate).exp();
        smooth += alpha * (white - smooth);
        smooth
      }
    };
    phase += hz / rate;
    out.push(wave * gain);
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r378_the_sample_rate_is_44100_hz() {
    assert_eq!(SAMPLE_RATE_HZ, 44_100);
  }

  #[test]
  fn r378_forty_milliseconds_is_1764_samples() {
    assert_eq!(sample_count(40), 1_764);
    assert_eq!(generate(Sound::Click).len(), 1_764);
  }

  #[test]
  fn r378_the_release_is_10_ms_at_the_bank_rate() {
    assert_eq!(release_samples(), 441);
  }

  #[test]
  fn r378_every_sound_starts_from_silence() {
    // R384: a loop starts mid-wave by design, so only one-shots are here.
    for sound in Sound::ALL.into_iter().filter(|s| !s.is_loop()) {
      assert_eq!(generate(sound)[0], 0.0, "{sound:?}");
    }
  }

  #[test]
  fn r378_the_largest_sample_is_the_recipe_peak() {
    // R384: a loop has a loop recipe, checked in loop_synth.rs.
    for sound in Sound::ALL.into_iter().filter(|s| !s.is_loop()) {
      let buffer = generate(sound);
      let largest = buffer.iter().fold(0.0_f32, |m, x| m.max(x.abs()));
      let expected = recipe(sound).peak;
      assert!((largest - expected).abs() < 1e-4, "{sound:?}: {largest}");
    }
  }

  #[test]
  fn r378_the_release_gain_is_zero_on_the_last_sample() {
    let count = 1_000;
    let release = 100;
    assert_eq!(release_gain(count - 1, count, release), 0.0);
    assert_eq!(release_gain(0, count, release), 1.0);
    assert!((release_gain(count - 11, count, release) - 0.1).abs() < 1e-9);
  }

  #[test]
  fn r378_the_envelope_rises_then_decays() {
    let spec = recipe(Sound::Click);
    assert_eq!(envelope(0, spec), 0.0);
    assert!(envelope(20, spec) < envelope(40, spec));
    assert!(envelope(2_000, spec) < envelope(200, spec));
  }

  #[test]
  fn r384_generate_renders_a_loop_through_the_loop_path() {
    assert_eq!(generate(Sound::RainLoop).len(), 176_400);
    assert_eq!(generate(Sound::WindLoop), render_loop(Sound::WindLoop));
  }
}
