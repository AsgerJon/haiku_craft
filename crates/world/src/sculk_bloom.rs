//! SculkBloom: a sculk catalyst that lights up (R679).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One bloom of a sculk catalyst, for as long as its souls are to be seen
/// (the second playtest report of 28 December 2026, issue 5; R679). Where
/// each soul is follows from the place and the age alone, so nothing else of
/// it is kept, and it is not saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SculkBloom {
  /// The cell of the catalyst.
  pub at: BlockPos,
  /// The game time at which it began.
  pub since: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SculkBloom {
  /// The ticks until the last soul is gone, a second and a half (APPROX,
  /// R679: the report says "briefly", and no document gives a time).
  pub const TICKS: u64 = 30;

  /// The ticks since it began, at the game time `now`.
  pub fn age(&self, now: u64) -> u64 {
    now.saturating_sub(self.since)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r679_a_bloom_gets_older_with_the_game_time() {
    let bloom = SculkBloom {
      at: BlockPos::new(1, 2, 3),
      since: 100,
    };
    assert_eq!((bloom.age(100), bloom.age(107)), (0, 7));
  }
}
