//! SkyField: the stage as the dragon sees it (docs/dragon_design.md, 14.4;
//! R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use super::sky_tower::SkyTower;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The places of the stage by which she flies. Nothing in it changes while
/// she lives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkyField {
  /// The middle of the stage at the feet of one who stands there, one layer
  /// over the ground.
  pub middle: Vec3,
  /// How far the island reaches from its middle, in blocks.
  pub rim: f64,
  /// The Archive, the Fork, the Garden and the Stack.
  pub towers: [SkyTower; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
