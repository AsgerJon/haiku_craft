//! Home: a place where the player can wake (docs/aether_design.md, 7;
//! R618).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::respawn_point::RespawnPoint;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A bed or a respawn anchor that he made his respawn point once, so that
/// a dream can lead back to it (R618).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Home {
  /// The bed or the anchor.
  pub point: RespawnPoint,
  /// The day of the clock on which he used it last; `None` for one that
  /// comes from an older file, which knew no day.
  pub day: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
