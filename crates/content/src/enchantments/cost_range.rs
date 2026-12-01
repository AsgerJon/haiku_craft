//! CostRange: a level-scaled power or cost of an enchantment (Spec 7.7,
//! 10.8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A value that grows by `step` for each level above the first.
///
/// The value at level `L` is `base + step * (L - 1)`. The spec writes
/// "1 + 11" for `CostRange::new(1, 11)`; a flat value has step 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CostRange {
  /// The value at level 1.
  base: u8,
  /// The amount added for each level above the first.
  step: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CostRange {
  /// A range that is `base` at level 1 and grows by `step` per level.
  pub const fn new(base: u8, step: u8) -> CostRange {
    CostRange { base, step }
  }

  /// The value at `level`, where levels start at 1.
  ///
  /// # Panics
  ///
  /// When `level` is 0.
  pub fn at_level(self, level: u8) -> u32 {
    assert!(level >= 1, "enchantment levels start at 1");
    u32::from(self.base) + u32::from(self.step) * u32::from(level - 1)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r330_the_step_is_added_for_each_level_above_the_first() {
    // [L3001] Protection min "1 + 11": 1 at level 1, 34 at level 4.
    let min = CostRange::new(1, 11);
    assert_eq!(min.at_level(1), 1);
    assert_eq!(min.at_level(4), 34);
    // [L3020] Efficiency max "51 + 10", flat values have step 0.
    assert_eq!(CostRange::new(51, 10).at_level(5), 91);
    assert_eq!(CostRange::new(50, 0).at_level(3), 50);
  }

  #[test]
  #[should_panic(expected = "enchantment levels start at 1")]
  fn r330_level_zero_is_refused() {
    CostRange::new(1, 1).at_level(0);
  }
}
