//! WoodType: the overworld tree woods (Spec 4.4.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the ten tree woods of Spec 4.4.5 (L1644) (R75).
///
/// Bamboo, Crimson, and Warped are absent (R75).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WoodType {
  /// Oak (L1644).
  Oak,
  /// Spruce (L1644).
  Spruce,
  /// Birch (L1644).
  Birch,
  /// Jungle (L1644).
  Jungle,
  /// Acacia (L1644).
  Acacia,
  /// Cherry (L1644).
  Cherry,
  /// Dark Oak (L1644).
  DarkOak,
  /// Pale Oak (L1644).
  PaleOak,
  /// Mangrove (L1644).
  Mangrove,
  /// Poplar (L1644).
  Poplar,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WoodType {
  /// Every member in declaration order.
  pub const ALL: [WoodType; 10] = [
    WoodType::Oak,
    WoodType::Spruce,
    WoodType::Birch,
    WoodType::Jungle,
    WoodType::Acacia,
    WoodType::Cherry,
    WoodType::DarkOak,
    WoodType::PaleOak,
    WoodType::Mangrove,
    WoodType::Poplar,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      WoodType::Oak => "oak",
      WoodType::Spruce => "spruce",
      WoodType::Birch => "birch",
      WoodType::Jungle => "jungle",
      WoodType::Acacia => "acacia",
      WoodType::Cherry => "cherry",
      WoodType::DarkOak => "dark_oak",
      WoodType::PaleOak => "pale_oak",
      WoodType::Mangrove => "mangrove",
      WoodType::Poplar => "poplar",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
