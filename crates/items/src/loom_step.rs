//! LoomStep: what one tick of a Wing Loom did (the End ship design, 7.6;
//! R601).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one tick of a Wing Loom did, for its sounds, its `Lit` state and
/// the ship that wakes with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoomStep {
  /// The loom does not work: the fruit is short, or a pair of wings still
  /// lies in the wings slot.
  Idle,
  /// This tick took the fruit of one pair, and the work began.
  Started,
  /// The work went on for one tick and is not over.
  Working,
  /// This was the last tick of the work: the new wings lie in their slot.
  Finished,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
