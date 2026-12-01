//! ArmorMaterial: the armour materials (Spec 6.5.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::items::armor_materials::ARMOR_MATERIALS;
use crate::{ArmorMaterialDef, ArmorPiece};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An armour material (L2561-L2570).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArmorMaterial {
  /// Leather.
  Leather,
  /// Copper.
  Copper,
  /// Chainmail.
  Chainmail,
  /// Iron.
  Iron,
  /// Golden.
  Golden,
  /// Diamond.
  Diamond,
  /// Turtle Shell, helmet only (L2569) (R30).
  TurtleShell,
  /// Netherite (data only; smithing is DEFER).
  Netherite,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmorMaterial {
  /// Every member in declaration order.
  pub const ALL: [ArmorMaterial; 8] = [
    ArmorMaterial::Leather,
    ArmorMaterial::Copper,
    ArmorMaterial::Chainmail,
    ArmorMaterial::Iron,
    ArmorMaterial::Golden,
    ArmorMaterial::Diamond,
    ArmorMaterial::TurtleShell,
    ArmorMaterial::Netherite,
  ];

  /// The snake_case name used in item names.
  pub fn name(self) -> &'static str {
    match self {
      ArmorMaterial::Leather => "leather",
      ArmorMaterial::Copper => "copper",
      ArmorMaterial::Chainmail => "chainmail",
      ArmorMaterial::Iron => "iron",
      ArmorMaterial::Golden => "golden",
      ArmorMaterial::Diamond => "diamond",
      ArmorMaterial::TurtleShell => "turtle_shell",
      ArmorMaterial::Netherite => "netherite",
    }
  }

  /// Whether the material makes piece `p` (Turtle Shell: helmet only,
  /// (L2569)(L2584)).
  pub fn has_piece(self, p: ArmorPiece) -> bool {
    self != ArmorMaterial::TurtleShell || p == ArmorPiece::Helmet
  }

  /// The material's row of catalog/items/armor_materials.rs.
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn def(self) -> &'static ArmorMaterialDef {
    ARMOR_MATERIALS
      .iter()
      .find(|d| d.material == self)
      .unwrap_or_else(|| panic!("no armor material row for {self:?}"))
  }

  /// Defense points of piece `p` (Spec 6.5.3).
  ///
  /// # Panics
  ///
  /// When the material has no such piece or no table row.
  pub fn defense(self, p: ArmorPiece) -> u8 {
    assert!(self.has_piece(p), "{self:?} has no {p:?}");
    self.def().defense[p.index()]
  }

  /// Toughness of each piece (Spec 6.5.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn toughness(self) -> f32 {
    self.def().toughness
  }

  /// Knockback resistance of each piece (Spec 6.5.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn knockback_resistance(self) -> f32 {
    self.def().knockback_resistance
  }

  /// Enchantability of every piece of the material (Spec 6.1.4, 6.5.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn enchantability(self) -> u8 {
    self.def().enchantability
  }

  /// Durability of piece `p`: unit durability times the multiplier
  /// (Spec 6.5.3, 6.5.4).
  ///
  /// # Panics
  ///
  /// When the material has no such piece or no table row.
  pub fn durability(self, p: ArmorPiece) -> u16 {
    assert!(self.has_piece(p), "{self:?} has no {p:?}");
    p.unit_durability() * self.def().durability_multiplier
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_6_5_4_turtle_shell_is_helmet_only() {
    assert!(ArmorMaterial::TurtleShell.has_piece(ArmorPiece::Helmet));
    assert!(!ArmorMaterial::TurtleShell.has_piece(ArmorPiece::Boots));
    assert!(ArmorMaterial::Iron.has_piece(ArmorPiece::Boots));
  }
}
