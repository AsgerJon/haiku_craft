//! PriceMultiplier: the reputation discount multiplier of a trade (Spec
//! 7.11.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The price multiplier of a trade, which scales its demand (L3135).
///
/// The spec names 0.05 for ordinary trades and 0.2 for equipment,
/// enchanted items, books, and maps (L3135). The trade lists mark the
/// 0.2 trades with "M0.2" (L3148). A trade whose row gives no "M" is
/// Ordinary (APPROX: the trade defaults at L3129 say 0, which would turn
/// the demand off, so the 0.05 of L3135 is used instead).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PriceMultiplier {
  /// 0.05, for ordinary trades (L3135).
  Ordinary,
  /// 0.2, for equipment, enchanted items, books, and maps (L3135).
  Equipment,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PriceMultiplier {
  /// The multiplier as a number: 0.05 or 0.2 (L3135).
  pub fn value(self) -> f64 {
    match self {
      PriceMultiplier::Ordinary => 0.05,
      PriceMultiplier::Equipment => 0.2,
    }
  }

  /// The multiplier in twentieths: 1 or 4. The price formula works with
  /// whole numbers, so that its rounding down is exact (villager document,
  /// 10.3; R573).
  pub fn twentieths(self) -> i64 {
    match self {
      PriceMultiplier::Ordinary => 1,
      PriceMultiplier::Equipment => 4,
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
  fn r431_the_multipliers_are_the_spec_values() {
    // [L3135] 0.05 for ordinary trades, 0.2 for equipment.
    assert_eq!(PriceMultiplier::Ordinary.value(), 0.05);
    assert_eq!(PriceMultiplier::Equipment.value(), 0.2);
  }

  #[test]
  fn r573_twentieths_and_value_are_the_same_multiplier() {
    for m in [PriceMultiplier::Ordinary, PriceMultiplier::Equipment] {
      assert!((m.twentieths() as f64 / 20.0 - m.value()).abs() < 1e-12);
    }
  }
}
