//! MoveResult: the outcome of sweeping a box through the world.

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

/// The motion `World::move_aabb` allowed and the axes that collided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoveResult {
  /// The motion actually made, after collisions and any step up.
  pub motion: Vec3,
  /// The box was stopped while moving down (Spec 5.3.1).
  pub on_ground: bool,
  /// X motion was cut short.
  pub hit_x: bool,
  /// Y motion was cut short.
  pub hit_y: bool,
  /// Z motion was cut short.
  pub hit_z: bool,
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
  fn derive_class_is_copy_since_it_fits_32_bytes() {
    assert!(std::mem::size_of::<MoveResult>() <= 32);
    let a = MoveResult {
      motion: Vec3::ZERO,
      on_ground: true,
      hit_x: false,
      hit_y: true,
      hit_z: false,
    };
    let b = a;
    assert_eq!(a, b);
  }
}
