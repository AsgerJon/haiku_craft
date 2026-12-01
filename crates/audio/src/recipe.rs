//! The recipe of one sound: its timing, its peak, and its voices.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::layer::Layer;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Everything `synth::generate` needs to render one sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SoundRecipe {
  /// Length of the sound in milliseconds.
  pub(crate) duration_ms: u32,
  /// Linear ramp from silence to full level, in milliseconds.
  pub(crate) attack_ms: u32,
  /// Exponential decay time constant after the attack, in ms.
  pub(crate) decay_ms: u32,
  /// Largest sample of the finished buffer, from above 0 to 1.
  pub(crate) peak: f32,
  /// The voices mixed into the sound.
  pub(crate) layers: &'static [Layer],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
