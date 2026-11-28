//! ArmorPiece: the four player armour slots (Spec 6.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Unit durability per piece: Helmet, Chestplate, Leggings, Boots
/// (L2559).
const UNIT_DURABILITY: [u16; 4] = [11, 16, 15, 13];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An armour piece worn by the player (L2553).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArmorPiece {
  /// Head slot.
  Helmet,
  /// Chest slot.
  Chestplate,
  /// Legs slot.
  Leggings,
  /// Feet slot.
  Boots,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmorPiece {
  /// Every member in declaration order.
  pub const ALL: [ArmorPiece; 4] = [
    ArmorPiece::Helmet,
    ArmorPiece::Chestplate,
    ArmorPiece::Leggings,
    ArmorPiece::Boots,
  ];

  /// The snake_case name used in item names.
  pub fn name(self) -> &'static str {
    match self {
      ArmorPiece::Helmet => "helmet",
      ArmorPiece::Chestplate => "chestplate",
      ArmorPiece::Leggings => "leggings",
      ArmorPiece::Boots => "boots",
    }
  }

  /// The position in `ALL`, which indexes per-piece tables.
  pub fn index(self) -> usize {
    match self {
      ArmorPiece::Helmet => 0,
      ArmorPiece::Chestplate => 1,
      ArmorPiece::Leggings => 2,
      ArmorPiece::Boots => 3,
    }
  }

  /// The unit durability the material multiplier scales (L2559).
  pub fn unit_durability(self) -> u16 {
    UNIT_DURABILITY[self.index()]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_6_5_3_unit_durabilities() {
    assert_eq!(ArmorPiece::Helmet.unit_durability(), 11);
    assert_eq!(ArmorPiece::Chestplate.unit_durability(), 16);
    assert_eq!(ArmorPiece::Leggings.unit_durability(), 15);
    assert_eq!(ArmorPiece::Boots.unit_durability(), 13);
  }
}
