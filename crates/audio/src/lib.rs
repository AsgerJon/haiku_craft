//! Sound output for Haiku Craft (architecture R379, R381, R452, and
//! R461).
//!
//! The footsteps are the only sounds the game makes (R461). They are the
//! Ogg clips of the sound folder (R452). [`StepPack`] decodes them when
//! the device opens, and [`Audio::open_default`] takes the folder.
//! Footsteps play through [`Audio::play_footstep_at`], which pans and
//! attenuates each step by its source, as heard by a [`Listener`]
//! (R381).
//!
//! A block break, a block place, and an item pickup are silent for now,
//! since the sound folder holds footstep clips only (R461). The game
//! routes those events and plays nothing for them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod audio;
mod audio_error;
mod block_sound;
mod block_sound_map;
mod device_output;
mod footstep;
mod gains;
mod listener;
mod step_pack;
mod step_set;

pub use audio::Audio;
pub use audio_error::AudioError;
pub use block_sound::BlockSound;
pub use device_output::DeviceOutput;
pub use footstep::{
  footsteps_for_walk, Footstep, Gait, STEP_GAIN, STRIDE_BLOCKS,
};
pub use listener::Listener;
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
