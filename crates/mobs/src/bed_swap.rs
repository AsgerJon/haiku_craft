//! BedSwap: two villagers that may swap their beds (villager document, 16.7;
//! R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;

use crate::villager::commute::Commute;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Two villagers whose walks between bed and job site could become shorter
/// if each took the bed of the other one. Whether they do is known when the
/// two new ways have been looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BedSwap {
  /// The two.
  pub(crate) pair: [EntityId; 2],
  /// The walk of each as it is now.
  pub(crate) walks: [Commute; 2],
  /// The most cells that the swap can save.
  pub(crate) most: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
