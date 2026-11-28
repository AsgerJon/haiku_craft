//! TimeQuery: what the time command reports.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One value the `time query` command reports (Spec 9.13.2).
///
/// The names are the command words; the report wording is ours (APPROX),
/// since the spec lists the queries without their output text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TimeQuery {
  /// The time of day, in ticks of the day cycle (Spec 1.4.1).
  DayTime,
  /// The game time, in ticks since the world began.
  GameTime,
  /// The day count since the world began.
  DayCount,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TimeQuery {
  /// Every query, in command order (R119).
  pub const ALL: [TimeQuery; 3] =
    [TimeQuery::DayTime, TimeQuery::GameTime, TimeQuery::DayCount];

  /// The command word of this query.
  pub fn name(self) -> &'static str {
    match self {
      TimeQuery::DayTime => "day_time",
      TimeQuery::GameTime => "game_time",
      TimeQuery::DayCount => "day_count",
    }
  }

  /// The query named `n`, or `None` when no query has that name.
  pub fn from_name(n: &str) -> Option<TimeQuery> {
    TimeQuery::ALL.into_iter().find(|q| q.name() == n)
  }

  /// The number this query reports for `world`.
  pub fn value(self, world: &World) -> u64 {
    match self {
      TimeQuery::DayTime => world.clock.day_time(),
      TimeQuery::GameTime => world.game_time,
      TimeQuery::DayCount => world.clock.day(),
    }
  }

  /// The chat line that reports this query for `world`.
  pub fn report(self, world: &World) -> String {
    let value = self.value(world);
    match self {
      TimeQuery::DayTime => format!("The time is {value}"),
      TimeQuery::GameTime => format!("The game time is {value}"),
      TimeQuery::DayCount => format!("The day is {value}"),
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
  fn every_query_round_trips_through_its_name() {
    for q in TimeQuery::ALL {
      assert_eq!(TimeQuery::from_name(q.name()), Some(q));
    }
  }

  #[test]
  fn unknown_name_is_refused() {
    assert_eq!(TimeQuery::from_name("noon"), None);
  }
}
