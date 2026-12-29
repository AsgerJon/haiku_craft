//! Spec 10.9.2 (L4907-L4953): expected rows 28 (16, the 7 of R547, the 1
//! of R575, the 3 of R596 and the 1 of R678).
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
  // [L4913] Speed: beneficial, movement speed +20 percent per level.
  StatusEffectDef {
    effect: StatusEffect::Speed,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x3FA7D6),
    display_name: "Speed",
  },
  // [L4914] Slowness: harmful, movement speed -15 percent per level.
  StatusEffectDef {
    effect: StatusEffect::Slowness,
    category: EffectCategory::Harmful,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x4A5A78),
    display_name: "Slowness",
  },
  // [L4917] Strength: beneficial, attack damage +3 per level.
  StatusEffectDef {
    effect: StatusEffect::Strength,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0xB0302A),
    display_name: "Strength",
  },
  // [L4918] Weakness: harmful, attack damage -4 per level.
  StatusEffectDef {
    effect: StatusEffect::Weakness,
    category: EffectCategory::Harmful,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x5B5B5B),
    display_name: "Weakness",
  },
  // [L4921] Jump Boost: beneficial, jump power and safe fall per level.
  StatusEffectDef {
    effect: StatusEffect::JumpBoost,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x5FD35A),
    display_name: "Jump Boost",
  },
  // [L4929] Night Vision: beneficial, see in the dark.
  StatusEffectDef {
    effect: StatusEffect::NightVision,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x2B3FA8),
    display_name: "Night Vision",
  },
  // [L4927] Invisibility: beneficial, hidden from sight.
  StatusEffectDef {
    effect: StatusEffect::Invisibility,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x9AA3B0),
    display_name: "Invisibility",
  },
  // [L4919] Instant Health: beneficial, heals at once, harms undead.
  StatusEffectDef {
    effect: StatusEffect::InstantHealth,
    category: EffectCategory::Beneficial,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0xE8404C),
    display_name: "Instant Health",
  },
  // [L4920] Instant Damage: harmful, magic damage at once, heals undead.
  StatusEffectDef {
    effect: StatusEffect::InstantDamage,
    category: EffectCategory::Harmful,
    // APPROX: the spec lists no colour (L4909), own palette (R21).
    color: Rgb::from_hex(0x6E1F3A),
    display_name: "Instant Damage",
  },
  // [R547] Water Breathing: beneficial. APPROX: the potion spec lists
  // no colour, so this is own palette.
  StatusEffectDef {
    effect: StatusEffect::WaterBreathing,
    category: EffectCategory::Beneficial,
    color: Rgb::from_hex(0x2E5299),
    display_name: "Water Breathing",
  },
  // [R547] Slow Falling: beneficial. APPROX colour, own palette.
  StatusEffectDef {
    effect: StatusEffect::SlowFalling,
    category: EffectCategory::Beneficial,
    color: Rgb::from_hex(0xF7F8E0),
    display_name: "Slow Falling",
  },
  // [R547] Luck: beneficial. APPROX colour, own palette.
  StatusEffectDef {
    effect: StatusEffect::Luck,
    category: EffectCategory::Beneficial,
    color: Rgb::from_hex(0x339900),
    display_name: "Luck",
  },
  // [R547] Wind Charged: APPROX neutral (the potion spec gives no
  // category); colour own palette.
  StatusEffectDef {
    effect: StatusEffect::WindCharged,
    category: EffectCategory::Neutral,
    color: Rgb::from_hex(0xBDC9FF),
    display_name: "Wind Charged",
  },
  // [R547] Weaving: APPROX neutral; colour own palette.
  StatusEffectDef {
    effect: StatusEffect::Weaving,
    category: EffectCategory::Neutral,
    color: Rgb::from_hex(0x78695A),
    display_name: "Weaving",
  },
  // [R547] Oozing: APPROX neutral; colour own palette.
  StatusEffectDef {
    effect: StatusEffect::Oozing,
    category: EffectCategory::Neutral,
    color: Rgb::from_hex(0x99FFA3),
    display_name: "Oozing",
  },
  // [R547] Infested: APPROX neutral; colour own palette.
  StatusEffectDef {
    effect: StatusEffect::Infested,
    category: EffectCategory::Neutral,
    color: Rgb::from_hex(0x8C9B8C),
    display_name: "Infested",
  },
  // [R575] Hero of the Village (villager document, 9.4 and 10.3):
  // beneficial, since villagers sell cheaper and give things. APPROX
  // colour, own palette.
  StatusEffectDef {
    effect: StatusEffect::HeroOfTheVillage,
    category: EffectCategory::Beneficial,
    color: Rgb::from_hex(0x3FB04A),
    display_name: "Hero of the Village",
  },
  // [R596] Saturation: helpful (suspicious stew document, 5). APPROX
  // colour, own palette.
  StatusEffectDef {
    effect: StatusEffect::Saturation,
    category: EffectCategory::Beneficial,
    color: Rgb::from_hex(0xE39A2D),
    display_name: "Saturation",
  },
  // [R596] Blindness: harmful (suspicious stew document, 5). APPROX
  // colour, own palette.
  StatusEffectDef {
    effect: StatusEffect::Blindness,
    category: EffectCategory::Harmful,
    color: Rgb::from_hex(0x26262E),
    display_name: "Blindness",
  },
  // [R596] Wither: harmful (suspicious stew document, 5). APPROX colour,
  // own palette.
  StatusEffectDef {
    effect: StatusEffect::Wither,
    category: EffectCategory::Harmful,
    color: Rgb::from_hex(0x4A3A3C),
    display_name: "Wither",
  },
  // [L4915] [R678] Haste: beneficial, attack speed +10 percent and mining
  // speed +20 percent per level. APPROX colour, own palette.
  StatusEffectDef {
    effect: StatusEffect::Haste,
    category: EffectCategory::Beneficial,
    color: Rgb::from_hex(0xD9B24A),
    display_name: "Haste",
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
