//! TrapAnswer: whether the landing of a drop was found to be a trap
//! (villager document, 16.11; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one villager found out about one landing cell, for `TrapMemory`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TrapAnswer {
  /// Whether it is no trap.
  pub(crate) safe: bool,
  /// The revision of the section that holds the cell at that time. A block
  /// that changes in or beside the section raises it.
  pub(crate) revision: Option<u32>,
  /// The game time from which it has to look again.
  pub(crate) until: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
