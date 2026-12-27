//! MoonPhase: the eight phases of the moon (Spec 1.8.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Days in one moon cycle, 192,000 ticks (Spec 1.8.2 (L321)).
pub(crate) const CYCLE_DAYS: u64 = 8;

/// Lit fraction of the gibbous phases: twice the slime chance 0.375 that
/// Spec 1.8.2 (L320-L322) gives for them.
const GIBBOUS_LIT: f32 = 0.75;

/// Lit fraction of the quarter phases: twice the slime chance 0.25 that
/// Spec 1.8.2 (L320-L322) gives for them.
const QUARTER_LIT: f32 = 0.5;

/// Lit fraction of the crescent phases: twice the slime chance 0.125
/// that Spec 1.8.2 (L320-L322) gives for them.
const CRESCENT_LIT: f32 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A moon phase; each lasts one day cycle (Spec 1.8.2 (L321)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoonPhase {
  /// Day 0 of the cycle.
  FullMoon,
  /// Day 1.
  WaningGibbous,
  /// Day 2.
  ThirdQuarter,
  /// Day 3.
  WaningCrescent,
  /// Day 4.
  NewMoon,
  /// Day 5.
  WaxingCrescent,
  /// Day 6.
  FirstQuarter,
  /// Day 7.
  WaxingGibbous,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MoonPhase {
  /// Every phase in cycle order.
  /// Variant table, exempt from C7 (R85).
  const ALL: [MoonPhase; 8] = [
    MoonPhase::FullMoon,
    MoonPhase::WaningGibbous,
    MoonPhase::ThirdQuarter,
    MoonPhase::WaningCrescent,
    MoonPhase::NewMoon,
    MoonPhase::WaxingCrescent,
    MoonPhase::FirstQuarter,
    MoonPhase::WaxingGibbous,
  ];

  /// The phase of day `day` (the clock's day count).
  pub fn from_day(day: u64) -> MoonPhase {
    MoonPhase::ALL[(day % CYCLE_DAYS) as usize]
  }

  /// The lit fraction: full 1.0, gibbous 0.75, quarter 0.5, crescent
  /// 0.25, new 0.0.
  ///
  /// The surface slime chance of Spec 1.8.2 (L322) is half of it.
  pub fn brightness(self) -> f32 {
    match self {
      MoonPhase::FullMoon => 1.0,
      MoonPhase::WaningGibbous | MoonPhase::WaxingGibbous => GIBBOUS_LIT,
      MoonPhase::ThirdQuarter | MoonPhase::FirstQuarter => QUARTER_LIT,
      MoonPhase::WaningCrescent | MoonPhase::WaxingCrescent => CRESCENT_LIT,
      MoonPhase::NewMoon => 0.0,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::TICKS_PER_DAY;

  #[test]
  fn spec_1_8_2_cycle_is_8_days_or_192000_ticks() {
    assert_eq!(CYCLE_DAYS * TICKS_PER_DAY, 192_000);
    for day in 0..8 {
      assert_eq!(MoonPhase::from_day(day), MoonPhase::from_day(day + 8));
    }
    assert_eq!(MoonPhase::from_day(0), MoonPhase::FullMoon);
    assert_eq!(MoonPhase::from_day(4), MoonPhase::NewMoon);
    assert_eq!(MoonPhase::from_day(7), MoonPhase::WaxingGibbous);
  }

  #[test]
  fn spec_1_8_2_slime_chance_is_half_the_brightness() {
    let chance: Vec<f32> = MoonPhase::ALL
      .iter()
      .map(|p| p.brightness() * 0.5)
      .collect();
    assert_eq!(
      chance,
      vec![0.5, 0.375, 0.25, 0.125, 0.0, 0.125, 0.25, 0.375]
    );
  }
}
