//! Activity: what a villager does by the time of day (villager document,
//! section 7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::TICKS_PER_DAY;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The timetable of adults: the tick from which each activity runs (7).
const ADULTS: [(u64, Activity); 5] = [
  (10, Activity::Wander),
  (2_000, Activity::Work),
  (9_000, Activity::Gather),
  (11_000, Activity::Wander),
  (12_000, Activity::Rest),
];

/// The timetable of children: the tick from which each activity runs (7).
const CHILDREN: [(u64, Activity); 5] = [
  (10, Activity::Wander),
  (3_000, Activity::Play),
  (6_000, Activity::Wander),
  (10_000, Activity::Play),
  (12_000, Activity::Rest),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the time of day has a villager do (villager document, section 7;
/// R574). An alarm overrides it (section 13), and a villager that lacks
/// what its activity needs wanders instead, which the caller decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Activity {
  /// Walk around the village, look at others, talk, share food, breed.
  Wander,
  /// Stay near the job site and visit it repeatedly.
  Work,
  /// Stand around the gathering site and talk.
  Gather,
  /// Children chase each other and jump on beds.
  Play,
  /// Walk to the own bed and sleep.
  Rest,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Activity {
  /// What the clock says at `day_time`, the tick of the day, for a child
  /// or an adult (villager document, section 7). The rest period runs over
  /// midnight to tick 10.
  ///
  /// # Panics
  ///
  /// When `day_time` is not below 24,000 (`TICKS_PER_DAY`), which
  /// `Clock::day_time` rules out.
  pub fn at(day_time: u64, child: bool) -> Activity {
    assert!(
      day_time < TICKS_PER_DAY,
      "a day has {TICKS_PER_DAY} ticks, so there is no tick {day_time}"
    );
    let table = if child { &CHILDREN } else { &ADULTS };
    table
      .iter()
      .rev()
      .find(|(from, _)| *from <= day_time)
      .map_or(Activity::Rest, |&(_, activity)| activity)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r574_the_adults_follow_their_column_of_the_table() {
    // Villager document 7: each row at its first tick and its last one.
    for (first, last, activity) in [
      (0, 9, Activity::Rest),
      (10, 1_999, Activity::Wander),
      (2_000, 8_999, Activity::Work),
      (9_000, 10_999, Activity::Gather),
      (11_000, 11_999, Activity::Wander),
      (12_000, 23_999, Activity::Rest),
    ] {
      assert_eq!(Activity::at(first, false), activity, "tick {first}");
      assert_eq!(Activity::at(last, false), activity, "tick {last}");
    }
  }

  #[test]
  fn r574_the_children_follow_their_column_of_the_table() {
    for (first, last, activity) in [
      (0, 9, Activity::Rest),
      (10, 2_999, Activity::Wander),
      (3_000, 5_999, Activity::Play),
      (6_000, 9_999, Activity::Wander),
      (10_000, 11_999, Activity::Play),
      (12_000, 23_999, Activity::Rest),
    ] {
      assert_eq!(Activity::at(first, true), activity, "tick {first}");
      assert_eq!(Activity::at(last, true), activity, "tick {last}");
    }
  }

  #[test]
  #[should_panic(expected = "there is no tick 24000")]
  fn r574_a_tick_past_the_day_panics() {
    Activity::at(24_000, false);
  }
}
