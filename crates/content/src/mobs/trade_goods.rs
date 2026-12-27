//! TradeGoods: what a pool entry gives, with the part that is rolled when
//! the offer is drawn (villager document, 10.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Enchantment, FoodKind, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The goods of a pool entry (villager document, 10.2, 11 and 12; R573).
///
/// Every kind but the first two has a random part, which `draw_offers` of
/// `haiku_items` rolls once, when the offer is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TradeGoods {
  /// A count of a plain item.
  Plain(ItemKind, u8),
  /// One item with one fixed enchantment at a fixed level (12.2).
  Enchanted(ItemKind, Enchantment, u8),
  /// One item enchanted as the enchanting table would at the power E, 5 to
  /// 19, which also adds to the price (10.2, symbol E).
  TableEnchanted(ItemKind),
  /// An enchanted book of the standard pool of 40, at the price B (11.9).
  StandardBook,
  /// A common book of the villager's biome type, at the price B (12.1).
  CommonBook,
  /// The special book of the villager's biome type, at the price S (12.1).
  SpecialBook,
  /// One suspicious stew with one of the stew effects (10.2).
  Stew,
  /// A count of tipped arrows of one of the brewable potions (10.2).
  TippedArrows(u8),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TradeGoods {
  /// The item given and its count, without the rolled part.
  pub fn item(self) -> (ItemKind, u8) {
    match self {
      TradeGoods::Plain(kind, count) => (kind, count),
      TradeGoods::Enchanted(kind, ..) | TradeGoods::TableEnchanted(kind) => {
        (kind, 1)
      }
      TradeGoods::StandardBook
      | TradeGoods::CommonBook
      | TradeGoods::SpecialBook => (ItemKind::EnchantedBook, 1),
      TradeGoods::Stew => (ItemKind::Food(FoodKind::SuspiciousStew), 1),
      TradeGoods::TippedArrows(count) => (ItemKind::TippedArrow, count),
    }
  }

  /// Whether the whole price is rolled with the goods, so that the entry
  /// itself names no price: the books (10.2, B; 12.1, S).
  pub fn rolls_price(self) -> bool {
    matches!(
      self,
      TradeGoods::StandardBook
        | TradeGoods::CommonBook
        | TradeGoods::SpecialBook
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r573_each_kind_of_goods_names_its_item() {
    let bread = ItemKind::Food(FoodKind::Bread);
    assert_eq!(TradeGoods::Plain(bread, 6).item(), (bread, 6));
    let bow = TradeGoods::TableEnchanted(ItemKind::Bow);
    assert_eq!(bow.item(), (ItemKind::Bow, 1));
    let book = (ItemKind::EnchantedBook, 1);
    assert_eq!(TradeGoods::SpecialBook.item(), book);
    let arrows = TradeGoods::TippedArrows(5);
    assert_eq!(arrows.item(), (ItemKind::TippedArrow, 5));
    assert!(TradeGoods::CommonBook.rolls_price());
    assert!(!TradeGoods::Stew.rolls_price());
  }
}
