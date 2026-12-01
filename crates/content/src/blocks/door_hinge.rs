//! DoorHinge: the side of a door its panel turns about (Spec 4.2, R372).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The hinge side of a door, as seen from its facing (L1528; R372).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DoorHinge {
  /// The hinge on the left of the facing.
  Left,
  /// The hinge on the right of the facing.
  Right,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DoorHinge {
  /// Every member in `index` order.
  pub const ALL: [DoorHinge; 2] = [DoorHinge::Left, DoorHinge::Right];

  /// The stored property value (Left 0, Right 1).
  pub fn index(self) -> u8 {
    match self {
      DoorHinge::Left => 0,
      DoorHinge::Right => 1,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 2 or more.
  pub fn from_index(i: u8) -> DoorHinge {
    match i {
      0 => DoorHinge::Left,
      1 => DoorHinge::Right,
      _ => panic!("door_hinge index {i} is outside 0..=1"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      DoorHinge::Left => "left",
      DoorHinge::Right => "right",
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
  fn r372_from_index_inverts_index() {
    for v in DoorHinge::ALL {
      assert_eq!(DoorHinge::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn r372_from_index_panics_past_the_end() {
    DoorHinge::from_index(2);
  }
}
