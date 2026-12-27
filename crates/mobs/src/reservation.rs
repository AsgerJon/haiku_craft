//! Reservation: who may claim a bed or job site first that the player has
//! placed (villager document, 16.7; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::PlaceKind;
use haiku_core::{BlockPos, EntityId};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The first claim of the villagers that stood near when the player placed a
/// bed or a job site: "villagers within 4 cells that could use it have the
/// first claim for 100 ticks, nearest first" (villager document, 16.7).
///
/// It is not saved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Reservation {
  /// The place.
  pub(crate) at: BlockPos,
  /// What it is.
  pub(crate) kind: PlaceKind,
  /// The villagers that have the first claim, the nearest first.
  pub(crate) order: Vec<EntityId>,
  /// The game time at which it ends.
  pub(crate) until: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
