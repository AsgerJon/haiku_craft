//! RitualStep: what one tick of a running ritual did (design 6.3; R533).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The outcome of `advance_ritual` for one keystone (R533).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RitualStep {
  /// The ritual counted one tick down and runs on.
  Running,
  /// Part of the figure lies in an unloaded chunk, so the clock stood
  /// still this tick (APPROX: the design does not say).
  Paused,
  /// The figure was no longer valid with an eye on each pedestal, for
  /// example a pedestal was broken. The ritual ended with nothing made,
  /// and the eyes on the other pedestals stay in place (APPROX: the
  /// design does not say).
  Cancelled,
  /// The clock reached 0. The caller binds a compass and calls
  /// `complete_ritual`.
  Done,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
