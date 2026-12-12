//! What the world screens say of a saved world: when it was created and
//! last played, how long it was played, and its rules (Spec 12.2.3;
//! R550).
//!
//! The times are Unix milliseconds in the save and are shown in the time
//! zone of the computer. The time played is the world's game time, which
//! counts the ticks of the open, unpaused world, 20 to the second, so it
//! is known for worlds made before R550 too. The creation time is not.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::{SystemTime, UNIX_EPOCH};

use haiku_core::TICKS_PER_SECOND;
use haiku_save::WorldSummary;
use haiku_world::GameRuleValue;
use jiff::tz::TimeZone;
use jiff::Timestamp;

use crate::screen_layout::{difficulty_label, mode_label};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How a moment is written: year, month, day, hour and minute. Own
/// choice.
const DATE_FORMAT: &str = "%Y-%m-%d %H:%M";

/// What stands for a moment that the save does not know.
const UNKNOWN: &str = "unknown";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The present moment in Unix milliseconds.
///
/// # Panics
///
/// When the computer's clock stands before 1970.
pub(crate) fn now_ms() -> u64 {
  let now = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("the clock is after the Unix epoch");
  u64::try_from(now.as_millis())
    .expect("the time in milliseconds fits a u64")
}

/// The four lines of a world in the Select World list: its name and
/// folder, when it was last played, when it was created and how long it
/// was played, and its rules in short.
pub(crate) fn list_lines(world: &WorldSummary) -> Vec<String> {
  lines_of_list(world, local_zone().as_ref())
}

/// The lines of a world on the Edit World screen: the same facts, one to
/// a line, with every game rule that is not at its default.
pub(crate) fn detail_lines(world: &WorldSummary) -> Vec<String> {
  lines_of_details(world, local_zone().as_ref())
}

/// The time zone of the computer, or `None` when it cannot be told; the
/// moments are then shown in UTC and say so.
fn local_zone() -> Option<TimeZone> {
  TimeZone::try_system().ok()
}

/// `list_lines` in the time zone `zone`.
fn lines_of_list(
  world: &WorldSummary,
  zone: Option<&TimeZone>,
) -> Vec<String> {
  let title = if world.name == world.folder {
    world.name.clone()
  } else {
    format!("{} ({})", world.name, world.folder)
  };
  let rules = match world.changed_rules.len() {
    0 => "default rules".to_string(),
    1 => "1 rule changed".to_string(),
    n => format!("{n} rules changed"),
  };
  let cheats = if world.commands_allowed { ", Cheats" } else { "" };
  vec![
    title,
    format!("Last played: {}", last_played(world, zone)),
    format!(
      "Created: {}  Played: {}",
      created(world, zone),
      played_text(world.played_ticks)
    ),
    format!(
      "{}, {}{cheats}, {rules}",
      mode_label(world.game_mode),
      difficulty_label(world.difficulty)
    ),
  ]
}

/// `detail_lines` in the time zone `zone`.
fn lines_of_details(
  world: &WorldSummary,
  zone: Option<&TimeZone>,
) -> Vec<String> {
  let commands = if world.commands_allowed { "on" } else { "off" };
  let mut lines = vec![
    format!("Created: {}", created(world, zone)),
    format!("Last played: {}", last_played(world, zone)),
    format!("Time played: {}", played_text(world.played_ticks)),
    format!(
      "{}, {}, commands {commands}",
      mode_label(world.game_mode),
      difficulty_label(world.difficulty)
    ),
  ];
  if world.changed_rules.is_empty() {
    lines.push("Game rules: all at their defaults".to_string());
  } else {
    lines.push("Game rules changed:".to_string());
    for (rule, value) in &world.changed_rules {
      let value = match value {
        GameRuleValue::Bool(true) => "on".to_string(),
        GameRuleValue::Bool(false) => "off".to_string(),
        GameRuleValue::Int(n) => n.to_string(),
      };
      lines.push(format!("  {}: {value}", rule.name()));
    }
  }
  lines
}

/// When `world` was last played. A save says 0 when it was never saved by
/// a session.
fn last_played(world: &WorldSummary, zone: Option<&TimeZone>) -> String {
  match world.last_played_ms {
    0 => UNKNOWN.to_string(),
    ms => date_text(ms, zone),
  }
}

/// When `world` was created.
fn created(world: &WorldSummary, zone: Option<&TimeZone>) -> String {
  world
    .created_ms
    .map_or_else(|| UNKNOWN.to_string(), |ms| date_text(ms, zone))
}

/// The moment `ms`, in Unix milliseconds, as text in `zone`, or in UTC
/// with the letters UTC when there is none. A moment past the calendar's
/// end, which only a damaged save holds, is unknown.
fn date_text(ms: u64, zone: Option<&TimeZone>) -> String {
  let moment = i64::try_from(ms)
    .ok()
    .and_then(|ms| Timestamp::from_millisecond(ms).ok());
  match (moment, zone) {
    (None, _) => UNKNOWN.to_string(),
    (Some(at), Some(zone)) => at
      .to_zoned_datetime(zone.clone())
      .strftime(DATE_FORMAT)
      .to_string(),
    (Some(at), None) => format!("{} UTC", at.strftime(DATE_FORMAT)),
  }
}

/// A count of ticks as hours and minutes, or as minutes and seconds under
/// an hour.
fn played_text(ticks: u64) -> String {
  let seconds = ticks / u64::from(TICKS_PER_SECOND);
  let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
  if hours > 0 {
    format!("{hours}h {minutes:02}m")
  } else {
    format!("{minutes}m {:02}s", seconds % 60)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_player::GameMode;
  use haiku_save::VersionCheck;
  use haiku_world::{Difficulty, GameRuleKey};

  /// 2026-12-06 18:32:00 UTC.
  const PLAYED: u64 = 1_796_581_920_000;

  /// Denmark's rule: an hour before UTC in winter, two in summer.
  fn denmark() -> TimeZone {
    TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").expect("a time zone rule")
  }

  fn world() -> WorldSummary {
    WorldSummary {
      folder: "tester".to_string(),
      name: "Tester".to_string(),
      last_played_ms: PLAYED,
      created_ms: Some(PLAYED - 180 * 86_400_000),
      played_ticks: (12 * 3600 + 4 * 60 + 59) * 20,
      difficulty: Difficulty::Hard,
      changed_rules: vec![
        (GameRuleKey::RandomTickSpeed, GameRuleValue::Int(9)),
        (GameRuleKey::KeepInventory, GameRuleValue::Bool(true)),
      ],
      game_mode: GameMode::Survival,
      commands_allowed: true,
      version: VersionCheck::Current,
      locked: false,
    }
  }

  #[test]
  fn r550_the_list_tells_the_four_facts_in_local_time() {
    // The creation falls in summer time, two hours from UTC.
    assert_eq!(
      lines_of_list(&world(), Some(&denmark())),
      [
        "Tester (tester)",
        "Last played: 2026-12-06 19:32",
        "Created: 2026-06-09 20:32  Played: 12h 04m",
        "Survival, Hard, Cheats, 2 rules changed",
      ]
    );
  }

  #[test]
  fn r550_the_details_name_every_changed_rule() {
    let lines = lines_of_details(&world(), None);
    assert_eq!(lines[1], "Last played: 2026-12-06 18:32 UTC");
    assert_eq!(lines[2], "Time played: 12h 04m");
    assert_eq!(
      lines[4..],
      [
        "Game rules changed:",
        "  random_tick_speed: 9",
        "  keep_inventory: on"
      ]
    );
  }

  #[test]
  fn r550_an_old_world_says_what_is_not_known() {
    let old = WorldSummary {
      name: "tester".to_string(),
      last_played_ms: 0,
      created_ms: None,
      played_ticks: 200 * 20,
      changed_rules: Vec::new(),
      commands_allowed: false,
      ..world()
    };
    assert_eq!(
      lines_of_list(&old, None),
      [
        "tester",
        "Last played: unknown",
        "Created: unknown  Played: 3m 20s",
        "Survival, Hard, default rules",
      ]
    );
    let details = lines_of_details(&old, None);
    assert_eq!(details[4], "Game rules: all at their defaults");
    assert_eq!(date_text(u64::MAX, None), "unknown");
  }
}
