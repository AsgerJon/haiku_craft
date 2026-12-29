//! BowStage: how far back the string of a creature's bow is (bow document,
//! 11; R691).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The last tick of a draw at which the string is only a little back (bow
/// document, 11).
const LAST_SLIGHT: u32 = 12;

/// The last tick of a draw at which the string is half back (bow document,
/// 11).
const LAST_HALF: u32 = 17;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the bow of a creature that aims shows. The renderer takes it from
/// `Mob::bow_stage`, so that a player can see a shot coming.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BowStage {
  /// The string is at rest and has no arrow on it: the wait after a shot.
  Rest,
  /// An arrow is on the string, which is a little back.
  Slight,
  /// The string is half back.
  Half,
  /// The string is all the way back, also while the shot is held.
  Full,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BowStage {
  /// The stage `ticks` ticks into the draw (bow document, 11).
  pub(crate) fn after(ticks: u32) -> BowStage {
    if ticks <= LAST_SLIGHT {
      BowStage::Slight
    } else if ticks <= LAST_HALF {
      BowStage::Half
    } else {
      BowStage::Full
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
  fn r691_the_string_moves_back_in_three_stages() {
    let at = |ticks: u32| BowStage::after(ticks);
    assert_eq!([at(0), at(12)], [BowStage::Slight; 2]);
    assert_eq!([at(13), at(17)], [BowStage::Half; 2]);
    assert_eq!([at(18), at(500)], [BowStage::Full; 2]);
  }
}
