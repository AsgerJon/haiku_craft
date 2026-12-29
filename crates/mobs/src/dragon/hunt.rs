//! Hunt: what the dragon is about (docs/dragon_design.md, 6.3 and 14.4;
//! R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What she does within an act of the story. No save keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hunt {
  /// She goes round the towers.
  Ring,
  /// She flies to what is left of this tower.
  ToRuin(u8),
  /// She goes round it and strikes.
  AtRuin(u8),
  /// She goes round the middle and gathers for a pass.
  Round,
  /// She flies to where the line of a pass begins.
  WayIn,
  /// She has roared and comes at him in a straight line.
  Line,
  /// She climbs again behind him, or behind a pass that she broke off.
  Climb,
  /// He hides. She stands in the air over him and spits.
  Volley,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
