//! Spec 10.9.2 (L4907-L4953): expected rows 7.
//!
//! One `StatusEffectDef` per `StatusEffect`; colours are ours (R21).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{EffectCategory, StatusEffect, StatusEffectDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// One row per status effect (Spec 10.9.2).
pub(crate) const STATUS_EFFECTS: &[StatusEffectDef] = &[
  // [L4922] Nausea: harmful, wobbling screen.
  StatusEffectDef {
    effect: StatusEffect::Nausea,
    category: EffectCategory::Harmful,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x6D7F3A),
    display_name: "Nausea",
  },
  // [L4923] Regeneration: beneficial, heals over time.
  StatusEffectDef {
    effect: StatusEffect::Regeneration,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0xE0457B),
    display_name: "Regeneration",
  },
  // [L4924] Resistance: beneficial, less damage.
  StatusEffectDef {
    effect: StatusEffect::Resistance,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x3D6FB8),
    display_name: "Resistance",
  },
  // [L4925] Fire Resistance: beneficial, immune to fire damage.
  StatusEffectDef {
    effect: StatusEffect::FireResistance,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0xF08A24),
    display_name: "Fire Resistance",
  },
  // [L4930] Hunger: harmful, drains food.
  StatusEffectDef {
    effect: StatusEffect::Hunger,
    category: EffectCategory::Harmful,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x7A5230),
    display_name: "Hunger",
  },
  // [L4931] Poison: harmful, magic damage over time.
  StatusEffectDef {
    effect: StatusEffect::Poison,
    category: EffectCategory::Harmful,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x4E9A2A),
    display_name: "Poison",
  },
  // [L4934] Absorption: beneficial, extra absorption hearts.
  StatusEffectDef {
    effect: StatusEffect::Absorption,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0xE6C229),
    display_name: "Absorption",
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
