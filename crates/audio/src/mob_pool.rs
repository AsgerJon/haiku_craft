//! MobPool: the clips of what one creature does (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::sound_clip::SoundClip;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The clips that one cue of a creature is heard with, and how they are
/// played.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MobPool {
  /// The clips, in table order.
  pub(crate) clips: Vec<SoundClip>,
  /// The volume that the table plays the event at.
  pub(crate) volume: f32,
  /// The pitch of the clips: above 1 when a young creature is heard with
  /// those of a grown one.
  pub(crate) pitch: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
