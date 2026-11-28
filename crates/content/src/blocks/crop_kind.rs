//! CropKind: the farmland crops (Spec 4.4.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A crop planted on farmland (Spec 4.4.7 (L1689)).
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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CropKind {
  /// Every member in declaration order.
  pub const ALL: [CropKind; 4] = [
    CropKind::Wheat,
    CropKind::Carrots,
    CropKind::Potatoes,
    CropKind::Beetroots,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      CropKind::Wheat => "wheat",
      CropKind::Carrots => "carrots",
      CropKind::Potatoes => "potatoes",
      CropKind::Beetroots => "beetroots",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
