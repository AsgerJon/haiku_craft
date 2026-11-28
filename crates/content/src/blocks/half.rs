//! Half: top or bottom of stairs (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The vertical half that stairs occupy (L1525).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Half {
  /// The lower half.
  Bottom,
  /// The upper half.
  Top,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Half {
  /// Every member in `index` order.
  pub const ALL: [Half; 2] = [Half::Bottom, Half::Top];

  /// The stored property value (Bottom 0, Top 1).
  pub fn index(self) -> u8 {
    match self {
      Half::Bottom => 0,
      Half::Top => 1,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 2 or more.
  pub fn from_index(i: u8) -> Half {
    match i {
      0 => Half::Bottom,
      1 => Half::Top,
      _ => panic!("half index {i} is outside 0..=1"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      Half::Bottom => "bottom",
      Half::Top => "top",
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
    for v in Half::ALL {
      assert_eq!(Half::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    Half::from_index(2);
  }
}
