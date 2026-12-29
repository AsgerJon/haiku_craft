//! TallyLight: how far a gate before the challenge rooms is awake
//! (docs/challenge_gates_design.md, 4 and 5; R695).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What of a tally gate shines, and in which of its colours (R695).
///
/// The ticks count from the one in which it began, which is 0, and are those
/// of this tick. So a frame that lies `partial` of the way from the last
/// tick to this one shows `ticks - 1 + partial`, and never less than 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TallyLight {
  /// It sleeps: only its marks shine, and dully.
  Rest,
  /// It counts itself as somebody comes: stroke after stroke takes light.
  Count {
    /// How many strokes have their whole light, from 0. The next one is
    /// taking it, and all that comes after them is as at `Rest`.
    lit: u8,
    /// The ticks into that next stroke. It fills from the floor up in one
    /// tick less than `TALLY_COUNT_STEP`.
    ticks: f32,
  },
  /// Every stroke is lit, and the rest wakes from the marks outward, in
  /// `TALLY_AFTER` ticks.
  Waking(f32),
  /// It is awake.
  Awake,
  /// A fight runs behind it: it is red.
  Wave,
  /// The fight was won. Its marks are white in the ticks of `TALLY_FLASH`,
  /// and its own colours come back from the marks outward, as in `Waking`.
  /// It is `Awake` after `TALLY_AFTER` ticks.
  Won(f32),
  /// The fight was lost: as `Won`, without the white.
  Lost(f32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
