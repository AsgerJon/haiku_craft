//! TallFlower: the two-block flowers (Spec 4.4.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A two-block-tall flower of Spec 4.4.7 (L1685).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TallFlower {
  /// Sunflower (L1685).
  Sunflower,
  /// Lilac (L1685).
  Lilac,
  /// Rose Bush (L1685).
  RoseBush,
  /// Peony (L1685).
  Peony,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallFlower {
  /// Every member in declaration order.
  pub const ALL: [TallFlower; 4] = [
    TallFlower::Sunflower,
    TallFlower::Lilac,
    TallFlower::RoseBush,
    TallFlower::Peony,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      TallFlower::Sunflower => "sunflower",
      TallFlower::Lilac => "lilac",
      TallFlower::RoseBush => "rose_bush",
      TallFlower::Peony => "peony",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
