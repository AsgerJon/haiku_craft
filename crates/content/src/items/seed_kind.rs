//! SeedKind: the seed items (Spec 4.4.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A seed item that plants a crop or a stem (L1692).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeedKind {
  /// Wheat Seeds, plant Wheat (L1692).
  Wheat,
  /// Beetroot Seeds, plant Beetroots (L1692).
  Beetroot,
  /// Pumpkin Seeds, plant a Pumpkin Stem (L1692).
  Pumpkin,
  /// Melon Seeds, plant a Melon Stem (L1692).
  Melon,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SeedKind {
  /// Every member in declaration order.
  pub const ALL: [SeedKind; 4] = [
    SeedKind::Wheat,
    SeedKind::Beetroot,
    SeedKind::Pumpkin,
    SeedKind::Melon,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      SeedKind::Wheat => "wheat",
      SeedKind::Beetroot => "beetroot",
      SeedKind::Pumpkin => "pumpkin",
      SeedKind::Melon => "melon",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
