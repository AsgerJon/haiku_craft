//! Trade pools of the smith professions: Armorer, Toolsmith, and
//! Weaponsmith (Spec 7.11.5, 8.7.2).
//!
//! Each row names the payment (`pay`) and the item the villager gives
//! (`gives`). Direction follows the buys and sells lists of 8.7.2, and
//! the count form: "6 Coal for 1 Emerald" is a purchase, and "Bell for 36
//! Emeralds" is a sale. Enchanted gear (L3154, L3155, L3231 to L3233,
//! L3239, L3240) is not built, so those rows are omitted; see the gap
//! notes in `catalog/trades.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, ItemKind, PriceMultiplier, ToolKind,
  ToolMaterial, Trade,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Emerald, the trade currency (L2796).
const EM: ItemKind = ItemKind::Emerald;

/// The ordinary price multiplier (L3135).
const ORD: PriceMultiplier = PriceMultiplier::Ordinary;

/// The equipment price multiplier, listed as "M0.2" (L3148).
const EQUIP: PriceMultiplier = PriceMultiplier::Equipment;

/// Armorer, levels 1 to 5 (L3150 to L3155). Levels 4 and 5 are enchanted
/// gear only, so they hold no row (a gap).
pub(crate) const ARMORER: [&[Trade]; 5] = [
  // [L3151] Coal 15 for 1 Emerald (U16, X2, M0.05); the iron armour
  // pieces are sold for emeralds (U12, M0.2). APPROX: the Diamond rows
  // are read as sales, as the armour list is.
  &[
    Trade::new(&[(ItemKind::Coal, 15)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(EM, 5)],
      (ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 1),
      12,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 9)],
      (
        ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
        1,
      ),
      12,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 7)],
      (
        ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
        1,
      ),
      12,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 4)],
      (ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 1),
      12,
      1,
      EQUIP,
    ),
  ],
  // [L3152] Iron Ingot 4 for 1 Emerald (U12, X10); Bell for 36 Emeralds
  // (U12, X5, M0.2); Chainmail Boots 1 Emerald, Leggings 3 Emeralds
  // (U12, X5, M0.2).
  &[
    Trade::new(&[(ItemKind::IronIngot, 4)], (EM, 1), 12, 10, ORD),
    Trade::new(
      &[(EM, 36)],
      (ItemKind::Block(BlockKind::Bell), 1),
      12,
      5,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Chainmail),
        1,
      ),
      12,
      5,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 3)],
      (
        ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Chainmail),
        1,
      ),
      12,
      5,
      EQUIP,
    ),
  ],
  // [L3153] Lava Bucket for 1 Emerald (U12, X20); Diamond for 1 Emerald
  // (X20, uses 4 by default); Chainmail Helmet 1 Emerald, Chestplate 4,
  // Shield 5 (U12, X10, M0.2).
  &[
    Trade::new(&[(EM, 1)], (ItemKind::LavaBucket, 1), 12, 20, ORD),
    Trade::new(&[(EM, 1)], (ItemKind::Diamond, 1), 4, 20, ORD),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Chainmail),
        1,
      ),
      12,
      10,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 4)],
      (
        ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Chainmail),
        1,
      ),
      12,
      10,
      EQUIP,
    ),
    Trade::new(&[(EM, 5)], (ItemKind::Shield, 1), 12, 10, EQUIP),
  ],
  // [L3154] enchanted Diamond Leggings and Boots: not built (a gap).
  &[],
  // [L3155] enchanted Diamond Helmet and Chestplate: not built (a gap).
  &[],
];

/// Toolsmith, levels 1 to 5 (L3228 to L3233). Enchanted tools are not
/// built, so the rows that name them are omitted.
pub(crate) const TOOLSMITH: [&[Trade]; 5] = [
  // [L3229] 15 Coal for 1 Emerald (U16, X2); Stone Axe, Shovel, Pickaxe,
  // or Hoe for 1 Emerald (U12, M0.2). APPROX: the four stone tools are
  // four rows, and the spec's random choice among them is not built.
  &[
    Trade::new(&[(ItemKind::Coal, 15)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone), 1),
      12,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Stone), 1),
      12,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Stone), 1),
      12,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Stone), 1),
      12,
      1,
      EQUIP,
    ),
  ],
  // [L3230] 4 Iron Ingots for 1 Emerald (X10); Bell 36 Emeralds (X5,
  // M0.2).
  &[
    Trade::new(&[(ItemKind::IronIngot, 4)], (EM, 1), 4, 10, ORD),
    Trade::new(
      &[(EM, 36)],
      (ItemKind::Block(BlockKind::Bell), 1),
      4,
      5,
      EQUIP,
    ),
  ],
  // [L3231] 30 Flint for 1 Emerald (X20); Diamond Hoe 4 Emeralds (U3,
  // X10, not enchanted). The enchanted iron tools are a gap.
  &[
    Trade::new(&[(ItemKind::Flint, 30)], (EM, 1), 4, 20, ORD),
    Trade::new(
      &[(EM, 4)],
      (ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond), 1),
      3,
      10,
      EQUIP,
    ),
  ],
  // [L3232] Diamond for 1 Emerald (X30). The enchanted Diamond Axe and
  // Shovel are a gap.
  &[Trade::new(&[(ItemKind::Diamond, 1)], (EM, 1), 4, 30, ORD)],
  // [L3233] enchanted Diamond Pickaxe: not built (a gap).
  &[],
];

/// Weaponsmith, levels 1 to 5 (L3235 to L3240). Enchanted weapons are not
/// built, so those rows are omitted.
pub(crate) const WEAPONSMITH: [&[Trade]; 5] = [
  // [L3236] 15 Coal for 1 Emerald (U16, X2); Iron Axe 3 Emeralds; the
  // enchanted Iron Sword is a gap.
  &[
    Trade::new(&[(ItemKind::Coal, 15)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(EM, 3)],
      (ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 1),
      4,
      1,
      ORD,
    ),
  ],
  // [L3237] 4 Iron Ingots for 1 Emerald (X10); Bell 36 Emeralds (X5).
  &[
    Trade::new(&[(ItemKind::IronIngot, 4)], (EM, 1), 4, 10, ORD),
    Trade::new(
      &[(EM, 36)],
      (ItemKind::Block(BlockKind::Bell), 1),
      4,
      5,
      ORD,
    ),
  ],
  // [L3238] 24 Flint for 1 Emerald (X20).
  &[Trade::new(&[(ItemKind::Flint, 24)], (EM, 1), 4, 20, ORD)],
  // [L3239] Diamond for 1 Emerald (X30); the enchanted Diamond Axe is a
  // gap.
  &[Trade::new(&[(ItemKind::Diamond, 1)], (EM, 1), 4, 30, ORD)],
  // [L3240] enchanted Diamond Sword: not built (a gap).
  &[],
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
