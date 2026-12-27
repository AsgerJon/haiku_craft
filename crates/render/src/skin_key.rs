//! SkinKey: which picture a skin face reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, DyeColor, MobKind, TrimPattern,
};

use crate::mob_look::MobLook;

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
  /// The picture of a look of a mob kind that is not the plain one: a
  /// baby, or a cold or a warm coat (R571).
  Look(MobLook),
  /// The wool of a lamb in a colour, from the baby sheet of the wool
  /// (R571).
  BabyWool(DyeColor),
  /// The leather of a dyed piece, a light picture that the dye colours
  /// (R565).
  Leather(ArmorPiece),
  /// The stitches over the leather of a dyed piece, which keep their own
  /// colour (R565).
  Stitches(ArmorPiece),
  /// The wings as a light greyscale picture that a dye colours (R565).
  PaleWings,
  /// The trim of a pattern on an armour piece, a grey picture that the
  /// colour of the trim material colours (R566).
  Trim(ArmorPiece, TrimPattern),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
