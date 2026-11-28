//! PlaceContext: everything a block placement needs to know.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::{Aabb, BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A placement request for `World::place_block`.
///
/// `pos` is the cell next to the clicked face (`against` offset by
/// `face`); a slab or snow layer may instead merge into `against`.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceContext {
  /// The block to place.
  pub block: BlockKind,
  /// The cell the block goes into.
  pub pos: BlockPos,
  /// The block that was clicked.
  pub against: BlockPos,
  /// The face of `against` that was clicked.
  pub face: Direction,
  /// The world point where the click met `against`.
  pub hit: Vec3,
  /// The placer's yaw in degrees (architecture 4.4).
  pub yaw: f32,
  /// The placer's pitch in degrees, +90 looking down.
  pub pitch: f32,
  /// Whether the placer is sneaking.
  pub sneaking: bool,
  /// Entity boxes the new block must not overlap.
  pub blockers: Vec<Aabb>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn contexts_compare_by_value() {
    let a = PlaceContext {
      block: BlockKind::Dirt,
      pos: BlockPos::new(0, 1, 0),
      against: BlockPos::new(0, 0, 0),
      face: Direction::Up,
      hit: Vec3::new(0.5, 1.0, 0.5),
      yaw: 0.0,
      pitch: 45.0,
      sneaking: false,
      blockers: Vec::new(),
    };
    assert_eq!(a.clone(), a);
  }
}
