//! Biome: the overworld biomes of Spec 2.6.2.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One overworld biome of Spec 2.6.2.
///
/// The 38 surface variants after the first 14 have rows in the catalog
/// (Stage A). Selection yields them by the spec's tables (Stage B, Spec
/// 2.5). Their trees, plants, and surface blocks still follow the fold
/// named in the gen crate until a later feature stage.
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
  /// Sunflower Plains (Spec 2.6.2, L621).
  SunflowerPlains,
  /// Meadow (Spec 2.6.2, L622).
  Meadow,
  /// Cherry Grove (Spec 2.6.2, L623).
  CherryGrove,
  /// Savanna Plateau (Spec 2.6.2, L624).
  SavannaPlateau,
  /// Windswept Savanna (Spec 2.6.2, L624).
  WindsweptSavanna,
  /// Old Growth Birch Forest (Spec 2.6.2, L629).
  OldGrowthBirchForest,
  /// Dark Forest (Spec 2.6.2, L630).
  DarkForest,
  /// Flower Forest (Spec 2.6.2, L631).
  FlowerForest,
  /// Dappled Forest (Spec 2.6.2, L632).
  DappledForest,
  /// Pale Garden (Spec 2.6.2, L633).
  PaleGarden,
  /// Snowy Taiga (Spec 2.6.2, L635).
  SnowyTaiga,
  /// Old Growth Pine Taiga (Spec 2.6.2, L636).
  OldGrowthPineTaiga,
  /// Old Growth Spruce Taiga (Spec 2.6.2, L637).
  OldGrowthSpruceTaiga,
  /// Grove (Spec 2.6.2, L638).
  Grove,
  /// Windswept Gravelly Hills (Spec 2.6.2, L639).
  WindsweptGravellyHills,
  /// Windswept Forest (Spec 2.6.2, L639).
  WindsweptForest,
  /// Jungle (Spec 2.6.2, L642).
  Jungle,
  /// Sparse Jungle (Spec 2.6.2, L643).
  SparseJungle,
  /// Bamboo Jungle (Spec 2.6.2, L644).
  BambooJungle,
  /// Badlands (Spec 2.6.2, L648).
  Badlands,
  /// Eroded Badlands (Spec 2.6.2, L648).
  ErodedBadlands,
  /// Wooded Badlands (Spec 2.6.2, L649).
  WoodedBadlands,
  /// Ice Spikes (Spec 2.6.2, L653).
  IceSpikes,
  /// Snowy Slopes (Spec 2.6.2, L654).
  SnowySlopes,
  /// Frozen Peaks (Spec 2.6.2, L655).
  FrozenPeaks,
  /// Jagged Peaks (Spec 2.6.2, L655).
  JaggedPeaks,
  /// Stony Peaks (Spec 2.6.2, L656).
  StonyPeaks,
  /// Snowy Beach (Spec 2.6.2, L657).
  SnowyBeach,
  /// Stony Shore (Spec 2.6.2, L659).
  StonyShore,
  /// Mangrove Swamp (Spec 2.6.2, L665).
  MangroveSwamp,
  /// Mushroom Fields (Spec 2.6.2, L666).
  MushroomFields,
  /// Deep Ocean (Spec 2.6.2, L670).
  DeepOcean,
  /// Cold Ocean (Spec 2.6.2, L671).
  ColdOcean,
  /// Deep Cold Ocean (Spec 2.6.2, L671).
  DeepColdOcean,
  /// Deep Frozen Ocean (Spec 2.6.2, L672).
  DeepFrozenOcean,
  /// Lukewarm Ocean (Spec 2.6.2, L673).
  LukewarmOcean,
  /// Deep Lukewarm Ocean (Spec 2.6.2, L673).
  DeepLukewarmOcean,
  /// Warm Ocean (Spec 2.6.2, L674).
  WarmOcean,
  /// Nether Wastes, the Nether's default biome (Spec 2.13 (L910), R249).
  NetherWastes,
  /// Soul Sand Valley (Spec 2.13 (L910), R249).
  SoulSandValley,
  /// Crimson Forest (Spec 2.13 (L910), R249).
  CrimsonForest,
  /// Warped Forest (Spec 2.13 (L910), R249).
  WarpedForest,
  /// Basalt Deltas (Spec 2.13 (L910), R249).
  BasaltDeltas,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Biome {
  /// Every member in declaration order: the 52 Overworld biomes, then
  /// the 5 Nether biomes (R249).
  pub const ALL: [Biome; 57] = [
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
    Biome::SunflowerPlains,
    Biome::Meadow,
    Biome::CherryGrove,
    Biome::SavannaPlateau,
    Biome::WindsweptSavanna,
    Biome::OldGrowthBirchForest,
    Biome::DarkForest,
    Biome::FlowerForest,
    Biome::DappledForest,
    Biome::PaleGarden,
    Biome::SnowyTaiga,
    Biome::OldGrowthPineTaiga,
    Biome::OldGrowthSpruceTaiga,
    Biome::Grove,
    Biome::WindsweptGravellyHills,
    Biome::WindsweptForest,
    Biome::Jungle,
    Biome::SparseJungle,
    Biome::BambooJungle,
    Biome::Badlands,
    Biome::ErodedBadlands,
    Biome::WoodedBadlands,
    Biome::IceSpikes,
    Biome::SnowySlopes,
    Biome::FrozenPeaks,
    Biome::JaggedPeaks,
    Biome::StonyPeaks,
    Biome::SnowyBeach,
    Biome::StonyShore,
    Biome::MangroveSwamp,
    Biome::MushroomFields,
    Biome::DeepOcean,
    Biome::ColdOcean,
    Biome::DeepColdOcean,
    Biome::DeepFrozenOcean,
    Biome::LukewarmOcean,
    Biome::DeepLukewarmOcean,
    Biome::WarmOcean,
    Biome::NetherWastes,
    Biome::SoulSandValley,
    Biome::CrimsonForest,
    Biome::WarpedForest,
    Biome::BasaltDeltas,
  ];

  /// The 5 Nether biomes of Spec 2.13 (L910), R249.
  pub const NETHER: [Biome; 5] = [
    Biome::NetherWastes,
    Biome::SoulSandValley,
    Biome::CrimsonForest,
    Biome::WarpedForest,
    Biome::BasaltDeltas,
  ];

  /// The 52 Overworld surface biomes of Spec 2.6.2, the first 52 of
  /// `ALL`.
  pub fn overworld() -> [Biome; 52] {
    let mut out = [Biome::Plains; 52];
    out.copy_from_slice(&Biome::ALL[..52]);
    out
  }

  /// Whether the biome is one of the Nether's (R249).
  pub fn is_nether(self) -> bool {
    Biome::NETHER.contains(&self)
  }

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
      Biome::SunflowerPlains => "sunflower_plains",
      Biome::Meadow => "meadow",
      Biome::CherryGrove => "cherry_grove",
      Biome::SavannaPlateau => "savanna_plateau",
      Biome::WindsweptSavanna => "windswept_savanna",
      Biome::OldGrowthBirchForest => "old_growth_birch_forest",
      Biome::DarkForest => "dark_forest",
      Biome::FlowerForest => "flower_forest",
      Biome::DappledForest => "dappled_forest",
      Biome::PaleGarden => "pale_garden",
      Biome::SnowyTaiga => "snowy_taiga",
      Biome::OldGrowthPineTaiga => "old_growth_pine_taiga",
      Biome::OldGrowthSpruceTaiga => "old_growth_spruce_taiga",
      Biome::Grove => "grove",
      Biome::WindsweptGravellyHills => "windswept_gravelly_hills",
      Biome::WindsweptForest => "windswept_forest",
      Biome::Jungle => "jungle",
      Biome::SparseJungle => "sparse_jungle",
      Biome::BambooJungle => "bamboo_jungle",
      Biome::Badlands => "badlands",
      Biome::ErodedBadlands => "eroded_badlands",
      Biome::WoodedBadlands => "wooded_badlands",
      Biome::IceSpikes => "ice_spikes",
      Biome::SnowySlopes => "snowy_slopes",
      Biome::FrozenPeaks => "frozen_peaks",
      Biome::JaggedPeaks => "jagged_peaks",
      Biome::StonyPeaks => "stony_peaks",
      Biome::SnowyBeach => "snowy_beach",
      Biome::StonyShore => "stony_shore",
      Biome::MangroveSwamp => "mangrove_swamp",
      Biome::MushroomFields => "mushroom_fields",
      Biome::DeepOcean => "deep_ocean",
      Biome::ColdOcean => "cold_ocean",
      Biome::DeepColdOcean => "deep_cold_ocean",
      Biome::DeepFrozenOcean => "deep_frozen_ocean",
      Biome::LukewarmOcean => "lukewarm_ocean",
      Biome::DeepLukewarmOcean => "deep_lukewarm_ocean",
      Biome::WarmOcean => "warm_ocean",
      Biome::NetherWastes => "nether_wastes",
      Biome::SoulSandValley => "soul_sand_valley",
      Biome::CrimsonForest => "crimson_forest",
      Biome::WarpedForest => "warped_forest",
      Biome::BasaltDeltas => "basalt_deltas",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::Biome;

  /// The 52 surface biomes of Spec 2.6.2 (L620 to L674), snake_case.
  const SPEC_SURFACE: [&str; 52] = [
    "plains",
    "sunflower_plains",
    "meadow",
    "cherry_grove",
    "savanna",
    "savanna_plateau",
    "windswept_savanna",
    "forest",
    "birch_forest",
    "old_growth_birch_forest",
    "dark_forest",
    "flower_forest",
    "dappled_forest",
    "pale_garden",
    "taiga",
    "snowy_taiga",
    "old_growth_pine_taiga",
    "old_growth_spruce_taiga",
    "grove",
    "windswept_hills",
    "windswept_gravelly_hills",
    "windswept_forest",
    "jungle",
    "sparse_jungle",
    "bamboo_jungle",
    "desert",
    "badlands",
    "eroded_badlands",
    "wooded_badlands",
    "snowy_plains",
    "ice_spikes",
    "snowy_slopes",
    "frozen_peaks",
    "jagged_peaks",
    "stony_peaks",
    "snowy_beach",
    "beach",
    "stony_shore",
    "frozen_river",
    "river",
    "swamp",
    "mangrove_swamp",
    "mushroom_fields",
    "ocean",
    "deep_ocean",
    "cold_ocean",
    "deep_cold_ocean",
    "frozen_ocean",
    "deep_frozen_ocean",
    "lukewarm_ocean",
    "deep_lukewarm_ocean",
    "warm_ocean",
  ];

  #[test]
  fn spec_2_6_2_all_has_52_biomes() {
    assert_eq!(Biome::overworld().len(), 52);
    assert_eq!(Biome::ALL.len(), 57);
    assert!(Biome::overworld().iter().all(|b| !b.is_nether()));
    assert!(Biome::NETHER.iter().all(|b| b.is_nether()));
    assert_eq!(SPEC_SURFACE.len(), 52);
  }

  #[test]
  fn spec_2_6_2_every_surface_name_has_a_variant() {
    for name in SPEC_SURFACE {
      assert!(
        Biome::overworld().iter().any(|b| b.name() == name),
        "no variant named {name}"
      );
    }
  }

  #[test]
  fn spec_2_6_2_every_variant_is_a_surface_name() {
    let spec: HashSet<&str> = SPEC_SURFACE.into_iter().collect();
    let names: HashSet<&str> =
      Biome::overworld().iter().map(|b| b.name()).collect();
    assert_eq!(names.len(), 52, "two variants share a name");
    assert_eq!(names, spec);
  }
}
