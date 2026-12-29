//! Coat: the coat a pig, a cow or a chicken wears, by the climate of the
//! place where it came into being (Spec 8.4, L3594; R571), and the brown
//! one of a mooshroom (L3603; R596).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Biome, MobKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The coat of a pig, a cow or a chicken (L3594), and the colour of a
/// mooshroom (L3603; R596): the red one wears the temperate coat, which is
/// the default, and the brown one a coat of its own. Every other kind wears
/// the temperate one, which is the only picture it has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Coat {
  /// The default coat (L3594).
  Temperate,
  /// The coat of the snowy and frozen biomes, the taiga and windswept
  /// types, the cold oceans, the stony peaks and the End (L3594).
  Cold,
  /// The coat of the desert, the jungle, the savanna, the badlands, the
  /// Nether, the mangrove swamp and the warm and lukewarm oceans (L3594).
  Warm,
  /// The coat of a brown mooshroom (L3603; stew document, 6.2; R596).
  /// Nothing else wears it, and no climate gives it.
  Brown,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Coat {
  /// Every coat. A saved coat is its index here, so the order is fixed.
  /// The brown one was appended by R596.
  pub const ALL: [Coat; 4] =
    [Coat::Temperate, Coat::Cold, Coat::Warm, Coat::Brown];

  /// Whether a creature of `kind` has a coat by its climate: the pig, the
  /// cow and the chicken (L3594).
  pub fn worn_by(kind: MobKind) -> bool {
    matches!(kind, MobKind::Pig | MobKind::Cow | MobKind::Chicken)
  }

  /// Whether a creature of `kind` can wear this coat: the temperate one
  /// fits every kind, the cold and the warm one those with a coat by their
  /// climate (`worn_by`), and the brown one the mooshroom (R596).
  pub fn fits(self, kind: MobKind) -> bool {
    match self {
      Coat::Temperate => true,
      Coat::Cold | Coat::Warm => Coat::worn_by(kind),
      Coat::Brown => kind == MobKind::Mooshroom,
    }
  }

  /// The coat of a creature that comes into being in `biome` (L3594).
  ///
  /// The description names groups of biomes, so the members of each group
  /// are our reading of it (APPROX): the snowy and frozen biomes are those
  /// where snow falls (2.6.2), the Grove among them. The Windswept Savanna
  /// is a savanna and a windswept type at once, and is read as a savanna,
  /// with which the biome list groups it (APPROX). The End has no biome
  /// here, so its cold coat is `Coat::of_the_end`.
  pub fn of_biome(biome: Biome) -> Coat {
    match biome {
      Biome::SnowyPlains
      | Biome::IceSpikes
      | Biome::SnowySlopes
      | Biome::FrozenPeaks
      | Biome::JaggedPeaks
      | Biome::SnowyBeach
      | Biome::FrozenRiver
      | Biome::FrozenOcean
      | Biome::DeepFrozenOcean
      | Biome::Grove
      | Biome::Taiga
      | Biome::SnowyTaiga
      | Biome::OldGrowthPineTaiga
      | Biome::OldGrowthSpruceTaiga
      | Biome::WindsweptHills
      | Biome::WindsweptGravellyHills
      | Biome::WindsweptForest
      | Biome::ColdOcean
      | Biome::DeepColdOcean
      | Biome::StonyPeaks => Coat::Cold,
      Biome::Desert
      | Biome::Jungle
      | Biome::SparseJungle
      | Biome::BambooJungle
      | Biome::Savanna
      | Biome::SavannaPlateau
      | Biome::WindsweptSavanna
      | Biome::Badlands
      | Biome::ErodedBadlands
      | Biome::WoodedBadlands
      | Biome::NetherWastes
      | Biome::SoulSandValley
      | Biome::CrimsonForest
      | Biome::WarpedForest
      | Biome::BasaltDeltas
      | Biome::MangroveSwamp
      | Biome::WarmOcean
      | Biome::LukewarmOcean
      | Biome::DeepLukewarmOcean => Coat::Warm,
      Biome::Plains
      | Biome::Forest
      | Biome::BirchForest
      | Biome::Swamp
      | Biome::Beach
      | Biome::River
      | Biome::Ocean
      | Biome::SunflowerPlains
      | Biome::Meadow
      | Biome::CherryGrove
      | Biome::OldGrowthBirchForest
      | Biome::DarkForest
      | Biome::FlowerForest
      | Biome::DappledForest
      | Biome::PaleGarden
      | Biome::StonyShore
      | Biome::MushroomFields
      | Biome::DeepOcean => Coat::Temperate,
    }
  }

  /// The coat of a creature that comes into being in the End (L3594).
  pub fn of_the_end() -> Coat {
    Coat::Cold
  }

  /// The word of the coat in the file names of a pack, as in
  /// `cow_cold.png` and `mooshroom_brown.png`.
  pub fn name(self) -> &'static str {
    match self {
      Coat::Temperate => "temperate",
      Coat::Cold => "cold",
      Coat::Warm => "warm",
      Coat::Brown => "brown",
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
  fn r571_the_coat_follows_the_climate_of_the_biome() {
    assert_eq!(Coat::of_biome(Biome::Plains), Coat::Temperate);
    assert_eq!(Coat::of_biome(Biome::Forest), Coat::Temperate);
    assert_eq!(Coat::of_biome(Biome::SnowyPlains), Coat::Cold);
    assert_eq!(Coat::of_biome(Biome::Taiga), Coat::Cold);
    assert_eq!(Coat::of_biome(Biome::WindsweptHills), Coat::Cold);
    assert_eq!(Coat::of_biome(Biome::DeepColdOcean), Coat::Cold);
    assert_eq!(Coat::of_biome(Biome::StonyPeaks), Coat::Cold);
    assert_eq!(Coat::of_biome(Biome::Desert), Coat::Warm);
    assert_eq!(Coat::of_biome(Biome::Jungle), Coat::Warm);
    assert_eq!(Coat::of_biome(Biome::Savanna), Coat::Warm);
    assert_eq!(Coat::of_biome(Biome::Badlands), Coat::Warm);
    assert_eq!(Coat::of_biome(Biome::MangroveSwamp), Coat::Warm);
    assert_eq!(Coat::of_biome(Biome::LukewarmOcean), Coat::Warm);
    assert_eq!(Coat::of_the_end(), Coat::Cold);
  }

  #[test]
  fn r571_every_nether_biome_is_warm() {
    for biome in Biome::NETHER {
      assert_eq!(Coat::of_biome(biome), Coat::Warm, "{biome:?}");
    }
  }

  #[test]
  fn r571_only_the_pig_the_cow_and_the_chicken_have_coats() {
    let coated: Vec<MobKind> = MobKind::ALL
      .into_iter()
      .filter(|&kind| Coat::worn_by(kind))
      .collect();
    assert_eq!(coated, [MobKind::Pig, MobKind::Cow, MobKind::Chicken]);
  }

  #[test]
  fn r571_the_names_are_those_of_the_pack_files() {
    let names = Coat::ALL.map(Coat::name);
    assert_eq!(names, ["temperate", "cold", "warm", "brown"]);
  }

  #[test]
  fn r596_only_the_mooshroom_wears_the_brown_coat() {
    // L3603: "Red and Brown". A mooshroom has no coat by its climate.
    for kind in MobKind::ALL {
      let mooshroom = kind == MobKind::Mooshroom;
      assert_eq!(Coat::Brown.fits(kind), mooshroom, "{kind:?}");
      assert!(Coat::Temperate.fits(kind), "{kind:?}");
      for coat in [Coat::Cold, Coat::Warm] {
        assert_eq!(coat.fits(kind), Coat::worn_by(kind), "{kind:?}");
      }
    }
    assert!(!Coat::worn_by(MobKind::Mooshroom));
    // A saved coat is its index, so the brown one goes last.
    assert_eq!(Coat::ALL[3], Coat::Brown);
  }
}
