//! RouteStep: one step of a creature from a column into the next (R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::stand::Stand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A step that `StepRules` allow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RouteStep {
  /// Where it ends.
  pub(crate) to: Stand,
  /// What it costs, 10 for a level one.
  pub(crate) cost: u32,
  /// A half of the door that has to be opened or closed first.
  pub(crate) door: Option<BlockPos>,
  /// Whether nothing leads back from its end, so that somebody has to look
  /// first whether that is a trap (villager document, 16.2; R577). The plain
  /// rules do not ask, and it is false.
  pub(crate) one_way: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
