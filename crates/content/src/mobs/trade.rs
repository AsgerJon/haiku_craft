//! Trade: one entry of a villager's trade pool (villager document, 11 and
//! 12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemKind, PriceMultiplier, TradeGoods, VillagerType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One entry of the pool of a profession at one career level (villager
/// document, sections 3, 11 and 12; R431, R573).
///
/// An entry is not an offer yet: drawing it rolls its random part. A row
/// of the document that says "per colour" is one entry for each colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Trade {
  /// The first wanted item and its base price, the only part whose price
  /// moves (10.3). For goods that roll the whole price the count is 0
  /// (`TradeGoods::rolls_price`); for gear with an E it is the part before
  /// the E.
  pub wants: (ItemKind, u8),
  /// The second wanted item and its count, which never changes (10.3).
  pub also: Option<(ItemKind, u8)>,
  /// What the villager gives.
  pub gives: TradeGoods,
  /// Uses before the offer locks until a restock.
  pub max_uses: u8,
  /// Villager experience of one trade (6.3).
  pub xp: u8,
  /// The multiplier of demand and reputation (section 3).
  pub multiplier: PriceMultiplier,
  /// The biome types of the villagers that have the entry in their pool.
  pub homes: &'static [VillagerType],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Trade {
  /// The same entry with a second wanted item.
  pub(crate) const fn and(self, item: ItemKind, count: u8) -> Trade {
    Trade {
      also: Some((item, count)),
      ..self
    }
  }

  /// The same entry for villagers of the types `homes` only.
  pub(crate) const fn only(self, homes: &'static [VillagerType]) -> Trade {
    Trade { homes, ..self }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{Profession, TradeSwitches};

  #[test]
  fn r431_a_trade_keeps_its_fields() {
    // Villager document 11.1 and 12.2: 15 Coal for 1 Emerald, 16 uses, 2
    // experience, multiplier 0.05, the same with the rebalance on or off.
    for rebalance in [false, true] {
      let switches = TradeSwitches {
        rebalance,
        reduced_master_books: false,
      };
      let trade = Profession::Armorer.trades(1, switches)[0];
      assert_eq!(trade.wants, (ItemKind::Coal, 15));
      assert_eq!(trade.also, None);
      assert_eq!(trade.gives, TradeGoods::Plain(ItemKind::Emerald, 1));
      assert_eq!(trade.max_uses, 16);
      assert_eq!(trade.xp, 2);
      assert_eq!(trade.multiplier, PriceMultiplier::Ordinary);
      assert_eq!(trade.homes, &VillagerType::ALL);
    }
  }
}
