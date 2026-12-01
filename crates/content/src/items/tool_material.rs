//! ToolMaterial: the seven tool materials (Spec 6.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::items::tool_materials::TOOL_MATERIALS;
use crate::{HarvestTier, ToolMaterialDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A material for tools and swords (L2401).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ToolMaterial {
  /// Wood (planks).
  Wood,
  /// Stone.
  Stone,
  /// Copper.
  Copper,
  /// Iron.
  Iron,
  /// Gold.
  Gold,
  /// Diamond.
  Diamond,
  /// Netherite (data only; smithing is DEFER).
  Netherite,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ToolMaterial {
  /// Every member in declaration order.
  pub const ALL: [ToolMaterial; 7] = [
    ToolMaterial::Wood,
    ToolMaterial::Stone,
    ToolMaterial::Copper,
    ToolMaterial::Iron,
    ToolMaterial::Gold,
    ToolMaterial::Diamond,
    ToolMaterial::Netherite,
  ];

  /// The snake_case name used in item names.
  pub fn name(self) -> &'static str {
    match self {
      ToolMaterial::Wood => "wood",
      ToolMaterial::Stone => "stone",
      ToolMaterial::Copper => "copper",
      ToolMaterial::Iron => "iron",
      ToolMaterial::Gold => "gold",
      ToolMaterial::Diamond => "diamond",
      ToolMaterial::Netherite => "netherite",
    }
  }

  /// The material's row of catalog/items/tool_materials.rs.
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn def(self) -> &'static ToolMaterialDef {
    TOOL_MATERIALS
      .iter()
      .find(|d| d.material == self)
      .unwrap_or_else(|| panic!("no tool material row for {self:?}"))
  }

  /// Durability of every tool of this material (Spec 6.2.1).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn durability(self) -> u16 {
    self.def().durability
  }

  /// Mining speed on the tool's own blocks (Spec 6.2.1).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn speed(self) -> f32 {
    self.def().speed
  }

  /// Enchantability of the material's tools and swords (Spec 6.1.4,
  /// 6.2.1).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn enchantability(self) -> u8 {
    self.def().enchantability
  }

  /// Attack damage bonus (Spec 6.2.1).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn attack_bonus(self) -> f32 {
    self.def().attack_bonus
  }

  /// Whether the material harvests a block of `tier` (Spec 6.2.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the material.
  pub fn can_harvest(self, tier: HarvestTier) -> bool {
    self.def().tier.reaches(tier)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
