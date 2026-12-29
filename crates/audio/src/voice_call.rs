//! VoiceCall: a sound that the game asks for (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use crate::voice_place::VoicePlace;
use crate::volume_slider::VolumeSlider;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A sound that the game asks for in a tick, and that begins with the next
/// frame (`Voices::follow`).
pub(crate) struct VoiceCall {
  /// The clip, mono at `SAMPLE_RATE_HZ`.
  pub(crate) samples: Arc<[f32]>,
  /// How fast it is read, 1 as it was recorded.
  pub(crate) pitch: f32,
  /// Its gain at the source, from 0 to 1, without its volume slider.
  pub(crate) gain: f32,
  /// The volume slider that it goes by (R609).
  pub(crate) slider: VolumeSlider,
  /// The distance in blocks at which it falls silent.
  pub(crate) range: f64,
  /// Where it comes from.
  pub(crate) place: VoicePlace,
  /// Whether it is one of the player's own, which gives way to no other
  /// sound: what comes from himself, and the blocks that he works on.
  pub(crate) own: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
