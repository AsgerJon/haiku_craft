//! WakePoint: one place in the list from which he picks where he wakes
//! (docs/aether_design.md, 7; R618).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};
use haiku_player::RespawnKind;

use crate::wake_at::WakeAt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the places where he can wake, as the list of them knows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WakePoint {
  /// The place by its key.
  pub at: WakeAt,
  /// The dimension in which it lies.
  pub dimension: DimensionId,
  /// The cell of the bed or the anchor, or the spawn cell of the world.
  pub pos: BlockPos,
  /// Whether it is a bed or an anchor; `None` for the spawn of the world.
  pub kind: Option<RespawnKind>,
  /// The day on which he used it last; `None` for the spawn of the world
  /// and for a home from an older file.
  pub day: Option<u64>,
  /// Whether it is his respawn point.
  pub yours: bool,
  /// Whether he fell asleep in it for the dream that goes on.
  pub asleep_here: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
