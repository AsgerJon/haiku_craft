//! VillagerType: the biome type a villager belongs to for life (villager
//! document, sections 3 and 4.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Biome, Enchantment};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The level of a special book whose enchantment has one level only
/// (villager document, 12.1).
const ONLY_LEVEL: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the seven regional kinds of villager (villager document,
/// section 3, Biome type; R573).
///
/// It is fixed when the villager is created and never changes, wherever
/// the villager is taken (4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VillagerType {
  /// Desert, from the desert and the badlands.
  Desert,
  /// Jungle.
  Jungle,
  /// Plains, from every biome that no other type names.
  Plains,
  /// Savanna.
  Savanna,
  /// Snow, from the snowy and the frozen biomes.
  Snow,
  /// Swamp.
  Swamp,
  /// Taiga, from the taigas and the windswept hills.
  Taiga,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VillagerType {
  /// Every biome type, in the order of the document (section 3). The save
  /// format may key a type by its index here, so new members are appended.
  pub const ALL: [VillagerType; 7] = [
    VillagerType::Desert,
    VillagerType::Jungle,
    VillagerType::Plains,
    VillagerType::Savanna,
    VillagerType::Snow,
    VillagerType::Swamp,
    VillagerType::Taiga,
  ];

  /// The biome type of a villager that spawns in `biome` (4.3, second
  /// table). Every biome the table does not name gives Plains, as its last
  /// row says; the Deep Cold Ocean and the Nether biomes are among them.
  pub fn of_biome(biome: Biome) -> VillagerType {
    match biome {
      Biome::Desert
      | Biome::Badlands
      | Biome::ErodedBadlands
      | Biome::WoodedBadlands => VillagerType::Desert,
      Biome::Jungle | Biome::BambooJungle | Biome::SparseJungle => {
        VillagerType::Jungle
      }
      Biome::Savanna
      | Biome::SavannaPlateau
      | Biome::WindsweptSavanna => VillagerType::Savanna,
      Biome::SnowyPlains
      | Biome::SnowyTaiga
      | Biome::SnowySlopes
      | Biome::SnowyBeach
      | Biome::IceSpikes
      | Biome::Grove
      | Biome::JaggedPeaks
      | Biome::FrozenPeaks
      | Biome::FrozenRiver
      | Biome::FrozenOcean
      | Biome::DeepFrozenOcean
      | Biome::ColdOcean => VillagerType::Snow,
      Biome::Swamp | Biome::MangroveSwamp => VillagerType::Swamp,
      Biome::Taiga
      | Biome::OldGrowthPineTaiga
      | Biome::OldGrowthSpruceTaiga
      | Biome::WindsweptHills
      | Biome::WindsweptForest
      | Biome::WindsweptGravellyHills => VillagerType::Taiga,
      _ => VillagerType::Plains,
    }
  }

  /// The three enchantments a librarian of this type sells as common books
  /// under the trade rebalance (12.1, Common books).
  pub fn common_books(self) -> [Enchantment; 3] {
    match self {
      VillagerType::Desert => [
        Enchantment::FireProtection,
        Enchantment::Thorns,
        Enchantment::Infinity,
      ],
      VillagerType::Jungle => [
        Enchantment::FeatherFalling,
        Enchantment::ProjectileProtection,
        Enchantment::Power,
      ],
      VillagerType::Plains => [
        Enchantment::Punch,
        Enchantment::Smite,
        Enchantment::BaneOfArthropods,
      ],
      VillagerType::Savanna => [
        Enchantment::Knockback,
        Enchantment::CurseOfBinding,
        Enchantment::SweepingEdge,
      ],
      VillagerType::Snow => [
        Enchantment::AquaAffinity,
        Enchantment::Looting,
        Enchantment::FrostWalker,
      ],
      VillagerType::Swamp => [
        Enchantment::DepthStrider,
        Enchantment::Respiration,
        Enchantment::CurseOfVanishing,
      ],
      VillagerType::Taiga => [
        Enchantment::BlastProtection,
        Enchantment::FireAspect,
        Enchantment::Flame,
      ],
    }
  }

  /// The special book of a Master librarian of this type under the trade
  /// rebalance, with its level (12.1, Special books). `reduced` is the
  /// switch "reduced master books": it lowers the level of the first five
  /// types and leaves Silk Touch and Mending alone.
  pub fn special_book(self, reduced: bool) -> (Enchantment, u8) {
    let (enchantment, full, lower) = match self {
      VillagerType::Jungle => (Enchantment::Unbreaking, 3, 2),
      VillagerType::Taiga => (Enchantment::Fortune, 3, 2),
      VillagerType::Plains => (Enchantment::Protection, 4, 3),
      VillagerType::Savanna => (Enchantment::Sharpness, 5, 3),
      VillagerType::Desert => (Enchantment::Efficiency, 5, 3),
      VillagerType::Snow => (Enchantment::SilkTouch, ONLY_LEVEL, ONLY_LEVEL),
      VillagerType::Swamp => (Enchantment::Mending, ONLY_LEVEL, ONLY_LEVEL),
    };
    (enchantment, if reduced { lower } else { full })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// How many biomes of this game give `home`.
  fn biomes_of(home: VillagerType) -> usize {
    Biome::ALL
      .into_iter()
      .filter(|&biome| VillagerType::of_biome(biome) == home)
      .count()
  }

  #[test]
  fn r573_the_biome_table_has_its_named_rows_and_plains_for_the_rest() {
    // Villager document 4.3: 4, 3, 3, 12, 2 and 6 named biomes. The
    // other 27 of the 57 biomes of this game are Plains.
    assert_eq!(biomes_of(VillagerType::Desert), 4);
    assert_eq!(biomes_of(VillagerType::Jungle), 3);
    assert_eq!(biomes_of(VillagerType::Savanna), 3);
    assert_eq!(biomes_of(VillagerType::Snow), 12);
    assert_eq!(biomes_of(VillagerType::Swamp), 2);
    assert_eq!(biomes_of(VillagerType::Taiga), 6);
    assert_eq!(biomes_of(VillagerType::Plains), Biome::ALL.len() - 30);
  }

  #[test]
  fn r573_single_biomes_give_the_type_of_the_table() {
    let of = VillagerType::of_biome;
    assert_eq!(of(Biome::WoodedBadlands), VillagerType::Desert);
    assert_eq!(of(Biome::SparseJungle), VillagerType::Jungle);
    assert_eq!(of(Biome::WindsweptSavanna), VillagerType::Savanna);
    assert_eq!(of(Biome::Grove), VillagerType::Snow);
    assert_eq!(of(Biome::ColdOcean), VillagerType::Snow);
    assert_eq!(of(Biome::DeepColdOcean), VillagerType::Plains);
    assert_eq!(of(Biome::MangroveSwamp), VillagerType::Swamp);
    assert_eq!(of(Biome::WindsweptGravellyHills), VillagerType::Taiga);
    assert_eq!(of(Biome::Meadow), VillagerType::Plains);
    assert_eq!(of(Biome::StonyPeaks), VillagerType::Plains);
  }

  #[test]
  fn r573_the_special_book_has_the_full_or_the_reduced_level() {
    // Villager document 12.1, Special books: both columns.
    let rows = [
      (VillagerType::Jungle, Enchantment::Unbreaking, 3, 2),
      (VillagerType::Taiga, Enchantment::Fortune, 3, 2),
      (VillagerType::Plains, Enchantment::Protection, 4, 3),
      (VillagerType::Savanna, Enchantment::Sharpness, 5, 3),
      (VillagerType::Desert, Enchantment::Efficiency, 5, 3),
      (VillagerType::Snow, Enchantment::SilkTouch, 1, 1),
      (VillagerType::Swamp, Enchantment::Mending, 1, 1),
    ];
    for (home, enchantment, full, reduced) in rows {
      assert_eq!(home.special_book(false), (enchantment, full));
      assert_eq!(home.special_book(true), (enchantment, reduced));
      assert_eq!(enchantment.max_level(), full, "off means the highest");
    }
  }

  #[test]
  fn r573_the_common_books_are_twenty_one_different_enchantments() {
    // Villager document 12.1, Common books: three for each type.
    let mut all: Vec<Enchantment> = Vec::new();
    for home in VillagerType::ALL {
      for enchantment in home.common_books() {
        assert!(!all.contains(&enchantment), "{enchantment:?} twice");
        all.push(enchantment);
      }
    }
    assert_eq!(all.len(), 21);
  }
}
