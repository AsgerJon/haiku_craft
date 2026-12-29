//! Manner: how the dragon holds her body (docs/dragon_design.md, 6.1, 8.1
//! and 8.2; R645, R701).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::HER_DEATH;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What her wings, her neck and her legs do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Manner {
  /// She flies where her way leads.
  Flies,
  /// She stands in the air and looks at him.
  Hangs,
  /// The sixth arrow has struck, so many ticks ago.
  Dies(u32),
  /// A hand has struck her, so many ticks of that act ago.
  Yields(u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Manner {
  /// Whether she goes where her way leads, so that her body and her tail lie
  /// on it: also in the tumbling and in the last ascent.
  pub(crate) fn flies(self) -> bool {
    match self {
      Manner::Flies => true,
      Manner::Dies(clock) => clock < HER_DEATH.0,
      Manner::Hangs | Manner::Yields(_) => false,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
