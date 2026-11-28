//! MineralKind: the metal, gem, and raw blocks (Spec 4.4.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A storage block of Spec 4.4.4 (L1640).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MineralKind {
  /// Block of Coal (L1640).
  Coal,
  /// Block of Iron (L1640).
  Iron,
  /// Block of Gold (L1640).
  Gold,
  /// Block of Redstone (L1640).
  Redstone,
  /// Block of Lapis Lazuli (L1640).
  Lapis,
  /// Block of Diamond (L1640).
  Diamond,
  /// Block of Emerald (L1640).
  Emerald,
  /// Block of Raw Iron (L1640).
  RawIron,
  /// Block of Raw Copper (L1640).
  RawCopper,
  /// Block of Raw Gold (L1640).
  RawGold,
  /// Block of Netherite, diamond tier (Spec 4.4.4 (L1640)).
  Netherite,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MineralKind {
  /// Every member in declaration order.
  pub const ALL: [MineralKind; 11] = [
    MineralKind::Coal,
    MineralKind::Iron,
    MineralKind::Gold,
    MineralKind::Redstone,
    MineralKind::Lapis,
    MineralKind::Diamond,
    MineralKind::Emerald,
    MineralKind::RawIron,
    MineralKind::RawCopper,
    MineralKind::RawGold,
    MineralKind::Netherite,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      MineralKind::Coal => "coal",
      MineralKind::Iron => "iron",
      MineralKind::Gold => "gold",
      MineralKind::Redstone => "redstone",
      MineralKind::Lapis => "lapis",
      MineralKind::Diamond => "diamond",
      MineralKind::Emerald => "emerald",
      MineralKind::RawIron => "raw_iron",
      MineralKind::RawCopper => "raw_copper",
      MineralKind::RawGold => "raw_gold",
      MineralKind::Netherite => "netherite",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
