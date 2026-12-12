//! SkinKey: which picture a skin face reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, ArmorPiece, DyeColor, MobKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The picture a skin face takes its texels from (lag stage 16).
///
/// A face names its picture instead of holding it, so that the CPU path
/// reads the texels from the entity models and the GPU path reads them
/// from its skin sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum SkinKey {
  /// The player's skin (R162).
  Player,
  /// The armour texture of a piece in a material (R172, R181).
  Armour(ArmorPiece, ArmorMaterial),
  /// The picture of a mob kind (R437).
  Mob(MobKind),
  /// The wool of a sheep in a colour (R557).
  Wool(DyeColor),
  /// The wings on the player's back (R558).
  Wings,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
