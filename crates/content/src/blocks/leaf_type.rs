//! LeafType: the leaf blocks of the tree woods (Spec 4.4.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::WoodType;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One leaf block of Spec 4.4.6 (L1675).
///
/// Poplar has three leaf colours; Azalea leaves are absent (R75).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LeafType {
  /// Oak Leaves (L1675).
  Oak,
  /// Spruce Leaves (L1675).
  Spruce,
  /// Birch Leaves (L1675).
  Birch,
  /// Jungle Leaves (L1675).
  Jungle,
  /// Acacia Leaves (L1675).
  Acacia,
  /// Cherry Leaves (L1675).
  Cherry,
  /// Dark Oak Leaves (L1675).
  DarkOak,
  /// Pale Oak Leaves (L1675).
  PaleOak,
  /// Mangrove Leaves (L1675).
  Mangrove,
  /// Red Poplar Leaves (L1675).
  RedPoplar,
  /// Orange Poplar Leaves (L1675).
  OrangePoplar,
  /// Yellow Poplar Leaves (L1675).
  YellowPoplar,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LeafType {
  /// Every member in declaration order.
  pub const ALL: [LeafType; 12] = [
    LeafType::Oak,
    LeafType::Spruce,
    LeafType::Birch,
    LeafType::Jungle,
    LeafType::Acacia,
    LeafType::Cherry,
    LeafType::DarkOak,
    LeafType::PaleOak,
    LeafType::Mangrove,
    LeafType::RedPoplar,
    LeafType::OrangePoplar,
    LeafType::YellowPoplar,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      LeafType::Oak => "oak",
      LeafType::Spruce => "spruce",
      LeafType::Birch => "birch",
      LeafType::Jungle => "jungle",
      LeafType::Acacia => "acacia",
      LeafType::Cherry => "cherry",
      LeafType::DarkOak => "dark_oak",
      LeafType::PaleOak => "pale_oak",
      LeafType::Mangrove => "mangrove",
      LeafType::RedPoplar => "red_poplar",
      LeafType::OrangePoplar => "orange_poplar",
      LeafType::YellowPoplar => "yellow_poplar",
    }
  }

  /// The wood family whose trees carry these leaves (L1675).
  ///
  /// The three Poplar colours all belong to Poplar trees (L817).
  pub fn wood(self) -> WoodType {
    match self {
      LeafType::Oak => WoodType::Oak,
      LeafType::Spruce => WoodType::Spruce,
      LeafType::Birch => WoodType::Birch,
      LeafType::Jungle => WoodType::Jungle,
      LeafType::Acacia => WoodType::Acacia,
      LeafType::Cherry => WoodType::Cherry,
      LeafType::DarkOak => WoodType::DarkOak,
      LeafType::PaleOak => WoodType::PaleOak,
      LeafType::Mangrove => WoodType::Mangrove,
      LeafType::RedPoplar
      | LeafType::OrangePoplar
      | LeafType::YellowPoplar => WoodType::Poplar,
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
  fn spec_4_4_6_every_wood_has_leaves() {
    for wood in WoodType::ALL {
      assert!(LeafType::ALL.iter().any(|l| l.wood() == wood), "{wood:?}");
    }
  }
}
