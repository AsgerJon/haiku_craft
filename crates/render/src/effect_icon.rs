//! EffectIcon: the icon of one status effect, as the painter draws it (SS
//! 8, 9.1; R597).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::StatusEffect;

use crate::effect_look::EffectLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The icon of one status effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectIcon {
  /// The effect, which names the picture.
  pub effect: StatusEffect,
  /// Whether the effect comes from a beacon, which has a blue frame.
  pub ambient: bool,
  /// How the icon is drawn.
  pub look: EffectLook,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
