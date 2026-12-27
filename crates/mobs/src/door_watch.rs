//! DoorWatch: a door that a villager has moved and that is put back
//! (villager document, 16.4; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, EntityId};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One door that a villager opened, or closed when it stood sideways, and
/// that goes back to the state it had when nobody needs it any more. The
/// store keeps the list, so that the door is closed too when the villager
/// dies or is carried off in the doorway.
///
/// APPROX: the list is not saved. A save, or a chunk that is unloaded, in
/// the moment in which the door stands open leaves it open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DoorWatch {
  /// A half of the door.
  pub(crate) door: BlockPos,
  /// The value of `PropertyKey::Open` that it had before it was moved.
  pub(crate) was: u8,
  /// The villager that moved it last.
  pub(crate) opener: EntityId,
  /// The game time at which that villager had left the doorway, `None` while
  /// it is in it or before it.
  pub(crate) left: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
