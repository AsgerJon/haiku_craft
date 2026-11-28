//! TimeMarker: the named times of the day cycle (Spec 1.4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Wake up from sleep: tick 0, dawn (Spec 1.4.2 (L188)).
const WAKE_UP_TICK: u64 = 0;

/// Day: tick 1,000 (Spec 1.4.2 (L189)).
const DAY_TICK: u64 = 1_000;

/// Noon: tick 6,000 (Spec 1.4.2 (L190)).
const NOON_TICK: u64 = 6_000;

/// Night: tick 13,000 (Spec 1.4.2 (L191)).
const NIGHT_TICK: u64 = 13_000;

/// Midnight: tick 18,000 (Spec 1.4.2 (L192)).
const MIDNIGHT_TICK: u64 = 18_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A named tick of the day cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeMarker {
  /// Tick 0, where sleeping ends (Spec 1.4.1 (L181)).
  WakeUp,
  /// Tick 1,000.
  Day,
  /// Tick 6,000, the sun overhead.
  Noon,
  /// Tick 13,000.
  Night,
  /// Tick 18,000, the moon overhead.
  Midnight,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TimeMarker {
  /// The marker's tick within the day.
  pub fn ticks(self) -> u64 {
    match self {
      TimeMarker::WakeUp => WAKE_UP_TICK,
      TimeMarker::Day => DAY_TICK,
      TimeMarker::Noon => NOON_TICK,
      TimeMarker::Night => NIGHT_TICK,
      TimeMarker::Midnight => MIDNIGHT_TICK,
    }
  }

  /// The marker a time command names: "day", "noon", "night", or
  /// "midnight" (Spec 1.4.2 (L195)); `None` for any other text.
  pub fn from_name(n: &str) -> Option<TimeMarker> {
    match n {
      "day" => Some(TimeMarker::Day),
      "noon" => Some(TimeMarker::Noon),
      "night" => Some(TimeMarker::Night),
      "midnight" => Some(TimeMarker::Midnight),
      _ => None,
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
  fn spec_1_4_2_marker_ticks() {
    assert_eq!(TimeMarker::WakeUp.ticks(), 0);
    assert_eq!(TimeMarker::Day.ticks(), 1_000);
    assert_eq!(TimeMarker::Noon.ticks(), 6_000);
    assert_eq!(TimeMarker::Night.ticks(), 13_000);
    assert_eq!(TimeMarker::Midnight.ticks(), 18_000);
  }

  #[test]
  fn spec_1_4_2_command_names() {
    assert_eq!(TimeMarker::from_name("day"), Some(TimeMarker::Day));
    assert_eq!(TimeMarker::from_name("noon"), Some(TimeMarker::Noon));
    assert_eq!(TimeMarker::from_name("night"), Some(TimeMarker::Night));
    assert_eq!(
      TimeMarker::from_name("midnight"),
      Some(TimeMarker::Midnight)
    );
    assert_eq!(TimeMarker::from_name("dawn"), None);
  }
}
