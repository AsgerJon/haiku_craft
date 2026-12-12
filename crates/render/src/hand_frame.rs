//! HandFrame: where the hand of a creature is and which way it faces, so
//! that an item can be drawn in it (R537).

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

/// The frame of a hand in the world: the point where the arm ends, and
/// the three axes of the arm's model space as they stand in the world,
/// after the arm's swing and the creature's turn (R537).
///
/// The arm's model space has x to the creature's left, y up and z ahead,
/// for an arm that hangs down. A point `p` of that space, taken from the
/// hand, is `origin + x * p.x + y * p.y + z * p.z` in the world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HandFrame {
  /// The middle of the lower end of the arm, in the world.
  origin: Vec3,
  /// The world directions of the model's x, y and z axes, each as long
  /// as the model's unit.
  axes: [Vec3; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HandFrame {
  /// A frame at `origin` with the model axes `axes`.
  pub(crate) fn new(origin: Vec3, axes: [Vec3; 3]) -> HandFrame {
    HandFrame { origin, axes }
  }

  /// The world point of the point `p`, given in the arm's model axes
  /// from the hand.
  pub(crate) fn at(&self, p: Vec3) -> Vec3 {
    let [x, y, z] = self.axes;
    self.origin + x * p.x + y * p.y + z * p.z
  }

  /// The hand itself, in the world.
  pub(crate) fn origin(&self) -> Vec3 {
    self.origin
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r537_a_point_is_placed_along_the_axes_from_the_hand() {
    let frame = HandFrame::new(
      Vec3::new(1.0, 2.0, 3.0),
      [
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.0),
      ],
    );
    assert_eq!(frame.at(Vec3::ZERO), frame.origin());
    let p = frame.at(Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(p, Vec3::new(-2.0, 4.0, 4.0));
  }
}
