//! MobSound: one sound of a creature, as it is asked for (R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{MobCue, MobKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One sound of a creature. The creatures ask for it in their tick, and the
/// audio crate finds the event, the clip and the volume of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MobSound {
  /// What the creature is, or whose sound it is heard with.
  pub kind: MobKind,
  /// Whether it is not grown yet, which has events of its own for some and a
  /// higher pitch for the others (`VoicePlan::young_pitch`).
  pub young: bool,
  /// What it does.
  pub cue: MobCue,
  /// The pitch of this one creature, near 1.
  pub pitch: f32,
  /// The number of the sound, which picks the clip.
  pub pick: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
