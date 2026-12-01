//! Trade pools of the food professions: Butcher, Farmer, and Fisherman
//! (Spec 7.11.5, 8.7.2).
//!
//! Each row names the payment (`pay`) and the item the villager gives
//! (`gives`), with the direction of 8.7.2 (buys and sells) and the count
//! form. A listed alternative is its own row. The Suspicious Stew (L3182),
//! the Cod Bucket (L3186), the enchanted Fishing Rod (L3188), and the Boat
//! (L3190) are not built, so their rows are omitted.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, FoodKind, ItemKind, PriceMultiplier, Trade};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Emerald, the trade currency (L2796).
const EM: ItemKind = ItemKind::Emerald;

/// The ordinary price multiplier (L3135).
const ORD: PriceMultiplier = PriceMultiplier::Ordinary;

/// Butcher, levels 1 to 5 (L3157 to L3162).
pub(crate) const BUTCHER: [&[Trade]; 5] = [
  // [L3158] Chicken 14, Porkchop 7, Rabbit 4 each for 1 Emerald (U16,
  // X2); Emerald for 1 Rabbit Stew (U12).
  &[
    Trade::new(
      &[(ItemKind::Food(FoodKind::Chicken), 14)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Porkchop), 7)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Rabbit), 4)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Food(FoodKind::RabbitStew), 1),
      12,
      1,
      ORD,
    ),
  ],
  // [L3159] Coal 15 for 1 Emerald (U16, X2); 1 Emerald for 5 Cooked
  // Porkchop or 8 Cooked Chicken (U16, X5).
  &[
    Trade::new(&[(ItemKind::Coal, 15)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Food(FoodKind::CookedPorkchop), 5),
      16,
      5,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Food(FoodKind::CookedChicken), 8),
      16,
      5,
      ORD,
    ),
  ],
  // [L3160] Mutton 7 or Beef 10 for 1 Emerald (U16, X20).
  &[
    Trade::new(
      &[(ItemKind::Food(FoodKind::Mutton), 7)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Beef), 10)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
  ],
  // [L3161] 10 Dried Kelp Blocks for 1 Emerald (U12, X30).
  &[Trade::new(
    &[(ItemKind::Block(BlockKind::DriedKelpBlock), 10)],
    (EM, 1),
    12,
    30,
    ORD,
  )],
  // [L3162] 10 Sweet Berries for 1 Emerald (U12, X30).
  &[Trade::new(
    &[(ItemKind::Food(FoodKind::SweetBerries), 10)],
    (EM, 1),
    12,
    30,
    ORD,
  )],
];

/// Farmer, levels 1 to 5 (L3178 to L3183).
pub(crate) const FARMER: [&[Trade]; 5] = [
  // [L3179] Wheat 20, Potato 26, Carrot 22, Beetroot 15 each for 1
  // Emerald (U16, X2); 1 Emerald for 6 Bread (U16).
  &[
    Trade::new(&[(ItemKind::Wheat, 20)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Potato), 26)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Carrot), 22)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Beetroot), 15)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(&[(EM, 1)], (ItemKind::Food(FoodKind::Bread), 6), 16, 1, ORD),
  ],
  // [L3180] 6 Pumpkins for 1 Emerald (U12, X10); 1 Emerald for 4 Pumpkin
  // Pie (U12, X5); 1 Emerald for 4 Apples (U16, X5).
  &[
    Trade::new(
      &[(ItemKind::Block(BlockKind::Pumpkin), 6)],
      (EM, 1),
      12,
      10,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Food(FoodKind::PumpkinPie), 4),
      12,
      5,
      ORD,
    ),
    Trade::new(&[(EM, 1)], (ItemKind::Food(FoodKind::Apple), 4), 16, 5, ORD),
  ],
  // [L3181] 3 Emeralds for 18 Cookies (U12, X10); 4 Melons for 1 Emerald
  // (U12, X20).
  &[
    Trade::new(
      &[(EM, 3)],
      (ItemKind::Food(FoodKind::Cookie), 18),
      12,
      10,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Melon), 4)],
      (EM, 1),
      12,
      20,
      ORD,
    ),
  ],
  // [L3182] 3 Emeralds for a Cake (U12, X15). The Suspicious Stew with a
  // random effect is not built (a gap).
  &[Trade::new(
    &[(EM, 3)],
    (ItemKind::Block(BlockKind::Cake), 1),
    12,
    15,
    ORD,
  )],
  // [L3183] 3 Emeralds for 3 Golden Carrots (uses 4, X1, by default);
  // 4 Emeralds for 3 Glistering Melon Slices (U12, X30).
  &[
    Trade::new(
      &[(EM, 3)],
      (ItemKind::Food(FoodKind::GoldenCarrot), 3),
      4,
      1,
      ORD,
    ),
    Trade::new(&[(EM, 4)], (ItemKind::GlisteringMelonSlice, 3), 12, 30, ORD),
  ],
];

/// Fisherman, levels 1 to 5 (L3185 to L3190).
pub(crate) const FISHERMAN: [&[Trade]; 5] = [
  // [L3186] 20 String for 1 Emerald (uses 4, X1, by default); 10 Coal
  // for 1 Emerald (U16, X2); 6 Raw Cod plus 1 Emerald for 6 Cooked Cod
  // (U16). The Cod Bucket is a gap.
  &[
    Trade::new(&[(ItemKind::String, 20)], (EM, 1), 4, 1, ORD),
    Trade::new(&[(ItemKind::Coal, 10)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Cod), 6), (EM, 1)],
      (ItemKind::Food(FoodKind::CookedCod), 6),
      16,
      1,
      ORD,
    ),
  ],
  // [L3187] 15 Cod for 1 Emerald (U16, X10); 6 Salmon plus 1 Emerald for
  // 6 Cooked Salmon (U16, X5); 2 Emeralds for a Campfire (U12, X5).
  &[
    Trade::new(&[(ItemKind::Food(FoodKind::Cod), 15)], (EM, 1), 16, 10, ORD),
    Trade::new(
      &[(ItemKind::Food(FoodKind::Salmon), 6), (EM, 1)],
      (ItemKind::Food(FoodKind::CookedSalmon), 6),
      16,
      5,
      ORD,
    ),
    Trade::new(
      &[(EM, 2)],
      (ItemKind::Block(BlockKind::Campfire), 1),
      12,
      5,
      ORD,
    ),
  ],
  // [L3188] 13 Salmon for 1 Emerald (U16, X20). The enchanted Fishing Rod
  // is a gap.
  &[Trade::new(
    &[(ItemKind::Food(FoodKind::Salmon), 13)],
    (EM, 1),
    16,
    20,
    ORD,
  )],
  // [L3189] 6 Tropical Fish for 1 Emerald (U12, X30).
  &[Trade::new(
    &[(ItemKind::Food(FoodKind::TropicalFish), 6)],
    (EM, 1),
    12,
    30,
    ORD,
  )],
  // [L3190] 4 Pufferfish for 1 Emerald (uses 4, X30, by default). The Boat
  // for each wood is a gap.
  &[Trade::new(
    &[(ItemKind::Food(FoodKind::Pufferfish), 4)],
    (EM, 1),
    4,
    30,
    ORD,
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
