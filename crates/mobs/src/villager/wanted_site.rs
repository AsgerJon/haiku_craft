//! WantedSite: the job site a villager is on its way to claim (villager
//! document, 5.2).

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

/// A provisional claim on a job site (villager document, 5.2; R574).
/// Nobody else can claim the site while it stands. It ends when the
/// villager arrives, or after 1,200 ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WantedSite {
  /// The cell of the job site.
  pub at: BlockPos,
  /// The game time (`World::game_time`) at which it was claimed.
  pub since: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
