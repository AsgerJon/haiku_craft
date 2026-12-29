//! PictureClock: when the first picture of a world is taken (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::{Duration, Instant};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How long a world is in view before its first picture is taken. APPROX:
/// our own value. The chunks have faded in by then, and the player has
/// looked up from where he came in.
const FIRST_PICTURE: Duration = Duration::from_secs(5);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The time that the open world has been in view without a break, so that a
/// world without a picture gets one some seconds after it was entered, and
/// has one even when the game ends in a crash (R606).
#[derive(Clone, Copy, Debug, Default)]
pub struct PictureClock {
  /// The world, or the dimension of it, that the time is of
  /// (`Game::session_serial`).
  serial: u64,
  /// Since when it is in view, or None while it is not.
  since: Option<Instant>,
  /// Whether its time has come already.
  done: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PictureClock {
  /// Whether the time for a first picture comes with the frame at `now`.
  /// It comes once for each `serial`, when the world has been in view for
  /// `FIRST_PICTURE`; `in_view` says whether it is.
  pub fn is_due(
    &mut self,
    serial: u64,
    in_view: bool,
    now: Instant,
  ) -> bool {
    if serial != self.serial {
      *self = PictureClock {
        serial,
        ..PictureClock::default()
      };
    }
    if self.done {
      return false;
    }
    if !in_view {
      self.since = None;
      return false;
    }
    let since = *self.since.get_or_insert(now);
    self.done = now.saturating_duration_since(since) >= FIRST_PICTURE;
    self.done
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r606_the_first_picture_is_due_once_after_some_seconds_in_view() {
    let start = Instant::now();
    let at = |seconds: u64| start + Duration::from_secs(seconds);
    let mut clock = PictureClock::default();
    assert!(!clock.is_due(1, false, at(0)), "it is loading");
    assert!(!clock.is_due(1, false, at(60)));
    assert!(!clock.is_due(1, true, at(61)));
    assert!(!clock.is_due(1, true, at(65)));
    assert!(clock.is_due(1, true, at(66)));
    assert!(!clock.is_due(1, true, at(67)), "once is enough");
    assert!(!clock.is_due(1, true, at(600)));
    // Another world starts anew.
    assert!(!clock.is_due(2, true, at(601)));
    assert!(clock.is_due(2, true, at(606)));
  }

  #[test]
  fn r606_the_time_in_view_starts_again_after_a_break() {
    let start = Instant::now();
    let at = |seconds: u64| start + Duration::from_secs(seconds);
    let mut clock = PictureClock::default();
    assert!(!clock.is_due(1, true, at(0)));
    assert!(!clock.is_due(1, false, at(4)), "he died");
    assert!(!clock.is_due(1, true, at(6)));
    assert!(!clock.is_due(1, true, at(10)));
    assert!(clock.is_due(1, true, at(11)));
  }
}
