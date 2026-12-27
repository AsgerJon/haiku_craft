//! Trade pools of the Librarian, the Mason, and the Shepherd (villager
//! document, 11.9 to 11.11; R431, R573).
//!
//! These rows are left out, because their items are not in the catalog.
//! Librarian, level 4: the book and quill, the clock and the compass.
//! Shepherd, level 5: the painting. A row "per colour" is one entry for
//! each colour. The librarian of the trade rebalance is in `rebalance.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::trades::rows::{book_row, buy, one, plain, sell};
use crate::{BlockKind, DyeColor, ItemKind, RockKind, Trade, TradeGoods};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The wool colours a Shepherd buys at level 1 (11.11).
const WOOLS: [DyeColor; 4] = [
  DyeColor::White,
  DyeColor::Brown,
  DyeColor::Gray,
  DyeColor::Black,
];

/// The dyes a Shepherd buys at level 2 (11.11).
const DYES_2: [DyeColor; 5] = [
  DyeColor::White,
  DyeColor::Gray,
  DyeColor::Black,
  DyeColor::LightBlue,
  DyeColor::Lime,
];

/// The dyes a Shepherd buys at level 3 (11.11).
const DYES_3: [DyeColor; 5] = [
  DyeColor::Yellow,
  DyeColor::LightGray,
  DyeColor::Orange,
  DyeColor::Red,
  DyeColor::Pink,
];

/// The dyes a Shepherd buys at level 4 (11.11).
const DYES_4: [DyeColor; 6] = [
  DyeColor::Brown,
  DyeColor::Purple,
  DyeColor::Blue,
  DyeColor::Green,
  DyeColor::Magenta,
  DyeColor::Cyan,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The rock block `kind` as an item.
const fn rock(kind: RockKind) -> ItemKind {
  ItemKind::Block(BlockKind::Rock(kind))
}

/// Librarian, levels 1 to 5, with the trade rebalance off (11.9).
pub(crate) fn librarian() -> [Vec<Trade>; 5] {
  let candle = |dye| one(ItemKind::Block(BlockKind::DyedCandle(dye)));
  [
    vec![
      buy(ItemKind::Paper, 24, 16, 2),
      book_row(TradeGoods::StandardBook, 1),
      sell(9, one(ItemKind::Block(BlockKind::Bookshelf)), 12, 1),
    ],
    vec![
      buy(ItemKind::Book, 4, 12, 10),
      book_row(TradeGoods::StandardBook, 5),
      sell(1, one(ItemKind::Block(BlockKind::Lantern)), 12, 5),
    ],
    vec![
      buy(ItemKind::InkSac, 5, 12, 20),
      book_row(TradeGoods::StandardBook, 10),
      sell(1, plain(ItemKind::Block(BlockKind::Glass), 4), 12, 10),
    ],
    vec![book_row(TradeGoods::StandardBook, 15)],
    vec![
      sell(3, candle(DyeColor::Yellow), 12, 30),
      sell(3, candle(DyeColor::Red), 12, 30),
    ],
  ]
}

/// Mason, levels 1 to 5 (11.10).
pub(crate) fn mason() -> [Vec<Trade>; 5] {
  let polished = |kind| sell(1, plain(rock(kind), 4), 16, 10);
  let mut expert = vec![buy(ItemKind::NetherQuartz, 12, 12, 30)];
  expert.extend(DyeColor::ALL.map(|dye| {
    sell(1, one(ItemKind::Block(BlockKind::DyedTerracotta(dye))), 12, 15)
  }));
  expert.extend(DyeColor::ALL.map(|dye| {
    sell(1, one(ItemKind::Block(BlockKind::GlazedTerracotta(dye))), 12, 15)
  }));
  [
    vec![
      buy(ItemKind::ClayBall, 10, 16, 2),
      sell(1, plain(ItemKind::Brick, 10), 16, 1),
    ],
    vec![
      buy(rock(RockKind::Stone), 20, 16, 10),
      sell(1, plain(rock(RockKind::ChiseledStoneBricks), 4), 16, 5),
    ],
    vec![
      buy(rock(RockKind::Granite), 16, 16, 20),
      buy(rock(RockKind::Andesite), 16, 16, 20),
      buy(rock(RockKind::Diorite), 16, 16, 20),
      polished(RockKind::DripstoneBlock),
      polished(RockKind::PolishedAndesite),
      polished(RockKind::PolishedDiorite),
      polished(RockKind::PolishedGranite),
    ],
    expert,
    vec![
      sell(1, one(rock(RockKind::QuartzPillar)), 12, 30),
      sell(1, one(rock(RockKind::QuartzBlock)), 12, 30),
    ],
  ]
}

/// The rows that buy 12 of each dye of `dyes`, with `xp` experience
/// (11.11).
fn dye_rows(dyes: &[DyeColor], xp: u8) -> Vec<Trade> {
  dyes
    .iter()
    .map(|&dye| buy(ItemKind::Dye(dye), 12, 16, xp))
    .collect()
}

/// Shepherd, levels 1 to 5 (11.11). The one item of its level 5 is not in
/// the catalog, so that pool is empty.
pub(crate) fn shepherd() -> [Vec<Trade>; 5] {
  let mut novice: Vec<Trade> = WOOLS
    .iter()
    .map(|&dye| buy(ItemKind::Block(BlockKind::Wool(dye)), 18, 16, 2))
    .collect();
  novice.push(sell(2, one(ItemKind::Shears), 12, 1));
  let mut apprentice = dye_rows(&DYES_2, 10);
  apprentice.extend(DyeColor::ALL.map(|dye| {
    sell(1, one(ItemKind::Block(BlockKind::Wool(dye))), 16, 5)
  }));
  apprentice.extend(DyeColor::ALL.map(|dye| {
    sell(1, plain(ItemKind::Block(BlockKind::Carpet(dye)), 4), 16, 5)
  }));
  let mut journeyman = dye_rows(&DYES_3, 20);
  journeyman.extend(DyeColor::ALL.map(|dye| {
    sell(3, one(ItemKind::Block(BlockKind::Bed(dye))), 12, 10)
  }));
  let mut expert = dye_rows(&DYES_4, 30);
  expert.extend(DyeColor::ALL.map(|dye| {
    sell(3, one(ItemKind::Block(BlockKind::Banner(dye))), 12, 15)
  }));
  [novice, apprentice, journeyman, expert, Vec::new()]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
