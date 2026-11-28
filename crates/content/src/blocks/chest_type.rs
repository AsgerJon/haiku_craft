//! ChestType: single or double chest halves.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Whether a chest stands alone or is one half of a double chest
/// (L1531).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChestType {
  /// A lone chest.
  Single,
  /// The left half of a double chest.
  Left,
  /// The right half of a double chest.
  Right,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChestType {
  /// Every member in `index` order.
  pub const ALL: [ChestType; 3] =
    [ChestType::Single, ChestType::Left, ChestType::Right];

  /// The stored property value (Single 0, Left 1, Right 2).
  pub fn index(self) -> u8 {
    match self {
      ChestType::Single => 0,
      ChestType::Left => 1,
      ChestType::Right => 2,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 3 or more.
  pub fn from_index(i: u8) -> ChestType {
    match i {
      0 => ChestType::Single,
      1 => ChestType::Left,
      2 => ChestType::Right,
      _ => panic!("chest_type index {i} is outside 0..=2"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      ChestType::Single => "single",
      ChestType::Left => "left",
      ChestType::Right => "right",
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
    for v in ChestType::ALL {
      assert_eq!(ChestType::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    ChestType::from_index(3);
  }
}
