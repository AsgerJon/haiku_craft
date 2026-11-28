//! FluidState: the fluid held by one block state (Spec 5.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::FluidKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The amount of a source or falling column (L1857).
pub(crate) const FULL_AMOUNT: u8 = 8;

/// `Level` values at and above this mark a falling column.
///
/// Architecture 3.2: level 0 is a source, 1 to 7 flow with amount
/// 8 - level, and 8 to 15 fall with amount 8 - (level - 8).
const FALLING_LEVEL: u8 = 8;

/// The highest `Level` value a fluid block uses (L1520).
const MAX_LEVEL: u8 = 15;

/// Fluid height is amount divided by 9 of a block (L1859).
const HEIGHT_DIVISOR: f32 = 9.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fluid in a cell: kind, amount 1..=8, and whether it falls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FluidState {
  /// Water or lava.
  pub kind: FluidKind,
  /// 8 for a source or a falling column, 1 to 7 for flowing fluid.
  pub amount: u8,
  /// Directly below the same fluid (L1858).
  pub falling: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FluidState {
  /// A source block of `kind` (L1857).
  pub fn source(kind: FluidKind) -> FluidState {
    FluidState {
      kind,
      amount: FULL_AMOUNT,
      falling: false,
    }
  }

  /// The fluid a fluid block's `Level` value stores.
  ///
  /// # Panics
  ///
  /// When `level` is above 15.
  pub fn from_level(kind: FluidKind, level: u8) -> FluidState {
    assert!(level <= MAX_LEVEL, "fluid level {level} is above 15");
    FluidState {
      kind,
      amount: FULL_AMOUNT - level % FALLING_LEVEL,
      falling: level >= FALLING_LEVEL,
    }
  }

  /// The `Level` value that stores this fluid.
  ///
  /// # Panics
  ///
  /// When `amount` is outside 1..=8.
  pub fn level(&self) -> u8 {
    assert!(
      (1..=FULL_AMOUNT).contains(&self.amount),
      "fluid amount {} is outside 1..=8",
      self.amount
    );
    let flow = FULL_AMOUNT - self.amount;
    if self.falling {
      FALLING_LEVEL + flow
    } else {
      flow
    }
  }

  /// Whether this is a source: full and not falling (L1857).
  pub fn is_source(&self) -> bool {
    self.amount == FULL_AMOUNT && !self.falling
  }

  /// Surface height in blocks: amount / 9, full for falling (L1859).
  pub fn height(&self) -> f32 {
    if self.falling || self.is_source() {
      return 1.0;
    }
    f32::from(self.amount) / HEIGHT_DIVISOR
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_5_2_1_level_zero_is_a_source() {
    let s = FluidState::from_level(FluidKind::Water, 0);
    assert!(s.is_source());
    assert_eq!(s.height(), 1.0);
  }

  #[test]
  fn spec_5_2_1_flowing_height_is_amount_over_nine() {
    let s = FluidState::from_level(FluidKind::Water, 3);
    assert_eq!(s.amount, 5);
    assert!((s.height() - 5.0 / 9.0).abs() < 1e-6);
  }

  #[test]
  fn level_round_trips_for_every_value() {
    for level in 0..=15 {
      let s = FluidState::from_level(FluidKind::Lava, level);
      assert_eq!(s.level(), level);
    }
  }
}
