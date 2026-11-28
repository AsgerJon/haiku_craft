//! StairsShape: stair corners (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The corner shape of a stairs block (L1527).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StairsShape {
  /// A straight step.
  Straight,
  /// An inner corner to the left.
  InnerLeft,
  /// An inner corner to the right.
  InnerRight,
  /// An outer corner to the left.
  OuterLeft,
  /// An outer corner to the right.
  OuterRight,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StairsShape {
  /// Every member in `index` order.
  pub const ALL: [StairsShape; 5] = [
    StairsShape::Straight,
    StairsShape::InnerLeft,
    StairsShape::InnerRight,
    StairsShape::OuterLeft,
    StairsShape::OuterRight,
  ];

  /// The stored property value (Straight 0 to OuterRight 4).
  pub fn index(self) -> u8 {
    match self {
      StairsShape::Straight => 0,
      StairsShape::InnerLeft => 1,
      StairsShape::InnerRight => 2,
      StairsShape::OuterLeft => 3,
      StairsShape::OuterRight => 4,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 5 or more.
  pub fn from_index(i: u8) -> StairsShape {
    match i {
      0 => StairsShape::Straight,
      1 => StairsShape::InnerLeft,
      2 => StairsShape::InnerRight,
      3 => StairsShape::OuterLeft,
      4 => StairsShape::OuterRight,
      _ => panic!("stairs_shape index {i} is outside 0..=4"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      StairsShape::Straight => "straight",
      StairsShape::InnerLeft => "inner_left",
      StairsShape::InnerRight => "inner_right",
      StairsShape::OuterLeft => "outer_left",
      StairsShape::OuterRight => "outer_right",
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
  fn from_index_inverts_index() {
    for v in StairsShape::ALL {
      assert_eq!(StairsShape::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    StairsShape::from_index(5);
  }
}
