//! ToolMaterialDef: one row of the tool material table (Spec 6.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{HarvestTier, ToolMaterial};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The numbers of one tool material (L2403-L2411)(L2415-L2418).
///
/// Rows live in catalog/items/tool_materials.rs and back the
/// `ToolMaterial` methods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolMaterialDef {
  /// The material.
  pub material: ToolMaterial,
  /// Durability of every tool of this material (L2503).
  pub durability: u16,
  /// Mining speed on the tool's own blocks.
  pub speed: f32,
  /// Attack damage bonus.
  pub attack_bonus: f32,
  /// The highest tier the material harvests (L2415-L2418).
  pub tier: HarvestTier,
  /// Enchantability of the material's tools and swords (L2405-L2411).
  pub enchantability: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
