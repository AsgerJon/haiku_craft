//! One voice of a looping sound: a tone or averaged noise (R384).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One voice of a loop, mixed with the others before the swell.
///
/// Both forms repeat exactly once per loop: a tone has a whole number
/// of cycles in the loop, and noise is averaged over a circular window.
/// See `loop_synth.rs`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopVoice {
  /// A sine tone with `cycles` whole cycles in one loop.
  Tone {
    /// Whole cycles in one loop, so the tone is `cycles / 4` hertz.
    cycles: u32,
    /// Amplitude before the loop is normalised.
    gain: f32,
  },
  /// White noise averaged over `window` samples, wrapping round the loop.
  Noise {
    /// Samples averaged; a larger window gives a lower cutoff.
    window: usize,
    /// Amplitude before the loop is normalised.
    gain: f32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
