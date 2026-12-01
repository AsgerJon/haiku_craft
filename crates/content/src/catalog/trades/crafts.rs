//! Trade pools of the craft professions: Cartographer, Cleric, Fletcher,
//! and Leatherworker (Spec 7.11.5, 8.7.2).
//!
//! Each row names the payment (`pay`) and the item the villager gives
//! (`gives`), with the direction of 8.7.2 and the count form. Rows that
//! name a Map, a Compass, a Clock, a Banner, a Crossbow, a Tipped Arrow,
//! an Item Frame, a Saddle, or an enchanted item are omitted, because
//! those items are not built. The leather armour of the Leatherworker is
//! listed undyed, since the random dye (L3199) is not built.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, FoodKind, ItemKind, PriceMultiplier,
  Trade,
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

/// Cartographer, levels 1 to 5 (L3164 to L3169). Levels 3 to 5 hold only
/// the Map, Compass, Item Frame, and Banner rows, which are not built.
pub(crate) const CARTOGRAPHER: [&[Trade]; 5] = [
  // [L3165] 24 Paper for 1 Emerald (U12, X2). The 7 Emeralds for a Map is
  // a gap.
  &[Trade::new(&[(ItemKind::Paper, 24)], (EM, 1), 12, 2, ORD)],
  // [L3166] 11 Glass Panes for 1 Emerald (U12, X10). The explorer maps are
  // a gap: they need a village type (L3122) and a Map item.
  &[Trade::new(
    &[(ItemKind::Block(BlockKind::GlassPane), 11)],
    (EM, 1),
    12,
    10,
    ORD,
  )],
  // [L3167] Compass and the three map rows: not built (a gap).
  &[],
  // [L3168] Item Frame and the village Banner rows: not built (a gap).
  &[],
  // [L3169] Globe Banner Pattern and Woodland Mansion Map: not built.
  &[],
];

/// Cleric, levels 1 to 5 (L3171 to L3176).
pub(crate) const CLERIC: [&[Trade]; 5] = [
  // [L3172] 32 Rotten Flesh for 1 Emerald (U16, X2); 1 Emerald for 2
  // Redstone (U12).
  &[
    Trade::new(
      &[(ItemKind::Food(FoodKind::RottenFlesh), 32)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(&[(EM, 1)], (ItemKind::Redstone, 2), 12, 1, ORD),
  ],
  // [L3173] 3 Gold Ingots for 1 Emerald (U12, X10); 1 Emerald for 1
  // Lapis Lazuli (U12, X5).
  &[
    Trade::new(&[(ItemKind::GoldIngot, 3)], (EM, 1), 12, 10, ORD),
    Trade::new(&[(EM, 1)], (ItemKind::LapisLazuli, 1), 12, 5, ORD),
  ],
  // [L3174] 2 Rabbit Feet for 1 Emerald (uses 4, X20); 4 Emeralds for 1
  // Glowstone (uses 4, X10).
  &[
    Trade::new(&[(ItemKind::RabbitFoot, 2)], (EM, 1), 4, 20, ORD),
    Trade::new(
      &[(EM, 4)],
      (ItemKind::Block(BlockKind::Glowstone), 1),
      4,
      10,
      ORD,
    ),
  ],
  // [L3175] 4 Turtle Scutes for 1 Emerald (X30); 9 Glass Bottles for 1
  // Emerald (X30); 5 Emeralds for 1 Ender Pearl (X15). Pick 2 of 3.
  &[
    Trade::new(&[(ItemKind::TurtleScute, 4)], (EM, 1), 4, 30, ORD),
    Trade::new(&[(ItemKind::GlassBottle, 9)], (EM, 1), 4, 30, ORD),
    Trade::new(&[(EM, 5)], (ItemKind::EnderPearl, 1), 4, 15, ORD),
  ],
  // [L3176] 22 Nether Wart for 1 Emerald (X30); 3 Emeralds for 1 Bottle
  // o' Enchanting (X30).
  &[
    Trade::new(&[(ItemKind::NetherWart, 22)], (EM, 1), 4, 30, ORD),
    Trade::new(&[(EM, 3)], (ItemKind::ExperienceBottle, 1), 4, 30, ORD),
  ],
];

/// Fletcher, levels 1 to 5 (L3192 to L3197).
pub(crate) const FLETCHER: [&[Trade]; 5] = [
  // [L3193] 32 Sticks for 1 Emerald (U16, X2); 1 Emerald for 16 Arrows
  // (U12); 10 Gravel plus 1 Emerald for 10 Flint (U12).
  &[
    Trade::new(&[(ItemKind::Stick, 32)], (EM, 1), 16, 2, ORD),
    Trade::new(&[(EM, 1)], (ItemKind::Arrow, 16), 12, 1, ORD),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Gravel), 10), (EM, 1)],
      (ItemKind::Flint, 10),
      12,
      1,
      ORD,
    ),
  ],
  // [L3194] 26 Flint for 1 Emerald (X10); 2 Emeralds for a Bow (X5).
  &[
    Trade::new(&[(ItemKind::Flint, 26)], (EM, 1), 4, 10, ORD),
    Trade::new(&[(EM, 2)], (ItemKind::Bow, 1), 4, 5, ORD),
  ],
  // [L3195] 14 String for 1 Emerald (U16, X20). The Crossbow is a gap.
  &[Trade::new(&[(ItemKind::String, 14)], (EM, 1), 16, 20, ORD)],
  // [L3196] 24 Feathers for 1 Emerald (U16, X30). The enchanted Bow is a
  // gap.
  &[Trade::new(&[(ItemKind::Feather, 24)], (EM, 1), 16, 30, ORD)],
  // [L3197] 8 Tripwire Hooks for 1 Emerald (X30). The enchanted Crossbow
  // and the Tipped Arrows are a gap.
  &[Trade::new(
    &[(ItemKind::Block(BlockKind::TripwireHook), 8)],
    (EM, 1),
    4,
    30,
    ORD,
  )],
];

/// Leatherworker, levels 1 to 5 (L3199 to L3204). Its armour is M0.2
/// (L3199), and the leather is undyed (a gap, see the module note).
pub(crate) const LEATHERWORKER: [&[Trade]; 5] = [
  // [L3200] 6 Leather for 1 Emerald (U16, X2); Leather Leggings 3
  // Emeralds; Leather Chestplate 7 Emeralds (U12).
  &[
    Trade::new(&[(ItemKind::Leather, 6)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(EM, 3)],
      (
        ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Leather),
        1,
      ),
      4,
      1,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 7)],
      (
        ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
        1,
      ),
      12,
      1,
      EQUIP,
    ),
  ],
  // [L3201] 26 Flint for 1 Emerald (X10); Leather Helmet 5 Emeralds and
  // Boots 4 Emeralds (X5).
  &[
    Trade::new(&[(ItemKind::Flint, 26)], (EM, 1), 4, 10, ORD),
    Trade::new(
      &[(EM, 5)],
      (
        ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
        1,
      ),
      4,
      5,
      EQUIP,
    ),
    Trade::new(
      &[(EM, 4)],
      (
        ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather),
        1,
      ),
      4,
      5,
      EQUIP,
    ),
  ],
  // [L3202] 9 Rabbit Hide for 1 Emerald (X20); Leather Chestplate 7
  // Emeralds.
  &[
    Trade::new(&[(ItemKind::RabbitHide, 9)], (EM, 1), 4, 20, ORD),
    Trade::new(
      &[(EM, 7)],
      (
        ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
        1,
      ),
      4,
      1,
      EQUIP,
    ),
  ],
  // [L3203] 4 Turtle Scutes for 1 Emerald (X30). The Leather Horse Armor
  // is a gap.
  &[Trade::new(
    &[(ItemKind::TurtleScute, 4)],
    (EM, 1),
    4,
    30,
    ORD,
  )],
  // [L3204] Saddle 6 Emeralds (X30): a gap. Leather Helmet 5 Emeralds
  // (X5).
  &[Trade::new(
    &[(EM, 5)],
    (
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
      1,
    ),
    4,
    5,
    EQUIP,
  )],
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
