//! The recipe of one loop: its peak, its swell, and its voices (R384).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::loop_voice::LoopVoice;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Everything `loop_synth::render_loop` needs to render one loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LoopRecipe {
  /// Largest sample of the finished loop, above 0 and at most 1.
  pub(crate) peak: f32,
  /// Whole cycles of the swell in one loop.
  pub(crate) swell_cycles: u32,
  /// Depth of the swell: the gain dips to `1 - swell_depth` at its low.
  pub(crate) swell_depth: f32,
  /// The voices mixed into the loop.
  pub(crate) voices: &'static [LoopVoice],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
