//! TradeDone: what a completed villager trade gave (villager document,
//! 10.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of one completed villager trade (villager document, 10.4;
/// R431, R573).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeDone {
  /// Experience the player gets: 3 to 6, and 5 more when the trade makes
  /// the villager rise a level (10.4, step 4).
  pub orbs: u32,
  /// Whether this trade earned the villager a level. The level itself and
  /// its offers come after the screen closes (`TradeList::rise`).
  pub levelled: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r431_a_trade_done_keeps_its_orbs_and_level_flag() {
    let done = TradeDone {
      orbs: 4,
      levelled: true,
    };
    assert_eq!(done.orbs, 4);
    assert!(done.levelled);
  }
}
