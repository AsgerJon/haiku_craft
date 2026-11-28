//! SlabType: the slab state (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which part of the cell a slab fills (L1526).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlabType {
  /// The lower half.
  Bottom,
  /// The upper half.
  Top,
  /// Both halves.
  Double,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SlabType {
  /// Every member in `index` order.
  pub const ALL: [SlabType; 3] =
    [SlabType::Bottom, SlabType::Top, SlabType::Double];

  /// The stored property value (Bottom 0, Top 1, Double 2).
  pub fn index(self) -> u8 {
    match self {
      SlabType::Bottom => 0,
      SlabType::Top => 1,
      SlabType::Double => 2,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 3 or more.
  pub fn from_index(i: u8) -> SlabType {
    match i {
      0 => SlabType::Bottom,
      1 => SlabType::Top,
      2 => SlabType::Double,
      _ => panic!("slab_type index {i} is outside 0..=2"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      SlabType::Bottom => "bottom",
      SlabType::Top => "top",
      SlabType::Double => "double",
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
    for v in SlabType::ALL {
      assert_eq!(SlabType::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    SlabType::from_index(3);
  }
}
