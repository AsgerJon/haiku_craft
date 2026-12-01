//! Trade: one offer of a villager's trade pool (Spec 7.11.2, 7.11.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemKind, PriceMultiplier};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One offer of a profession's trade pool (L3127, L3148).
///
/// The player pays `pay` and gets `gives`. Each entry is an item and a
/// count. A row with two payment items (such as "6 Raw Cod plus 1
/// Emerald", L3186) lists both. A listed alternative, such as Granite or
/// Diorite (L3217), is a row of its own, because the spec counts the
/// alternatives as separate entries of a pool ("Pick 2 of 33", L3218).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Trade {
  /// The payment items with their counts (P). The first is the one
  /// whose price the demand moves (L3135).
  pub pay: &'static [(ItemKind, u8)],
  /// The item the player gets, with its count (G).
  pub gives: (ItemKind, u8),
  /// Uses before the trade locks until a restock (U, default 4, L3129).
  pub max_uses: u8,
  /// Trade experience given to the villager (X, default 1, L3129).
  pub xp: u8,
  /// The multiplier of the demand part of the price (M, L3135).
  pub multiplier: PriceMultiplier,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Trade {
  /// A trade of `pay` for `gives`, with `max_uses` uses, `xp` trade
  /// experience, and the price multiplier `multiplier`.
  pub const fn new(
    pay: &'static [(ItemKind, u8)],
    gives: (ItemKind, u8),
    max_uses: u8,
    xp: u8,
    multiplier: PriceMultiplier,
  ) -> Trade {
    Trade {
      pay,
      gives,
      max_uses,
      xp,
      multiplier,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Profession;

  #[test]
  fn r431_a_trade_keeps_its_fields() {
    // [L3151] Coal 15 for 1 Emerald (U16, X2, M0.05). A purchase: the
    // player pays 15 Coal and gets 1 Emerald, as the Butcher "buys Coal
    // 15 for 1 emerald" (8.7.2 and [L3159]) reads.
    let trade = Profession::Armorer.trades(1)[0];
    assert_eq!(trade.pay, &[(ItemKind::Coal, 15)]);
    assert_eq!(trade.gives, (ItemKind::Emerald, 1));
    assert_eq!(trade.max_uses, 16);
    assert_eq!(trade.xp, 2);
    assert_eq!(trade.multiplier, PriceMultiplier::Ordinary);
  }
}
