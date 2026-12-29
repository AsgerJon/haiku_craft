//! WakeAt: a place in which the player can wake from the dream
//! (docs/aether_design.md, 7 and 12; R616).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A place where he can wake: a bed or an anchor by its dimension and cell,
/// or the spawn of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WakeAt {
  /// The bed or the anchor in this cell of this dimension.
  Home(DimensionId, BlockPos),
  /// The place where the world begins.
  WorldSpawn,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
