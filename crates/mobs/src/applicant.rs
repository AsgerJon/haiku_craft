//! Applicant: a villager that waits for its turn to look for a way (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One in the line of the `SearchDesk` (villager document, 16.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Applicant {
  /// Who waits.
  pub(crate) id: EntityId,
  /// Whether it is in danger.
  pub(crate) urgent: bool,
  /// The game time at which it was sent away first.
  pub(crate) since: u64,
  /// The game time at which it asked last.
  pub(crate) asked: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
