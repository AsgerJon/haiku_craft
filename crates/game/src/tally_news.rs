//! TallyNews: all that a gate before the challenge rooms has to know of a
//! tick to go on by it (docs/challenge_gates_design.md, 7; R697).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::tally_told::TallyTold;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `Session::tick_tallies` finds out for one gate and hands to its
/// `TallyMotion` (R697).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TallyNews {
  /// The rule by which it goes in this tick.
  pub(crate) told: TallyTold,
  /// Whether he is in the room before it, or in the opening that leads
  /// there.
  pub(crate) seen: bool,
  /// Whether it counts itself for him as it wakes, stroke by stroke with
  /// its notes: a way in, to an arena that is not won.
  pub(crate) counts: bool,
  /// Whether a body stands where its leaves swing.
  pub(crate) jumps: bool,
  /// Whether he has won, in the one tick after a fight in its arena, and
  /// `None` in all others. It stands beside `told`, for a gate in which an
  /// arrow sticks at the end of a fight is held, and is to show the end like
  /// any other.
  pub(crate) over: Option<bool>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
