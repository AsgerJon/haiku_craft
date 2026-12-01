//! Spec 6.5.3 (L2558-L2570): expected rows 8.
//!
//! One `ArmorMaterialDef` per `ArmorMaterial`: multiplier, defense per
//! piece, toughness and knockback resistance per piece.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ArmorMaterial, ArmorMaterialDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The armor material table of Spec 6.5.3, one row per material.
pub(crate) const ARMOR_MATERIALS: &[ArmorMaterialDef] = &[
  // [L2563] Leather 5 / 1 / 3 / 2 / 1; toughness 0, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::Leather,
    durability_multiplier: 5,
    defense: [1, 3, 2, 1],
    toughness: 0.0,
    knockback_resistance: 0.0,
    enchantability: 15,
  },
  // [L2564] Copper 11 / 2 / 4 / 3 / 1; toughness 0, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::Copper,
    durability_multiplier: 11,
    defense: [2, 4, 3, 1],
    toughness: 0.0,
    knockback_resistance: 0.0,
    enchantability: 8,
  },
  // [L2565] Chainmail 15 / 2 / 5 / 4 / 1; toughness 0, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::Chainmail,
    durability_multiplier: 15,
    defense: [2, 5, 4, 1],
    toughness: 0.0,
    knockback_resistance: 0.0,
    enchantability: 12,
  },
  // [L2566] Iron 15 / 2 / 6 / 5 / 2; toughness 0, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::Iron,
    durability_multiplier: 15,
    defense: [2, 6, 5, 2],
    toughness: 0.0,
    knockback_resistance: 0.0,
    enchantability: 9,
  },
  // [L2567] Golden 7 / 2 / 5 / 3 / 1; toughness 0, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::Golden,
    durability_multiplier: 7,
    defense: [2, 5, 3, 1],
    toughness: 0.0,
    knockback_resistance: 0.0,
    enchantability: 25,
  },
  // [L2568] Diamond 33 / 3 / 8 / 6 / 3; toughness 2, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::Diamond,
    durability_multiplier: 33,
    defense: [3, 8, 6, 3],
    toughness: 2.0,
    knockback_resistance: 0.0,
    enchantability: 10,
  },
  // [L2569] Turtle Shell 25 / 2, helmet only; toughness 0, knockback 0.
  ArmorMaterialDef {
    material: ArmorMaterial::TurtleShell,
    durability_multiplier: 25,
    defense: [2, 0, 0, 0],
    toughness: 0.0,
    knockback_resistance: 0.0,
    enchantability: 9,
  },
  // [L2570] Netherite 37 / 3 / 8 / 6 / 3; toughness 3, knockback 0.1.
  ArmorMaterialDef {
    material: ArmorMaterial::Netherite,
    durability_multiplier: 37,
    defense: [3, 8, 6, 3],
    toughness: 3.0,
    knockback_resistance: 0.1,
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
