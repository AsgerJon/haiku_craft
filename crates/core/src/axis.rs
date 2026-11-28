//! Axis: the three coordinate axes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the three coordinate axes (Spec 1.1.1).
///
/// Stored as a block property value through `index` (X 0, Y 1, Z 2),
/// as section 3.0 of the architecture fixes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Axis {
  /// East-west axis.
  X,
  /// Vertical axis.
  Y,
  /// North-south axis.
  Z,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Axis {
  /// The stored property value: X 0, Y 1, Z 2.
  pub fn index(self) -> u8 {
    match self {
      Axis::X => 0,
      Axis::Y => 1,
      Axis::Z => 2,
    }
  }

  /// The axis stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is greater than 2.
  pub fn from_index(i: u8) -> Axis {
    match i {
      0 => Axis::X,
      1 => Axis::Y,
      2 => Axis::Z,
      _ => panic!("axis index {i} is outside 0..=2"),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn index_is_x_0_y_1_z_2() {
    assert_eq!(Axis::X.index(), 0);
    assert_eq!(Axis::Y.index(), 1);
    assert_eq!(Axis::Z.index(), 2);
  }

  #[test]
  fn from_index_inverts_index() {
    for axis in [Axis::X, Axis::Y, Axis::Z] {
      assert_eq!(Axis::from_index(axis.index()), axis);
    }
  }

  #[test]
  #[should_panic(expected = "axis index 3")]
  fn from_index_panics_above_2() {
    Axis::from_index(3);
  }
}
