//! Tick-based time constants (Spec 11.2.2, 1.4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Game ticks simulated per second at the default rate (Spec 11.2.2).
pub const TICKS_PER_SECOND: u32 = 20;

/// Milliseconds from one tick to the next at the default rate.
///
/// Spec 11.2.2: one tick every 50 milliseconds.
pub const TICK_MILLIS: u64 = 50;

/// Ticks in one real-time minute at the default rate.
///
/// Spec 1 introduction, spec line 51: 1,200 ticks are one minute.
pub const TICKS_PER_MINUTE: u64 = 1_200;

/// Length of one day cycle in ticks, 20 minutes (Spec 1.4.2).
pub const TICKS_PER_DAY: u64 = 24_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Milliseconds in one second, for unit checks only.
  const MILLIS_PER_SECOND: u64 = 1_000;

  /// Seconds in one minute, for unit checks only.
  const SECONDS_PER_MINUTE: u64 = 60;

  #[test]
  fn spec_11_2_2_default_rate_is_20_ticks_per_second() {
    assert_eq!(TICKS_PER_SECOND, 20);
  }

  #[test]
  fn spec_11_2_2_one_tick_every_50_ms() {
    assert_eq!(TICK_MILLIS, 50);
    assert_eq!(TICK_MILLIS * u64::from(TICKS_PER_SECOND), MILLIS_PER_SECOND);
  }

  #[test]
  fn spec_11_2_2_sixty_seconds_are_1200_ticks() {
    assert_eq!(TICKS_PER_MINUTE, 1_200);
    assert_eq!(
      TICKS_PER_MINUTE,
      SECONDS_PER_MINUTE * u64::from(TICKS_PER_SECOND)
    );
  }

  #[test]
  fn spec_1_4_2_day_cycle_is_24000_ticks_or_20_minutes() {
    assert_eq!(TICKS_PER_DAY, 24_000);
    assert_eq!(TICKS_PER_DAY / TICKS_PER_MINUTE, 20);
    assert_eq!(TICKS_PER_DAY % TICKS_PER_MINUTE, 0);
  }
}
