//! Commute: how far it is from the job site of a villager to its bed
//! (villager document, 16.7; R577).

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

/// The walk between the bed and the job site of one villager, as it was
/// found last. It says nothing about other places than these two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Commute {
  /// The head half of the bed.
  pub(crate) bed: BlockPos,
  /// The job site.
  pub(crate) site: BlockPos,
  /// The length of the way between them, in cells.
  pub(crate) cells: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
