//! Sound output for Haiku Craft (architecture R379, R381, R452, R461, R608,
//! and R647).
//!
//! Every sound is an Ogg clip of the sound folder; none is made in code
//! (R461). The footsteps are decoded by [`StepPack`] when the device
//! opens (R452), and play through [`Audio::play_footstep_at`]. The other
//! sounds are held by [`SoundBank`] (R523): the break, place, and hit
//! sound of each block group, through [`Audio::play_block_at`], and the
//! effects of [`Sound`] (eating, a hurt, a pickup, an explosion, and so
//! on), through [`Audio::play_sound_at`]. What a creature is heard with goes
//! through [`Audio::play_mob_at`] and [`Audio::play_mob_step_at`], by its
//! kind and by what it does (R608). What opens, shuts and clicks, a
//! [`MovingPart`], plays through [`Audio::play_part_at`] (R612). Each
//! sound comes from a
//! [`VoicePlace`], and [`Audio::follow`] pans and attenuates it by where
//! that is for a [`Listener`] (R381), anew in every frame while it plays
//! (R608). The two sounds of a totem's pop, its own and that of a resource
//! pack, are heard in both ears and can be stopped while they play
//! ([`TotemVoice`], R580). [`SoundVolumes`] holds the volume slider of each
//! [`SoundGroup`] and of each creature, by which every sound goes (R609).
//! The music, a [`MusicTrack`], is streamed from its file while it plays:
//! [`Audio::set_music`] takes a [`MusicCue`] in every tick (R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod audio;
mod audio_error;
mod block_action;
mod block_sound;
mod block_sound_map;
mod clip_decoder;
mod device_output;
mod footstep;
mod gains;
mod heard;
mod hearing;
mod listener;
mod mob_events;
mod mob_pool;
mod moving_part;
mod music_cue;
mod music_desk;
mod music_feed;
mod music_file;
mod music_line;
mod music_piece;
mod music_reel;
mod music_source;
mod music_tank;
mod music_track;
mod sound;
mod sound_bank;
mod sound_clip;
mod sound_group;
mod sound_volumes;
mod step_pack;
mod step_set;
mod totem_voice;
mod voice;
mod voice_call;
mod voice_desk;
mod voice_line;
mod voice_place;
mod voice_source;
mod voices;
mod volume_slider;

pub use audio::Audio;
pub use audio_error::AudioError;
pub use block_action::BlockAction;
pub use block_sound::BlockSound;
pub use device_output::DeviceOutput;
pub use footstep::{
  footsteps_for_walk, Footstep, Gait, STEP_GAIN, STRIDE_BLOCKS,
};
pub use hearing::Hearing;
pub use listener::Listener;
pub use moving_part::MovingPart;
pub use music_cue::MusicCue;
pub use music_track::MusicTrack;
pub use sound::Sound;
pub use sound_bank::SoundBank;
pub use sound_clip::SoundClip;
pub use sound_group::SoundGroup;
pub use sound_volumes::SoundVolumes;
pub use step_pack::StepPack;
pub use step_set::StepSet;
pub use totem_voice::TotemVoice;
pub use voice_place::VoicePlace;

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
