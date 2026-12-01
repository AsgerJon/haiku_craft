//! CropKind: the crops of Spec 4.4.7. Four sit on farmland; Nether Wart
//! (R256) sits on Soul Sand.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A crop planted on farmland (Spec 4.4.7 (L1689)), or Nether Wart
/// planted on Soul Sand (L1687, L1793).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CropKind {
  /// Wheat, age 0 to 7 (L1689).
  Wheat,
  /// Carrots, age 0 to 7 (L1689).
  Carrots,
  /// Potatoes, age 0 to 7 (L1689).
  Potatoes,
  /// Beetroots, age 0 to 3 (L1689).
  Beetroots,
  /// Nether Wart, age 0 to 3, on Soul Sand (L1687, L1793). R256.
  NetherWart,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CropKind {
  /// Every member in declaration order.
  pub const ALL: [CropKind; 5] = [
    CropKind::Wheat,
    CropKind::Carrots,
    CropKind::Potatoes,
    CropKind::Beetroots,
    CropKind::NetherWart,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      CropKind::Wheat => "wheat",
      CropKind::Carrots => "carrots",
      CropKind::Potatoes => "potatoes",
      CropKind::Beetroots => "beetroots",
      CropKind::NetherWart => "nether_wart",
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
  fn r256_nether_wart_is_the_fifth_crop_and_is_named_nether_wart() {
    assert_eq!(CropKind::ALL.len(), 5);
    assert_eq!(CropKind::ALL[4], CropKind::NetherWart);
    assert_eq!(CropKind::NetherWart.name(), "nether_wart");
  }
}
