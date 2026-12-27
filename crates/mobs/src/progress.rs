//! Progress: whether a walker gets on (villager document, 16.5, rule 1;
//! R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two checks (villager document, 16.5, rule 1).
const CHECK_PACE: u64 = 40;

/// The checks in a row without progress after which it is stuck (rule 1).
const MOST_STALLS: u8 = 2;

/// What counts as progress between two checks, in cells (APPROX). In a
/// cobweb, the slowest cell to cross, a body makes about 0.6.
const LEAST_GAIN: f64 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The length of the way that was left at the last check of a walk.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Progress {
  /// The cells that were left, with the part of the one under way.
  left: f64,
  /// The game time of the next check.
  look_at: u64,
  /// The checks in a row at which it had not shrunk.
  stalls: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Progress {
  /// Begins to count at the game time `now` with `left` cells to go.
  pub(crate) fn begin(left: f64, now: u64) -> Progress {
    Progress {
      left,
      look_at: now + CHECK_PACE,
      stalls: 0,
    }
  }

  /// Looks every 40 ticks whether the `left` cells have become fewer since
  /// the last check. Returns whether they have not at two checks in a row,
  /// so that the walker is stuck.
  pub(crate) fn stalls(&mut self, left: f64, now: u64) -> bool {
    if now < self.look_at {
      return false;
    }
    let gains = left <= self.left - LEAST_GAIN;
    self.stalls = if gains { 0 } else { self.stalls + 1 };
    self.left = left;
    self.look_at = now + CHECK_PACE;
    self.stalls >= MOST_STALLS
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r577_a_walker_is_stuck_after_two_checks_without_progress() {
    // Villager document 16.5, rule 1.
    let mut progress = Progress::begin(9.0, 100);
    assert!(!progress.stalls(9.0, 139));
    assert!(!progress.stalls(9.0, 140), "the first check");
    assert!(!progress.stalls(9.0, 179));
    assert!(progress.stalls(9.0, 180), "the second one");
    // A little on its way it is not stuck, and it has to stop twice again.
    let mut progress = Progress::begin(9.0, 100);
    assert!(!progress.stalls(9.0, 140));
    assert!(!progress.stalls(8.7, 180));
    assert!(!progress.stalls(8.6, 220), "that is no way at all");
    assert!(progress.stalls(8.5, 260));
  }
}
