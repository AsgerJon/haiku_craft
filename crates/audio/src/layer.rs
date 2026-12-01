//! One voice of a sound: a wave, a frequency sweep, and a gain.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::wave::Wave;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One voice of a sound, mixed with the others before the envelope.
///
/// The frequency moves linearly from `start_hz` at the first sample to
/// `end_hz` at the last. For noise it is the low-pass cutoff instead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Layer {
  /// The waveform of this voice.
  pub(crate) wave: Wave,
  /// Frequency (or cutoff) in hertz at the first sample.
  pub(crate) start_hz: f32,
  /// Frequency (or cutoff) in hertz at the last sample.
  pub(crate) end_hz: f32,
  /// Amplitude of this voice before the sound is normalised.
  pub(crate) gain: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Layer {
  /// A voice with the given wave, sweep, and gain.
  pub(crate) const fn new(
    wave: Wave,
    start_hz: f32,
    end_hz: f32,
    gain: f32,
  ) -> Layer {
    Layer {
      wave,
      start_hz,
      end_hz,
      gain,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
