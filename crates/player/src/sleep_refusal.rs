//! SleepRefusal: why sleep failed (Spec 9.8.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Text when the bed rule forbids sleep now (L4110).
const NOT_POSSIBLE_NOW_TEXT: &str =
  "You can sleep only at night or during thunderstorms";

/// Text when the bed is too far away. APPROX: L4111 gives the wording
/// only, not the game's exact text.
const TOO_FAR_AWAY_TEXT: &str = "The bed is too far away";

/// Text when a block fills the space above the bed. APPROX: L4112
/// gives the wording only, not the game's exact text.
const OBSTRUCTED_TEXT: &str = "The bed is obstructed";

/// Text when another sleeper uses the bed. APPROX: L4113 gives the
/// wording only, not the game's exact text.
const OCCUPIED_TEXT: &str = "The bed is occupied";

/// Text when a hostile creature is near the bed (L4114).
const NOT_SAFE_TEXT: &str =
  "You may not rest now; there are monsters nearby";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a bed refused the sleeper (Spec 9.8.2).
///
/// The variants follow the order in which the 9.8.2 checks run. The
/// first check, that the player is already asleep or dead, has no
/// variant: the tick of such a player uses no bed (R572).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SleepRefusal {
  /// The bed rule forbids sleep at this time (L4110).
  NotPossibleNow,
  /// The player is out of range of the bed (L4111).
  TooFarAway,
  /// A block blocks the space above the bed (L4112).
  Obstructed,
  /// The bed is in use by another sleeper (L4113).
  Occupied,
  /// A hostile creature is near the bed (L4114).
  NotSafe,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SleepRefusal {
  /// The message the player reads for this refusal (Spec 9.8.2).
  pub fn message(self) -> &'static str {
    match self {
      SleepRefusal::NotPossibleNow => NOT_POSSIBLE_NOW_TEXT,
      SleepRefusal::TooFarAway => TOO_FAR_AWAY_TEXT,
      SleepRefusal::Obstructed => OBSTRUCTED_TEXT,
      SleepRefusal::Occupied => OCCUPIED_TEXT,
      SleepRefusal::NotSafe => NOT_SAFE_TEXT,
    }
  }
}

impl fmt::Display for SleepRefusal {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.message())
  }
}

impl Error for SleepRefusal {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_9_8_2_texts_for_the_two_quoted_refusals() {
    assert_eq!(
      SleepRefusal::NotPossibleNow.message(),
      "You can sleep only at night or during thunderstorms"
    );
    assert_eq!(
      SleepRefusal::NotSafe.message(),
      "You may not rest now; there are monsters nearby"
    );
  }

  #[test]
  fn display_writes_the_message() {
    let text = SleepRefusal::Occupied.to_string();
    assert_eq!(text, SleepRefusal::Occupied.message());
  }

  #[test]
  fn every_refusal_has_its_own_message() {
    let all = [
      SleepRefusal::NotPossibleNow,
      SleepRefusal::TooFarAway,
      SleepRefusal::Obstructed,
      SleepRefusal::Occupied,
      SleepRefusal::NotSafe,
    ];
    for (i, a) in all.iter().enumerate() {
      for b in all.iter().skip(i + 1) {
        assert_ne!(a.message(), b.message());
      }
    }
  }
}
