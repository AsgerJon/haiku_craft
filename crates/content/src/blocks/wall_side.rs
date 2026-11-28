//! WallSide: one side of a wall (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The arm a wall shows towards one side (L1532).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WallSide {
  /// No arm.
  None,
  /// A low arm.
  Low,
  /// A full-height arm.
  Tall,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WallSide {
  /// Every member in `index` order.
  pub const ALL: [WallSide; 3] =
    [WallSide::None, WallSide::Low, WallSide::Tall];

  /// The stored property value (None 0, Low 1, Tall 2).
  pub fn index(self) -> u8 {
    match self {
      WallSide::None => 0,
      WallSide::Low => 1,
      WallSide::Tall => 2,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 3 or more.
  pub fn from_index(i: u8) -> WallSide {
    match i {
      0 => WallSide::None,
      1 => WallSide::Low,
      2 => WallSide::Tall,
      _ => panic!("wall_side index {i} is outside 0..=2"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      WallSide::None => "none",
      WallSide::Low => "low",
      WallSide::Tall => "tall",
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
    for v in WallSide::ALL {
      assert_eq!(WallSide::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    WallSide::from_index(3);
  }
}
