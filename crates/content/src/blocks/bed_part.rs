//! BedPart: the two halves of a bed (Spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which half of a bed a cell holds (L1530).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BedPart {
  /// The foot half.
  Foot,
  /// The head half, which drops the bed.
  Head,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BedPart {
  /// Every member in `index` order.
  pub const ALL: [BedPart; 2] = [BedPart::Foot, BedPart::Head];

  /// The stored property value (Foot 0, Head 1).
  pub fn index(self) -> u8 {
    match self {
      BedPart::Foot => 0,
      BedPart::Head => 1,
    }
  }

  /// The member stored as `i`, the inverse of `index`.
  ///
  /// # Panics
  ///
  /// When `i` is 2 or more.
  pub fn from_index(i: u8) -> BedPart {
    match i {
      0 => BedPart::Foot,
      1 => BedPart::Head,
      _ => panic!("bed_part index {i} is outside 0..=1"),
    }
  }

  /// The snake_case value name used in state text.
  pub fn name(self) -> &'static str {
    match self {
      BedPart::Foot => "foot",
      BedPart::Head => "head",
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
    for v in BedPart::ALL {
      assert_eq!(BedPart::from_index(v.index()), v);
    }
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn from_index_panics_past_the_end() {
    BedPart::from_index(2);
  }
}
