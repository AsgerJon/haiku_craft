//! OreKind: the overworld ores (Spec 4.4.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The mineral of an overworld ore, in stone or deepslate
/// (Spec 4.4.4 (L1617-L1636)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OreKind {
  /// Coal Ore (L1619).
  Coal,
  /// Iron Ore (L1623).
  Iron,
  /// Copper Ore (L1621).
  Copper,
  /// Gold Ore (L1625).
  Gold,
  /// Redstone Ore (L1630).
  Redstone,
  /// Lapis Lazuli Ore (L1628).
  Lapis,
  /// Diamond Ore (L1632).
  Diamond,
  /// Emerald Ore (L1634).
  Emerald,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OreKind {
  /// Every member in declaration order.
  pub const ALL: [OreKind; 8] = [
    OreKind::Coal,
    OreKind::Iron,
    OreKind::Copper,
    OreKind::Gold,
    OreKind::Redstone,
    OreKind::Lapis,
    OreKind::Diamond,
    OreKind::Emerald,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      OreKind::Coal => "coal",
      OreKind::Iron => "iron",
      OreKind::Copper => "copper",
      OreKind::Gold => "gold",
      OreKind::Redstone => "redstone",
      OreKind::Lapis => "lapis",
      OreKind::Diamond => "diamond",
      OreKind::Emerald => "emerald",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
