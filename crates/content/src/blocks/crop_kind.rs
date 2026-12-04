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

  /// The largest age of the crop: 7 for Wheat, Carrots, and Potatoes
  /// (L1689), and 3 for Beetroots (L1689) and Nether Wart (L1687).
  pub fn max_age(self) -> u8 {
    match self {
      CropKind::Wheat | CropKind::Carrots | CropKind::Potatoes => 7,
      CropKind::Beetroots | CropKind::NetherWart => 3,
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

  #[test]
  fn issue_crop_textures_max_age_is_the_last_stage_of_each_crop() {
    assert_eq!(CropKind::Wheat.max_age(), 7);
    assert_eq!(CropKind::Carrots.max_age(), 7);
    assert_eq!(CropKind::Potatoes.max_age(), 7);
    assert_eq!(CropKind::Beetroots.max_age(), 3);
    assert_eq!(CropKind::NetherWart.max_age(), 3);
  }
}
