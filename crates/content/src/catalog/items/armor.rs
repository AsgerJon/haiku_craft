//! Spec 6.5 (L2550-L2584): expected rows 29.
//!
//! Kinds: `Armor(p, m)` for every `ArmorMaterial::has_piece` pair,
//! `use_kind: ItemUse::Equip(p)`, `max_damage` from 6.5.4, Chainmail
//! Uncommon, Netherite fire resistant (L2584).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ArmorMaterial, ArmorPiece, ItemKind, ItemUse, Rarity};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Armor rows of Spec 6.5 (L2550-L2584), one per worn piece.
pub(crate) const ARMOR: &[ItemRow] = &[
  // [L2575] Leather Helmet, durability 55.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
    name: "leather_helmet",
    display_name: "Leather Helmet",
    max_stack: 1,
    max_damage: 55,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2575] Leather Chestplate, durability 80.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
    name: "leather_chestplate",
    display_name: "Leather Chestplate",
    max_stack: 1,
    max_damage: 80,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2575] Leather Leggings, durability 75.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Leather),
    name: "leather_leggings",
    display_name: "Leather Leggings",
    max_stack: 1,
    max_damage: 75,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2575] Leather Boots, durability 65.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather),
    name: "leather_boots",
    display_name: "Leather Boots",
    max_stack: 1,
    max_damage: 65,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
  },
  // [L2576] Copper Helmet, durability 121.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Copper),
    name: "copper_helmet",
    display_name: "Copper Helmet",
    max_stack: 1,
    max_damage: 121,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2576] Copper Chestplate, durability 176.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Copper),
    name: "copper_chestplate",
    display_name: "Copper Chestplate",
    max_stack: 1,
    max_damage: 176,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2576] Copper Leggings, durability 165.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Copper),
    name: "copper_leggings",
    display_name: "Copper Leggings",
    max_stack: 1,
    max_damage: 165,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2576] Copper Boots, durability 143.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Copper),
    name: "copper_boots",
    display_name: "Copper Boots",
    max_stack: 1,
    max_damage: 143,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
  },
  // [L2577][L2584] Chainmail Helmet, durability 165, Uncommon.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Chainmail),
    name: "chainmail_helmet",
    display_name: "Chainmail Helmet",
    max_stack: 1,
    max_damage: 165,
    rarity: Rarity::Uncommon,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2577][L2584] Chainmail Chestplate, durability 240, Uncommon.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Chainmail),
    name: "chainmail_chestplate",
    display_name: "Chainmail Chestplate",
    max_stack: 1,
    max_damage: 240,
    rarity: Rarity::Uncommon,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2577][L2584] Chainmail Leggings, durability 225, Uncommon.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Chainmail),
    name: "chainmail_leggings",
    display_name: "Chainmail Leggings",
    max_stack: 1,
    max_damage: 225,
    rarity: Rarity::Uncommon,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2577][L2584] Chainmail Boots, durability 195, Uncommon.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Chainmail),
    name: "chainmail_boots",
    display_name: "Chainmail Boots",
    max_stack: 1,
    max_damage: 195,
    rarity: Rarity::Uncommon,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
  },
  // [L2578] Iron Helmet, durability 165.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
    name: "iron_helmet",
    display_name: "Iron Helmet",
    max_stack: 1,
    max_damage: 165,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2578] Iron Chestplate, durability 240.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
    name: "iron_chestplate",
    display_name: "Iron Chestplate",
    max_stack: 1,
    max_damage: 240,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2578] Iron Leggings, durability 225.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
    name: "iron_leggings",
    display_name: "Iron Leggings",
    max_stack: 1,
    max_damage: 225,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2578] Iron Boots, durability 195.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron),
    name: "iron_boots",
    display_name: "Iron Boots",
    max_stack: 1,
    max_damage: 195,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
  },
  // [L2579] Golden Helmet, durability 77.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden),
    name: "golden_helmet",
    display_name: "Golden Helmet",
    max_stack: 1,
    max_damage: 77,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2579] Golden Chestplate, durability 112.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Golden),
    name: "golden_chestplate",
    display_name: "Golden Chestplate",
    max_stack: 1,
    max_damage: 112,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2579] Golden Leggings, durability 105.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Golden),
    name: "golden_leggings",
    display_name: "Golden Leggings",
    max_stack: 1,
    max_damage: 105,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2579] Golden Boots, durability 91.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Golden),
    name: "golden_boots",
    display_name: "Golden Boots",
    max_stack: 1,
    max_damage: 91,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
  },
  // [L2580] Diamond Helmet, durability 363.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond),
    name: "diamond_helmet",
    display_name: "Diamond Helmet",
    max_stack: 1,
    max_damage: 363,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2580] Diamond Chestplate, durability 528.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond),
    name: "diamond_chestplate",
    display_name: "Diamond Chestplate",
    max_stack: 1,
    max_damage: 528,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2580] Diamond Leggings, durability 495.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Diamond),
    name: "diamond_leggings",
    display_name: "Diamond Leggings",
    max_stack: 1,
    max_damage: 495,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2580] Diamond Boots, durability 429.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond),
    name: "diamond_boots",
    display_name: "Diamond Boots",
    max_stack: 1,
    max_damage: 429,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
  },
  // [L2581] Turtle Shell Helmet, durability 275; helmet only.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::TurtleShell),
    name: "turtle_shell_helmet",
    display_name: "Turtle Shell Helmet",
    max_stack: 1,
    max_damage: 275,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2582][L2584] Netherite Helmet, durability 407, fire resistant.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Netherite),
    name: "netherite_helmet",
    display_name: "Netherite Helmet",
    max_stack: 1,
    max_damage: 407,
    fire_resistant: true,
    use_kind: ItemUse::Equip(ArmorPiece::Helmet),
    ..ItemRow::BASE
  },
  // [L2582][L2584] Netherite Chestplate, durability 592, fire resistant.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Netherite),
    name: "netherite_chestplate",
    display_name: "Netherite Chestplate",
    max_stack: 1,
    max_damage: 592,
    fire_resistant: true,
    use_kind: ItemUse::Equip(ArmorPiece::Chestplate),
    ..ItemRow::BASE
  },
  // [L2582][L2584] Netherite Leggings, durability 555, fire resistant.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Netherite),
    name: "netherite_leggings",
    display_name: "Netherite Leggings",
    max_stack: 1,
    max_damage: 555,
    fire_resistant: true,
    use_kind: ItemUse::Equip(ArmorPiece::Leggings),
    ..ItemRow::BASE
  },
  // [L2582][L2584] Netherite Boots, durability 481, fire resistant.
  ItemRow {
    kind: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Netherite),
    name: "netherite_boots",
    display_name: "Netherite Boots",
    max_stack: 1,
    max_damage: 481,
    fire_resistant: true,
    use_kind: ItemUse::Equip(ArmorPiece::Boots),
    ..ItemRow::BASE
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
