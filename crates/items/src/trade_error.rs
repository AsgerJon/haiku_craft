//! TradeError: why a villager trade did not happen (Spec 7.11.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a trade was refused. A refused trade changes nothing: no item moves
/// and no use counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TradeError {
  /// No offer has the index asked for.
  NoOffer,
  /// The offer has spent its uses, so it is locked until a restock
  /// (L3133).
  SoldOut,
  /// The player does not hold the whole payment (L3135).
  NotPaid,
  /// The result does not fit in the player's inventory once the payment
  /// is taken.
  NoRoom,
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
  fn r431_the_refusals_are_distinct() {
    assert_ne!(TradeError::SoldOut, TradeError::NotPaid);
    assert_ne!(TradeError::NoRoom, TradeError::NoOffer);
  }
}
