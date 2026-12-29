//! TallyMove: what the leaves of a gate before the challenge rooms do
//! (docs/challenge_gates_design.md, 5 and 7; R695).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the leaves of a tally gate do, and its bar with them (R695).
///
/// Each of them runs from its tick 0, the one in which it begins, for
/// `tally_ticks` ticks and then rests: `Opening` and `Won` in `Open`,
/// `Closing` in `Shut` and `Slam` in `Barred`. `tally_track` tells where the
/// parts of the gate are on the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TallyMove {
  /// It stands shut and nothing bars it.
  Shut,
  /// It stands open.
  Open,
  /// It opens, because somebody comes.
  Opening,
  /// It shuts softly, because nobody is there any more: its opening
  /// backwards, at half the pace. At its tick t it looks as the opening does
  /// at the tick `tally_ticks` of the opening less t / 2, so a gate that
  /// turns round half way goes on from there.
  Closing,
  /// It falls shut, because a fight begins behind it, and its bar comes
  /// after the leaves have met.
  Slam,
  /// It stands shut with its bar across, while the fight runs.
  Barred,
  /// The fight is over, won or lost: the bar lifts, and the gate begins to
  /// open `TALLY_LEAD` ticks later.
  Won,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
