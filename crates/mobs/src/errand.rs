//! Errand: one wish of a villager to walk somewhere (R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::goal::Goal;
use crate::purpose::Purpose;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most cells that a search for a way to a place looks at (villager
/// document, 16.11, taken over for the plain rules).
const FAR: usize = 4_096;

/// The most cells that a search for a stroll or a flight looks at (APPROX).
const STROLL: usize = 512;

/// The most cells that a search for a roof looks at (APPROX).
const ROOF: usize = 1_024;

/// The most cells that a search for a cell to stand still in looks at
/// (APPROX; R577).
const ASIDE: usize = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What an activity asks of `Walk`: where to go, and why. An activity asks
/// for the same errand as long as it wants the same thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Errand {
  /// Where the walk ends.
  pub(crate) goal: Goal,
  /// What it is for.
  pub(crate) purpose: Purpose,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Errand {
  /// A walk to `goal`, a place that is needed.
  pub(crate) fn to(goal: Goal) -> Errand {
    Errand {
      goal,
      purpose: Purpose::Claimed,
    }
  }

  /// A stroll to the cell `at`.
  pub(crate) fn stroll(at: BlockPos) -> Errand {
    Errand {
      goal: Goal::Cell(at),
      purpose: Purpose::Stroll,
    }
  }

  /// A few steps to the nearest cell in which it may stand still (villager
  /// document, 16.3; R577).
  pub(crate) fn aside() -> Errand {
    Errand {
      goal: Goal::Ordinary,
      purpose: Purpose::Stroll,
    }
  }

  /// The most cells that a search for its way looks at.
  pub(crate) fn limit(self) -> usize {
    match (self.goal, self.purpose) {
      (Goal::Shelter, _) => ROOF,
      (Goal::Ordinary, _) => ASIDE,
      (_, Purpose::Claimed) => FAR,
      (_, Purpose::Stroll | Purpose::Flight) => STROLL,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
