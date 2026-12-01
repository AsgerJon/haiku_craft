//! TradeDone: what a completed villager trade gave (Spec 7.11.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of one completed villager trade (Spec 7.11.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeDone {
  /// Experience orbs the player gets: 3 plus a random 0 to 3, so 3 to 6
  /// (L3128).
  pub orbs: u32,
  /// Whether this trade raised the villager's level (L3126).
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
