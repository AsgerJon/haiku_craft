//! TotemTrack: one clip file that the sound of a totem animation may play
//! (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One clip file that the sound of a totem animation may play, as the
/// `sounds.json` of the packs lists it. The reader of the packs finds it.
#[derive(Clone, Debug, PartialEq)]
pub struct TotemTrack {
  /// The clip, an Ogg Vorbis file.
  pub file: PathBuf,
  /// The volume of the entry in `sounds.json`, which scales that of the
  /// animation.
  pub volume: f32,
  /// The pitch of the entry in `sounds.json`, which scales that of the
  /// animation.
  pub pitch: f32,
  /// How many times the clip counts when one is picked. It is at least 1.
  pub weight: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
