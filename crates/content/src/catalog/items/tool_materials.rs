//! Spec 6.2.1, 6.2.2 (L2400-L2418): expected rows 7.
//!
//! One `ToolMaterialDef` per `ToolMaterial`: durability, speed, attack
//! bonus, and highest harvest tier.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{HarvestTier, ToolMaterial, ToolMaterialDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seven tool material rows (Spec 6.2.1, 6.2.2).
pub(crate) const TOOL_MATERIALS: &[ToolMaterialDef] = &[
  // [L2405][L2415] Wood: durability 59, tier None.
  ToolMaterialDef {
    material: ToolMaterial::Wood,
    durability: 59,
    speed: 2.0,
    attack_bonus: 0.0,
    tier: HarvestTier::None,
    enchantability: 15,
  },
  // [L2406][L2416] Stone: durability 131, tier Stone.
  ToolMaterialDef {
    material: ToolMaterial::Stone,
    durability: 131,
    speed: 4.0,
    attack_bonus: 1.0,
    tier: HarvestTier::Stone,
    enchantability: 5,
  },
  // [L2407][L2416] Copper: durability 190, tier Stone.
  ToolMaterialDef {
    material: ToolMaterial::Copper,
    durability: 190,
    speed: 5.0,
    attack_bonus: 1.0,
    tier: HarvestTier::Stone,
    enchantability: 13,
  },
  // [L2408][L2417] Iron: durability 250, tier Iron.
  ToolMaterialDef {
    material: ToolMaterial::Iron,
    durability: 250,
    speed: 6.0,
    attack_bonus: 2.0,
    tier: HarvestTier::Iron,
    enchantability: 14,
  },
  // [L2410][L2415] Gold: durability 32, tier None.
  ToolMaterialDef {
    material: ToolMaterial::Gold,
    durability: 32,
    speed: 12.0,
    attack_bonus: 0.0,
    tier: HarvestTier::None,
    enchantability: 22,
  },
  // [L2409][L2418] Diamond: durability 1561, tier Diamond.
  ToolMaterialDef {
    material: ToolMaterial::Diamond,
    durability: 1561,
    speed: 8.0,
    attack_bonus: 3.0,
    tier: HarvestTier::Diamond,
    enchantability: 10,
  },
  // [L2411][L2418] Netherite: durability 2031, tier Diamond.
  ToolMaterialDef {
    material: ToolMaterial::Netherite,
    durability: 2031,
    speed: 9.0,
    attack_bonus: 4.0,
    tier: HarvestTier::Diamond,
    enchantability: 15,
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
