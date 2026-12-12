//! WoodType: the wood families of Spec 4.4.5 (L1644).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the thirteen woods of Spec 4.4.5 (L1644) (R75).
///
/// The first ten are tree woods. Bamboo is a grass-family wood, and
/// Crimson and Warped are fungus woods that do not burn (L1644).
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
  /// Bamboo, a grass-family wood with Block of Bamboo and Bamboo
  /// Planks (L1644, L1649, L1650). No Wood or Stripped Wood shape
  /// (inferred from L1644). No sapling or leaves (inferred from
  /// L1646). Not built here: bamboo stalks (L2046), and Bamboo Mosaic
  /// with its stairs and slab, which are direct BlockKind variants
  /// (L1650).
  Bamboo,
  /// Crimson, a fungus wood of stems and hyphae (L1644, L1759). The
  /// stem is Log and the hyphae are Wood. Stems and hyphae are 2 / 2
  /// and not flammable (L1759, L1651, L2052). The stripped hardness
  /// 2 / 2 is APPROX (inferred from L1759). No sapling or leaves
  /// (inferred from L1646). Not built here: Nylium and vines (L1759).
  Crimson,
  /// Warped, a fungus wood of stems and hyphae (L1644, L1759). The
  /// stem is Log and the hyphae are Wood. Stems and hyphae are 2 / 2
  /// and not flammable (L1759, L1651, L2052). The stripped hardness
  /// 2 / 2 is APPROX (inferred from L1759). No sapling or leaves
  /// (inferred from L1646). Not built here: Warped Wart Block, Nylium,
  /// and vines (L1759).
  Warped,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WoodType {
  /// Every member in declaration order: the ten tree woods, then
  /// Bamboo, Crimson, and Warped (L1644).
  pub const ALL: [WoodType; 13] = [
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
    WoodType::Bamboo,
    WoodType::Crimson,
    WoodType::Warped,
  ];

  /// Woods with a sapling: the ten tree woods (L1646, L1679). Bamboo,
  /// Crimson, and Warped have none (inferred from L1646).
  pub const WITH_SAPLING: [WoodType; 10] = [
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

  /// Woods with leaves: the ten tree woods (L1646, L1675). Bamboo,
  /// Crimson, and Warped have none (inferred from L1646). Azalea
  /// leaves (L1675) are not built, and Poplar is one member rather
  /// than the Red, Orange, and Yellow Poplar leaves (L1675).
  pub const WITH_LEAVES: [WoodType; 10] = [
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

  /// Woods with a boat: the ten tree woods, and Bamboo, whose boat is a
  /// raft (L3828; R554).
  pub const WITH_BOAT: [WoodType; 11] = [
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
    WoodType::Bamboo,
  ];

  /// Woods with a Wood and Stripped Wood shape (design rule): the ten
  /// tree woods plus Crimson and Warped (L1646, L1649, L1759). Bamboo
  /// has none (inferred from L1644).
  pub const WITH_BARK: [WoodType; 12] = [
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
    WoodType::Crimson,
    WoodType::Warped,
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
      WoodType::Bamboo => "bamboo",
      WoodType::Crimson => "crimson",
      WoodType::Warped => "warped",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
