//! Sound output for Haiku Craft (architecture R379, R381, R452, and
//! R461).
//!
//! Every sound is an Ogg clip of the sound folder; none is made in code
//! (R461). The footsteps are decoded by [`StepPack`] when the device
//! opens (R452), and play through [`Audio::play_footstep_at`]. The other
//! sounds are held by [`SoundBank`] (R523): the break, place, and hit
//! sound of each block group, through [`Audio::play_block_at`], and the
//! effects of [`Sound`] (eating, a hurt, a pickup, an explosion, and so
//! on), through [`Audio::play_sound_at`]. Each sound is panned and
//! attenuated by its source, as heard by a [`Listener`] (R381).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod audio;
mod audio_error;
mod block_action;
mod block_sound;
mod block_sound_map;
mod device_output;
mod footstep;
mod gains;
mod listener;
mod sound;
mod sound_bank;
mod sound_clip;
mod step_pack;
mod step_set;

pub use audio::Audio;
pub use audio_error::AudioError;
pub use block_action::BlockAction;
pub use block_sound::BlockSound;
pub use device_output::DeviceOutput;
pub use footstep::{
  footsteps_for_walk, Footstep, Gait, STEP_GAIN, STRIDE_BLOCKS,
};
pub use listener::Listener;
pub use sound::Sound;
pub use sound_bank::SoundBank;
pub use sound_clip::SoundClip;
pub use step_pack::StepPack;
pub use step_set::StepSet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Sample rate of every decoded footstep clip, in hertz.
///
/// APPROX: the spec names no sample rate and gives no sound files
/// (L5960). 44,100 Hz, the CD rate, is our own choice.
pub const SAMPLE_RATE_HZ: u32 = 44_100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
