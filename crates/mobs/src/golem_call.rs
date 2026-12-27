//! GolemCall: what makes a villager call for an iron golem (villager
//! document, 13.3; R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a villager calls for an iron golem. It decides how many villagers
/// have to agree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GolemCall {
  /// It has just exchanged opinions with another one.
  Talking,
  /// It panics.
  Panicking,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GolemCall {
  /// How many villagers near the caller have to qualify, the caller
  /// included (villager document, 13.3).
  pub(crate) fn needed(self) -> usize {
    match self {
      GolemCall::Talking => 5,
      GolemCall::Panicking => 3,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
