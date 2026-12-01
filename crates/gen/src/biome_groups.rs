//! Biome lists behind the structure rows of Spec 3.1.3 (L1008 to L1042).
//!
//! The spec names families ("any ocean", "any taiga") but gives no member
//! list for them. The families below are read from the biome names of
//! the v1 enum, so each family's membership is APPROX. Lists the spec
//! writes out in a row are STATED and carry the row's line.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Biome;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The "any ocean" family (Spec 3.1.3, L1016, L1029, L1031).
///
/// APPROX: the members are the biomes named "ocean" in the v1 enum.
pub(crate) const OCEAN: &[Biome] = &[
  Biome::Ocean,
  Biome::FrozenOcean,
  Biome::ColdOcean,
  Biome::DeepOcean,
  Biome::DeepColdOcean,
  Biome::DeepFrozenOcean,
  Biome::LukewarmOcean,
  Biome::DeepLukewarmOcean,
  Biome::WarmOcean,
];

/// The "any river" family (Spec 3.1.3, L1016, L1024).
///
/// APPROX: the members are the two river biomes of the v1 enum.
pub(crate) const RIVER: &[Biome] = &[Biome::River, Biome::FrozenRiver];

/// The "any beach" family (Spec 3.1.3, L1011, L1024, L1032).
///
/// APPROX: Stony Shore is named apart in the rows that use it, so it is
/// not a member here.
pub(crate) const BEACH: &[Biome] = &[Biome::Beach, Biome::SnowyBeach];

/// The "any mountain" family (Spec 3.1.3, L1023, L1028).
///
/// APPROX: the members are the mountain and peak biomes, and Meadow and
/// Grove, which the spec's mountain rows count as mountains.
pub(crate) const MOUNTAIN: &[Biome] = &[
  Biome::Meadow,
  Biome::Grove,
  Biome::SnowySlopes,
  Biome::JaggedPeaks,
  Biome::FrozenPeaks,
  Biome::StonyPeaks,
];

/// The "any hill" family (Spec 3.1.3, L1016, L1028).
///
/// APPROX: the members are the windswept hill biomes.
pub(crate) const HILL: &[Biome] =
  &[Biome::WindsweptHills, Biome::WindsweptGravellyHills];

/// The "any taiga" family (Spec 3.1.3, L1016, L1035).
///
/// APPROX: the members are the four taiga biomes of the v1 enum.
pub(crate) const TAIGA: &[Biome] = &[
  Biome::Taiga,
  Biome::SnowyTaiga,
  Biome::OldGrowthPineTaiga,
  Biome::OldGrowthSpruceTaiga,
];

/// The "any jungle" family (Spec 3.1.3, L1016, L1026).
///
/// APPROX: the members are the three jungle biomes of the v1 enum.
pub(crate) const JUNGLE: &[Biome] =
  &[Biome::Jungle, Biome::SparseJungle, Biome::BambooJungle];

/// The "any forest" family (Spec 3.1.3, L1016, L1024).
///
/// APPROX: the members are the forest biomes of the v1 enum, Pale Garden
/// and Cherry Grove included.
pub(crate) const FOREST: &[Biome] = &[
  Biome::Forest,
  Biome::BirchForest,
  Biome::OldGrowthBirchForest,
  Biome::DarkForest,
  Biome::FlowerForest,
  Biome::DappledForest,
  Biome::PaleGarden,
  Biome::CherryGrove,
  Biome::WindsweptForest,
];

/// The "any badlands" family (Spec 3.1.3, L1017, L1028).
///
/// APPROX: the members are the three badlands biomes of the v1 enum.
pub(crate) const BADLANDS: &[Biome] = &[
  Biome::Badlands,
  Biome::ErodedBadlands,
  Biome::WoodedBadlands,
];

/// The "any deep ocean" family (Spec 3.1.3, L1020).
///
/// APPROX: the members are the four deep ocean biomes of the v1 enum.
pub(crate) const DEEP_OCEAN: &[Biome] = &[
  Biome::DeepOcean,
  Biome::DeepColdOcean,
  Biome::DeepFrozenOcean,
  Biome::DeepLukewarmOcean,
];

/// The "any Nether biome" family (Spec 3.1.3, L1018, L1030).
///
/// The members are the Nether biomes of the v1 enum, which the spec
/// names as the family (STATED).
pub(crate) const NETHER: &[Biome] = &Biome::NETHER;

/// The plains and beach biomes of the Trial Chambers row (Spec 3.1.3,
/// L1036).
///
/// APPROX: the row says "plains and forest types" and "beaches" without
/// a list. Plains and Sunflower Plains are read as the plains types, and
/// Stony Shore as a beach.
pub(crate) const TRIAL_PLAINS: &[Biome] =
  &[Biome::Plains, Biome::SunflowerPlains, Biome::StonyShore];

/// The savanna and swamp biomes, with Mushroom Fields and Ice Spikes, of
/// the Trial Chambers row (Spec 3.1.3, L1036).
///
/// APPROX for the savanna and swamp members, which the row names as
/// families. Mushroom Fields and Ice Spikes are named there (STATED).
pub(crate) const SAVANNA_SWAMP: &[Biome] = &[
  Biome::Savanna,
  Biome::SavannaPlateau,
  Biome::WindsweptSavanna,
  Biome::Swamp,
  Biome::MangroveSwamp,
  Biome::MushroomFields,
  Biome::IceSpikes,
];

/// The extra biomes of the Mineshaft row, after its families (L1016).
pub(crate) const MINESHAFT_EXTRAS: &[Biome] = &[
  Biome::StonyShore,
  Biome::MushroomFields,
  Biome::IceSpikes,
  Biome::WindsweptSavanna,
  Biome::Desert,
  Biome::Savanna,
  Biome::SnowyPlains,
  Biome::Plains,
  Biome::SunflowerPlains,
  Biome::Swamp,
  Biome::MangroveSwamp,
  Biome::SavannaPlateau,
];

/// The extra biomes of the standard Ruined Portal row, after its families
/// (Spec 3.1.3, L1024). The three cave biomes are not in the v1 enum.
pub(crate) const PORTAL_EXTRAS: &[Biome] = &[
  Biome::MushroomFields,
  Biome::IceSpikes,
  Biome::Savanna,
  Biome::SnowyPlains,
  Biome::Plains,
  Biome::SunflowerPlains,
];

/// The Trail Ruins row, written out (Spec 3.1.3, L1035).
pub(crate) const TRAIL_RUINS: &[Biome] = &[
  Biome::Taiga,
  Biome::SnowyTaiga,
  Biome::OldGrowthPineTaiga,
  Biome::OldGrowthSpruceTaiga,
  Biome::OldGrowthBirchForest,
  Biome::Jungle,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{NETHER, OCEAN, TRAIL_RUINS};
  use haiku_content::Biome;

  #[test]
  fn r351_the_ocean_family_has_nine_members() {
    assert_eq!(OCEAN.len(), 9);
    assert!(OCEAN.contains(&Biome::WarmOcean));
    assert!(!OCEAN.contains(&Biome::MushroomFields));
  }

  #[test]
  fn r351_the_nether_family_is_every_nether_biome() {
    for biome in Biome::ALL {
      assert_eq!(NETHER.contains(&biome), biome.is_nether(), "{biome:?}");
    }
  }

  #[test]
  fn r351_the_trail_ruins_row_is_the_six_of_l1035() {
    assert_eq!(TRAIL_RUINS.len(), 6);
    assert!(TRAIL_RUINS.contains(&Biome::OldGrowthBirchForest));
  }
}
