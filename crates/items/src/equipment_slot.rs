//! EquipmentSlot: hands and armor slots (6.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ArmorPiece;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A slot the player holds or wears an item in (Spec 6.5.1 (L2553)).
///
/// The animal Body slot is absent (6.5.6 is DEFER).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EquipmentSlot {
  /// The selected hotbar slot.
  Mainhand,
  /// The off-hand slot (shields).
  Offhand,
  /// Helmets.
  Head,
  /// Chestplates.
  Chest,
  /// Leggings.
  Legs,
  /// Boots.
  Feet,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EquipmentSlot {
  /// The slot piece `p` is worn in; armor counts only there
  /// (L2553).
  pub fn for_piece(p: ArmorPiece) -> EquipmentSlot {
    match p {
      ArmorPiece::Helmet => EquipmentSlot::Head,
      ArmorPiece::Chestplate => EquipmentSlot::Chest,
      ArmorPiece::Leggings => EquipmentSlot::Legs,
      ArmorPiece::Boots => EquipmentSlot::Feet,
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
  fn spec_6_5_1_each_piece_has_its_own_slot() {
    assert_eq!(
      EquipmentSlot::for_piece(ArmorPiece::Helmet),
      EquipmentSlot::Head
    );
    assert_eq!(
      EquipmentSlot::for_piece(ArmorPiece::Chestplate),
      EquipmentSlot::Chest
    );
    assert_eq!(
      EquipmentSlot::for_piece(ArmorPiece::Leggings),
      EquipmentSlot::Legs
    );
    assert_eq!(
      EquipmentSlot::for_piece(ArmorPiece::Boots),
      EquipmentSlot::Feet
    );
  }
}
