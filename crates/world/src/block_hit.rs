//! BlockHit: the result of a block raycast.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block a ray met first, the face it entered, and the point.
///
/// Derives `Copy` although it exceeds 32 bytes: it is passed by value
/// (architecture 3.0, R55).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockHit {
  /// The block that was hit.
  pub pos: BlockPos,
  /// The face of that block the ray entered through.
  pub face: Direction,
  /// The world point where the ray met the block's shape.
  pub point: Vec3,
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
  fn hits_compare_by_value() {
    let a = BlockHit {
      pos: BlockPos::new(1, 2, 3),
      face: Direction::Up,
      point: Vec3::new(1.5, 3.0, 3.5),
    };
    let b = a;
    assert_eq!(a, b);
  }
}
