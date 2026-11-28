//! Biome: the v1 overworld biomes (Spec 2.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the 14 v1 biomes (Spec 2.6.2, R7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Biome {
  /// Plains (L620).
  Plains,
  /// Forest (Spec 2.6.2).
  Forest,
  /// Birch Forest (Spec 2.6.2).
  BirchForest,
  /// Taiga (Spec 2.6.2).
  Taiga,
  /// Snowy Plains (Spec 2.6.2).
  SnowyPlains,
  /// Desert (Spec 2.6.2).
  Desert,
  /// Savanna (Spec 2.6.2).
  Savanna,
  /// Swamp (Spec 2.6.2).
  Swamp,
  /// Windswept Hills (Spec 2.6.2).
  WindsweptHills,
  /// Beach (Spec 2.6.2).
  Beach,
  /// River (Spec 2.6.2).
  River,
  /// Frozen River (Spec 2.6.2).
  FrozenRiver,
  /// Ocean (Spec 2.6.2).
  Ocean,
  /// Frozen Ocean (Spec 2.6.2).
  FrozenOcean,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Biome {
  /// Every member in declaration order.
  pub const ALL: [Biome; 14] = [
    Biome::Plains,
    Biome::Forest,
    Biome::BirchForest,
    Biome::Taiga,
    Biome::SnowyPlains,
    Biome::Desert,
    Biome::Savanna,
    Biome::Swamp,
    Biome::WindsweptHills,
    Biome::Beach,
    Biome::River,
    Biome::FrozenRiver,
    Biome::Ocean,
    Biome::FrozenOcean,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      Biome::Plains => "plains",
      Biome::Forest => "forest",
      Biome::BirchForest => "birch_forest",
      Biome::Taiga => "taiga",
      Biome::SnowyPlains => "snowy_plains",
      Biome::Desert => "desert",
      Biome::Savanna => "savanna",
      Biome::Swamp => "swamp",
      Biome::WindsweptHills => "windswept_hills",
      Biome::Beach => "beach",
      Biome::River => "river",
      Biome::FrozenRiver => "frozen_river",
      Biome::Ocean => "ocean",
      Biome::FrozenOcean => "frozen_ocean",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
