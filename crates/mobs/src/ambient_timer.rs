//! AmbientTimer: the ticks until a creature makes its next ambient voice
//! (architecture R386).
//!
//! The spec gives every creature an ambient sound (L6269) and no
//! interval, so the interval is APPROX (R386). The timer is runtime
//! state: the save does not hold it, so a creature loaded from a chunk
//! starts a fresh interval (APPROX; a choice, not a spec rule).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two ambient voices of one creature (APPROX, R386).
///
/// The spec gives no creature interval (L6269). Its one ambient cadence in
/// ticks is the 90 tick average of a random biome addition (L6340). That
/// is a chance per tick, not a timer, so the average is used here as a
/// fixed interval.
pub const AMBIENT_INTERVAL: u32 = 90;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Counts the ticks to a creature's next ambient voice (R386).
///
/// A new timer waits a full interval, so a creature does not speak on its
/// first tick. It fires on the tick that ends an interval, and then starts
/// the next one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AmbientTimer {
  /// Ticks left before the voice, from `AMBIENT_INTERVAL` down to 1.
  left: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AmbientTimer {
  /// A timer that fires after a full interval (R386).
  pub fn new() -> AmbientTimer {
    AmbientTimer {
      left: AMBIENT_INTERVAL,
    }
  }

  /// Advances the timer by one tick. Returns true on the tick the voice
  /// is due, and starts the next interval then (R386).
  pub fn tick(&mut self) -> bool {
    self.left -= 1;
    if self.left == 0 {
      self.left = AMBIENT_INTERVAL;
      true
    } else {
      false
    }
  }
}

impl Default for AmbientTimer {
  /// A timer that fires after a full interval (R386).
  fn default() -> AmbientTimer {
    AmbientTimer::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r386_a_new_timer_waits_a_full_interval() {
    let mut timer = AmbientTimer::new();
    assert!(!timer.tick(), "no voice on the first tick");
  }

  #[test]
  fn r386_the_timer_fires_on_its_interval_and_not_before() {
    let mut timer = AmbientTimer::new();
    for tick in 1..AMBIENT_INTERVAL {
      assert!(!timer.tick(), "tick {tick} comes before the interval");
    }
    assert!(timer.tick(), "the last tick of the interval fires");
  }

  #[test]
  fn r386_the_timer_fires_again_after_each_interval() {
    let mut timer = AmbientTimer::new();
    let mut fires = Vec::new();
    for tick in 1..=3 * AMBIENT_INTERVAL {
      if timer.tick() {
        fires.push(tick);
      }
    }
    let expected = vec![
      AMBIENT_INTERVAL,
      2 * AMBIENT_INTERVAL,
      3 * AMBIENT_INTERVAL,
    ];
    assert_eq!(fires, expected);
  }
}
