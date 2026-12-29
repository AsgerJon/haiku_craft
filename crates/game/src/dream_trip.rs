//! DreamTrip: a trip into the dream or out of it that is about to begin
//! (docs/aether_design.md, 8.1 and 12; R616).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_save::DreamWay;

use crate::wake_at::WakeAt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A trip that begins in the next tick.
///
/// Whoever wants one writes it into the session and does nothing else, so
/// one place alone sets out (`Session::tick_dream_trip`), and a command has
/// no error of the disk to report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DreamTrip {
  /// Into the dream, and how he fell asleep.
  Into(DreamWay),
  /// Home, and where he wakes.
  Home(WakeAt),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
