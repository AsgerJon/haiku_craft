//! Procedural sound bank and sound output for Haiku Craft (architecture
//! R378, R379, R381, R382, R383, R384, R385, and R387).
//!
//! Every sound is generated in code as mono PCM at
//! [`SAMPLE_RATE_HZ`], from sine, square, and noise waves shaped by an
//! attack and a decay envelope. Generation needs no sound device, so
//! the bank builds and tests on any machine. [`Audio`] plays the bank
//! on the default output device (R379), in stereo (R381). The game maps
//! its events to sounds and plays them through [`Audio`] (R380).
//! [`Audio::play_at`] pans and attenuates a sound by its source, as
//! heard by a [`Listener`] (R381).
//!
//! The three ambient loops (R384) are seamless: [`AmbientChoice`] picks
//! the loop for a [`Surroundings`], and [`LoopFader`] fades the loops
//! in and out, [`FADE_TICKS`] ticks for a full fade. [`Audio::set_ambient`]
//! plays the chosen loop once a tick and fades it against the last one
//! (R387).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod ambient_choice;
mod ambient_track;
mod audio;
mod audio_error;
mod block_sound;
mod block_sound_map;
mod device_output;
mod footstep;
mod gains;
mod layer;
mod listener;
mod loop_command;
mod loop_fader;
mod loop_recipe;
mod loop_synth;
mod loop_table;
mod loop_voice;
mod mob_voice;
mod recipe;
mod recipe_table;
mod sound;
mod sound_bank;
mod step_set;
mod surroundings;
mod synth;
mod wave;

pub use ambient_choice::AmbientChoice;
pub use audio::Audio;
pub use audio_error::AudioError;
pub use block_sound::BlockSound;
pub use device_output::DeviceOutput;
pub use footstep::{footsteps_for_walk, Footstep, STEP_GAIN, STRIDE_BLOCKS};
pub use listener::Listener;
pub use loop_fader::{fade_toward, LoopFader, FADE_TICKS};
pub use mob_voice::MobVoice;
pub use sound::Sound;
pub use sound_bank::SoundBank;
pub use step_set::StepSet;
pub use surroundings::Surroundings;
pub use synth::{generate, SAMPLE_RATE_HZ};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
