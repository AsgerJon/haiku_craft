//! Trade pools of the library, mason, and shepherd professions: Librarian,
//! Mason, and Shepherd (Spec 7.11.5, 8.7.2).
//!
//! Each row names the payment (`pay`) and the item the villager gives
//! (`gives`), with the direction of 8.7.2 and the count form. Enchanted
//! books (L3209, L3211 and the book price at L3212), the Writable Book,
//! the Clock, the Compass, the Terracotta of 16 colours, the Wool and
//! Carpet of any colour, the Bed and Banner of any colour, and the
//! Painting are not built, so their rows are omitted. A row for a named
//! colour is kept, as the spec names it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BlockKind, DyeColor, ItemKind, PriceMultiplier, RockKind, Trade,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Emerald, the trade currency (L2796).
const EM: ItemKind = ItemKind::Emerald;

/// The ordinary price multiplier (L3135).
const ORD: PriceMultiplier = PriceMultiplier::Ordinary;

/// Librarian, levels 1 to 5 (L3206 to L3211).
pub(crate) const LIBRARIAN: [&[Trade]; 5] = [
  // [L3207] 24 Paper for 1 Emerald (U16, X2); Bookshelf 9 Emeralds. The
  // Enchanted Book is a gap.
  &[
    Trade::new(&[(ItemKind::Paper, 24)], (EM, 1), 16, 2, ORD),
    Trade::new(
      &[(EM, 9)],
      (ItemKind::Block(BlockKind::Bookshelf), 1),
      4,
      1,
      ORD,
    ),
  ],
  // [L3208] 4 Books for 1 Emerald (X10); Lantern 1 Emerald (X5). The
  // Enchanted Book is a gap.
  &[
    Trade::new(&[(ItemKind::Book, 4)], (EM, 1), 4, 10, ORD),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Block(BlockKind::Lantern), 1),
      4,
      5,
      ORD,
    ),
  ],
  // [L3209] 5 Ink Sacs for 1 Emerald (X20); 1 Emerald for 4 Glass (X10).
  // The Enchanted Book is a gap.
  &[
    Trade::new(&[(ItemKind::InkSac, 5)], (EM, 1), 4, 20, ORD),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Block(BlockKind::Glass), 4),
      4,
      10,
      ORD,
    ),
  ],
  // [L3210] 2 Writable Books, Clock, and Compass rows: not built (a gap).
  &[],
  // [L3211] Red Candle or Yellow Candle for 3 Emeralds (X30); both are
  // offered.
  &[
    Trade::new(
      &[(EM, 3)],
      (ItemKind::Block(BlockKind::DyedCandle(DyeColor::Red)), 1),
      4,
      30,
      ORD,
    ),
    Trade::new(
      &[(EM, 3)],
      (ItemKind::Block(BlockKind::DyedCandle(DyeColor::Yellow)), 1),
      4,
      30,
      ORD,
    ),
  ],
];

/// Mason, levels 1 to 5 (L3214 to L3219).
pub(crate) const MASON: [&[Trade]; 5] = [
  // [L3215] 10 Clay Balls for 1 Emerald (U16, X2); 1 Emerald for 10 Bricks
  // (U16).
  &[
    Trade::new(&[(ItemKind::ClayBall, 10)], (EM, 1), 16, 2, ORD),
    Trade::new(&[(EM, 1)], (ItemKind::Brick, 10), 16, 1, ORD),
  ],
  // [L3216] 20 Stone for 1 Emerald (X10); 1 Emerald for 4 Chiseled Stone
  // Bricks (X5), all U16.
  &[
    Trade::new(
      &[(ItemKind::Block(BlockKind::Rock(RockKind::Stone)), 20)],
      (EM, 1),
      16,
      10,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Block(BlockKind::Rock(RockKind::ChiseledStoneBricks)),
        4,
      ),
      16,
      5,
      ORD,
    ),
  ],
  // [L3217] 16 Granite, Andesite, or Diorite for 1 Emerald (U16, X20); 1
  // Emerald for 4 Dripstone Block, Polished Andesite, Polished Diorite, or
  // Polished Granite (U16, X10). Each named alternative is its own row.
  &[
    Trade::new(
      &[(ItemKind::Block(BlockKind::Rock(RockKind::Granite)), 16)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Rock(RockKind::Andesite)), 16)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Rock(RockKind::Diorite)), 16)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Block(BlockKind::Rock(RockKind::DripstoneBlock)),
        4,
      ),
      16,
      10,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Block(BlockKind::Rock(RockKind::PolishedAndesite)),
        4,
      ),
      16,
      10,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Block(BlockKind::Rock(RockKind::PolishedDiorite)),
        4,
      ),
      16,
      10,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (
        ItemKind::Block(BlockKind::Rock(RockKind::PolishedGranite)),
        4,
      ),
      16,
      10,
      ORD,
    ),
  ],
  // [L3218] 12 Quartz for 1 Emerald (X30). The 1 Emerald for a Terracotta
  // of any of 16 colours (U12, X15) is a gap.
  &[Trade::new(
    &[(ItemKind::NetherQuartz, 12)],
    (EM, 1),
    4,
    30,
    ORD,
  )],
  // [L3219] Quartz Pillar or Quartz Block for 1 Emerald (U12, X30).
  &[
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Block(BlockKind::Rock(RockKind::QuartzPillar)), 1),
      12,
      30,
      ORD,
    ),
    Trade::new(
      &[(EM, 1)],
      (ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)), 1),
      12,
      30,
      ORD,
    ),
  ],
];

/// Shepherd, levels 1 to 5 (L3221 to L3226). Its colour-of-any-colour
/// rows (the Wool, Carpet, Bed, and Banner) are a gap.
pub(crate) const SHEPHERD: [&[Trade]; 5] = [
  // [L3222] 18 White, Brown, Gray, or Black Wool for 1 Emerald (U16, X2),
  // each colour its own row; Shears 2 Emeralds.
  &[
    Trade::new(
      &[(ItemKind::Block(BlockKind::Wool(DyeColor::White)), 18)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Wool(DyeColor::Brown)), 18)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Wool(DyeColor::Gray)), 18)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Block(BlockKind::Wool(DyeColor::Black)), 18)],
      (EM, 1),
      16,
      2,
      ORD,
    ),
    Trade::new(&[(EM, 2)], (ItemKind::Shears, 1), 4, 1, ORD),
  ],
  // [L3223] 12 dye (White, Gray, Black, Light Blue, Lime) for 1 Emerald
  // (U16, X10). The 1 Emerald for 1 Wool or 4 Carpets is a gap.
  &[
    Trade::new(
      &[(ItemKind::Dye(DyeColor::White), 12)],
      (EM, 1),
      16,
      10,
      ORD,
    ),
    Trade::new(&[(ItemKind::Dye(DyeColor::Gray), 12)], (EM, 1), 16, 10, ORD),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Black), 12)],
      (EM, 1),
      16,
      10,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::LightBlue), 12)],
      (EM, 1),
      16,
      10,
      ORD,
    ),
    Trade::new(&[(ItemKind::Dye(DyeColor::Lime), 12)], (EM, 1), 16, 10, ORD),
  ],
  // [L3224] 12 dye (Yellow, Light Gray, Orange, Red, Pink) for 1 Emerald
  // (U16, X20). The Bed of any colour is a gap.
  &[
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Yellow), 12)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::LightGray), 12)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Orange), 12)],
      (EM, 1),
      16,
      20,
      ORD,
    ),
    Trade::new(&[(ItemKind::Dye(DyeColor::Red), 12)], (EM, 1), 16, 20, ORD),
    Trade::new(&[(ItemKind::Dye(DyeColor::Pink), 12)], (EM, 1), 16, 20, ORD),
  ],
  // [L3225] 12 dye (Brown, Purple, Blue, Green, Magenta, Cyan) for 1
  // Emerald (U16, X30). The Banner of any colour is a gap.
  &[
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Brown), 12)],
      (EM, 1),
      16,
      30,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Purple), 12)],
      (EM, 1),
      16,
      30,
      ORD,
    ),
    Trade::new(&[(ItemKind::Dye(DyeColor::Blue), 12)], (EM, 1), 16, 30, ORD),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Green), 12)],
      (EM, 1),
      16,
      30,
      ORD,
    ),
    Trade::new(
      &[(ItemKind::Dye(DyeColor::Magenta), 12)],
      (EM, 1),
      16,
      30,
      ORD,
    ),
    Trade::new(&[(ItemKind::Dye(DyeColor::Cyan), 12)], (EM, 1), 16, 30, ORD),
  ],
  // [L3226] 2 Emeralds for 3 Paintings (U12, X30): the Painting is a gap.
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
