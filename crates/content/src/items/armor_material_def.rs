//! ArmorMaterialDef: one row of the armour material table (6.5.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ArmorMaterial;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The numbers of one armour material (L2561-L2570).
///
/// Rows live in catalog/items/armor_materials.rs and back the
/// `ArmorMaterial` methods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorMaterialDef {
  /// The material.
  pub material: ArmorMaterial,
  /// Durability multiplier of the unit durability (L2559).
  pub durability_multiplier: u16,
  /// Defense of Helmet, Chestplate, Leggings, Boots; 0 where the
  /// material has no such piece.
  pub defense: [u8; 4],
  /// Toughness of each piece.
  pub toughness: f32,
  /// Knockback resistance of each piece.
  pub knockback_resistance: f32,
  /// Enchantability of every piece of the material (L2563-L2570).
  pub enchantability: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
