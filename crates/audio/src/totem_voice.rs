//! TotemVoice: the two sounds of a totem's pop that can be faded, held and
//! stopped while they play (architecture R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the two sounds of a totem's pop. Unlike the other sounds of the
/// game they can be faded, held and stopped while they play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TotemVoice {
  /// The game's own totem sound, `Sound::Totem`.
  Own,
  /// The sound of the animation that a resource pack brings.
  Track,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemVoice {
  /// Number of voices.
  pub const COUNT: usize = 2;

  /// The position of this voice, below `COUNT`.
  pub fn index(self) -> usize {
    self as usize
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
