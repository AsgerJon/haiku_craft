//! SleepState: awake, asleep, waking (Spec 9.8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Whether the player lies in bed, and for how long (Spec 9.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SleepState {
  /// Not in bed.
  Awake,
  /// Lying in bed.
  Asleep {
    /// The head half of the bed, as `Player::start_sleeping` receives.
    bed: BlockPos,
    /// Ticks since the player lay down.
    ticks: u32,
  },
  /// Rising from bed.
  Waking {
    /// Ticks since the player began to rise, up to `WAKE_UP_TICKS`.
    ticks: u32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
