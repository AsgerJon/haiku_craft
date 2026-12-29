//! SkyTower: a tower of the stage as the dragon sees it
//! (docs/dragon_design.md, 14.4; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where a tower stands. Whether it stands is in the record of the story.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyTower {
  /// The middle of the floor on which its crystal lands: the top of the
  /// obsidian, four layers over the ground.
  pub pit: Vec3,
  /// How far its walls stand from its middle on each axis, in blocks.
  pub half: f64,
  /// The layer in which the middle of its crystal floats.
  pub seat: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
