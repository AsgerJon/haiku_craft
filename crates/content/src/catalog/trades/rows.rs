//! The builders that the trade tables are written with: one short call for
//! each row of the villager document (sections 11 and 12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemKind, PriceMultiplier, Trade, TradeGoods, VillagerType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The Emerald, the trade currency (L2796).
pub(crate) const EM: ItemKind = ItemKind::Emerald;

/// The multiplier 0.05 of the tables.
pub(crate) const ORD: PriceMultiplier = PriceMultiplier::Ordinary;

/// The multiplier 0.2 of the tables.
pub(crate) const EQUIP: PriceMultiplier = PriceMultiplier::Equipment;

/// The biome types of a row that names none: any biome (section 11).
const ANY: &[VillagerType] = &VillagerType::ALL;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A row that wants `count` of `item` and gives 1 emerald. Every such row
/// of the document has the multiplier 0.05.
pub(crate) const fn buy(
  item: ItemKind,
  count: u8,
  max_uses: u8,
  xp: u8,
) -> Trade {
  Trade {
    wants: (item, count),
    also: None,
    gives: TradeGoods::Plain(EM, 1),
    max_uses,
    xp,
    multiplier: ORD,
    homes: ANY,
  }
}

/// A row that wants `price` emeralds and gives `gives`, with the
/// multiplier 0.05.
pub(crate) const fn sell(
  price: u8,
  gives: TradeGoods,
  max_uses: u8,
  xp: u8,
) -> Trade {
  Trade {
    wants: (EM, price),
    also: None,
    gives,
    max_uses,
    xp,
    multiplier: ORD,
    homes: ANY,
  }
}

/// A row that wants `price` emeralds and gives `gives`, with the
/// multiplier 0.2.
pub(crate) const fn sell_dear(
  price: u8,
  gives: TradeGoods,
  max_uses: u8,
  xp: u8,
) -> Trade {
  Trade {
    multiplier: EQUIP,
    ..sell(price, gives, max_uses, xp)
  }
}

/// `count` of the plain item `item`, as the goods of a row.
pub(crate) const fn plain(item: ItemKind, count: u8) -> TradeGoods {
  TradeGoods::Plain(item, count)
}

/// One plain item `item`, as the goods of a row.
pub(crate) const fn one(item: ItemKind) -> TradeGoods {
  TradeGoods::Plain(item, 1)
}

/// A row that gives the enchanted book `book` for a rolled number of
/// emeralds and 1 book, with 12 uses and the multiplier 0.2 (11.9, 12.1).
pub(crate) const fn book_row(book: TradeGoods, xp: u8) -> Trade {
  sell_dear(0, book, 12, xp).and(ItemKind::Book, 1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
