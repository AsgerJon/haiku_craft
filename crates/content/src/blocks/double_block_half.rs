//! DoubleBlockHalf: the halves of two-block plants (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which cell of a two-block-tall block this is (L1525).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DoubleBlockHalf {
  /// The lower cell.
  Lower,
  /// The upper cell.
  Upper,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DoubleBlockHalf {
  /// Every member in `index` order.
  pub const ALL: [DoubleBlockHalf; 2] =
    [DoubleBlockHalf::Lower, DoubleBlockHalf::Upper];

  /// The stored property value (Lower 0, Upper 1).
  pub fn index(self) -> u8 {
    match self {
      DoubleBlockHalf::Lower => 0,
      DoubleBlockHalf::Upper => 1,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 2 or more.
  pub fn from_index(i: u8) -> DoubleBlockHalf {
    match i {
      0 => DoubleBlockHalf::Lower,
      1 => DoubleBlockHalf::Upper,
      _ => panic!("double_block_half index {i} is outside 0..=1"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      DoubleBlockHalf::Lower => "lower",
      DoubleBlockHalf::Upper => "upper",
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
    for v in DoubleBlockHalf::ALL {
      assert_eq!(DoubleBlockHalf::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    DoubleBlockHalf::from_index(2);
  }
}
