//! Access: what a villager knows about the way to one of its places
//! (villager document, 16.5; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::goal::Goal;
use crate::way::Way;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The answer of the last search for a way to one claimed place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Access {
  /// Where the villager has to stand to use the place.
  pub(crate) goal: Goal,
  /// Whether it can walk there.
  pub(crate) way: Way,
  /// The game time of the answer.
  pub(crate) asked: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
