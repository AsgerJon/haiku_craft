//! CookingStation: the three furnace-style blocks (Spec 7.4.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::CookingKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Blast Furnace and Smoker run twice as fast (L2897).
const FAST_MULTIPLIER: u32 = 2;

/// Blast Furnace and Smoker halve fuel burn time (L2898).
const FAST_BURN_DIVISOR: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A furnace-style block with input, fuel, and output slots (L2896).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CookingStation {
  /// Furnace: smelting.
  Furnace,
  /// Blast Furnace: blasting.
  BlastFurnace,
  /// Smoker: smoking.
  Smoker,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CookingStation {
  /// The only recipe kind the station accepts (L2895).
  pub fn kind(self) -> CookingKind {
    match self {
      CookingStation::Furnace => CookingKind::Smelting,
      CookingStation::BlastFurnace => CookingKind::Blasting,
      CookingStation::Smoker => CookingKind::Smoking,
    }
  }

  /// Recipe time is divided by this, rounded up (L2897).
  pub fn speed_multiplier(self) -> u32 {
    match self {
      CookingStation::Furnace => 1,
      _ => FAST_MULTIPLIER,
    }
  }

  /// Fuel burn time is divided by this (L2898).
  pub fn burn_divisor(self) -> u32 {
    match self {
      CookingStation::Furnace => 1,
      _ => FAST_BURN_DIVISOR,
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
  fn spec_7_4_1_blast_furnace_doubles_speed_and_halves_fuel() {
    assert_eq!(CookingStation::BlastFurnace.speed_multiplier(), 2);
    assert_eq!(CookingStation::Smoker.burn_divisor(), 2);
    assert_eq!(CookingStation::Furnace.speed_multiplier(), 1);
  }
}
