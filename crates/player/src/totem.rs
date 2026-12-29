//! The pop of a totem as something to see and hear: the model of an
//! animation, how it moves, and the clock of one pop (R580).
//!
//! The format of the animations is that of the owner's mod, whose README
//! is the specification here (`trollingOfUndying/README.md` of his shared
//! folder; "the README" in this module). Everything in here is data and
//! pure functions. The files are read by haiku_render, the sounds are
//! played by haiku_audio, and `Session` of haiku_game holds the pop that
//! is running.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod pack_id;
mod totem_animation;
mod totem_cue;
mod totem_easing;
mod totem_fault;
mod totem_flight;
mod totem_frames;
mod totem_keyframe;
mod totem_library;
mod totem_motion;
mod totem_play;
mod totem_pose;
mod totem_source;
mod totem_track;
mod totem_view;

pub use pack_id::PackId;
pub use totem_animation::TotemAnimation;
pub use totem_cue::TotemCue;
pub use totem_easing::TotemEasing;
pub use totem_fault::TotemFault;
pub use totem_flight::TotemFlight;
pub use totem_frames::TotemFrames;
pub use totem_keyframe::TotemKeyframe;
pub use totem_library::TotemLibrary;
pub use totem_motion::TotemMotion;
pub use totem_play::TotemPlay;
pub use totem_pose::TotemPose;
pub use totem_source::TotemSource;
pub use totem_track::TotemTrack;
pub use totem_view::TotemView;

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
