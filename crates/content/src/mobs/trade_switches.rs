//! TradeSwitches: the two world settings that the drawing of trades reads
//! (villager document, section 2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The two trade switches of a world (villager document, section 2; R573).
///
/// They are read when offers are drawn and never again: an offer that
/// exists keeps its goods and its price whatever happens to a switch.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TradeSwitches {
  /// Trade rebalance: librarians, armorers and five kinds of chest follow
  /// section 12 (on). Off, section 11 applies everywhere.
  pub rebalance: bool,
  /// Reduced master books: the special book of a Master librarian has the
  /// lower level (off). Only read while the rebalance is on.
  pub reduced_master_books: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for TradeSwitches {
  /// The defaults of section 2: the rebalance on, reduced books off.
  fn default() -> TradeSwitches {
    TradeSwitches {
      rebalance: true,
      reduced_master_books: false,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r573_the_defaults_are_those_of_section_2() {
    let switches = TradeSwitches::default();
    assert!(switches.rebalance, "the rebalance is on");
    assert!(!switches.reduced_master_books, "full books by default");
  }
}
