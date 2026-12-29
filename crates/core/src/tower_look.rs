//! TowerLook: which stones of a tower stand (docs/dragon_design.md, 7.3;
//! R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What is to be seen of a tower. The default is one that is whole.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TowerLook {
  /// Whether its crystal has blown up, which leaves a crown of walls.
  pub blown: bool,
  /// Which sixths of the ruin the dragon has struck down, one bit each.
  pub struck: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TowerLook {
  /// All that is left at the end: every sixth is struck down.
  pub const RUIN: TowerLook = TowerLook {
    blown: true,
    struck: 63,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
