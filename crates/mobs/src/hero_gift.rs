//! The gift of a villager to the Hero of the Village (villager document,
//! 9.4; R575).
//!
//! Function-only file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockKind, Content, DyeColor, FoodKind,
  ItemKind, PotionBase, PotionTier, PotionType, Profession, SeedKind,
  SmallFlower, ToolKind, ToolMaterial,
};
use haiku_core::Rng;
use haiku_items::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rolls of a fletcher: 26 of 39 are a plain arrow, and the rest one of
/// the tips (villager document, 9.4).
const FLETCHER_ROLLS: u32 = 39;

/// The rolls of a fletcher that are a plain arrow.
const PLAIN_ROLLS: usize = 26;

/// The "13 basic effects" of the tipped arrows of a fletcher. APPROX: the
/// document does not name them. These are the potions of one effect without
/// Slow Falling, Luck, Wind Charged, Weaving, Oozing and Infested.
const TIPS: [PotionBase; 13] = [
  PotionBase::NightVision,
  PotionBase::Invisibility,
  PotionBase::Leaping,
  PotionBase::FireResistance,
  PotionBase::Swiftness,
  PotionBase::Slowness,
  PotionBase::WaterBreathing,
  PotionBase::Healing,
  PotionBase::Harming,
  PotionBase::Poison,
  PotionBase::Regeneration,
  PotionBase::Strength,
  PotionBase::Weakness,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The gift of a villager of the profession `job`, or of a `child`: one
/// entry of its list, all equally likely (villager document, 9.4). `None`
/// for `job` are the unemployed and the nitwits. The gift is `None` when a
/// fletcher has nothing to give.
///
/// APPROX: the Clay of a mason is the block, since the document calls the
/// ball a clay ball. Every gift is one item.
pub(crate) fn hero_gift(
  job: Option<Profession>,
  child: bool,
  rng: &mut Rng,
  c: &Content,
) -> Option<ItemStack> {
  if child {
    let poppy = ItemKind::Block(BlockKind::Flower(SmallFlower::Poppy));
    return Some(ItemStack::of(poppy, 1, c));
  }
  let list: Vec<ItemKind> = match job {
    None => vec![ItemKind::Seeds(SeedKind::Wheat)],
    Some(Profession::Armorer) => ArmorPiece::ALL
      .map(|piece| ItemKind::Armor(piece, ArmorMaterial::Chainmail))
      .to_vec(),
    Some(Profession::Butcher) => [
      FoodKind::CookedRabbit,
      FoodKind::CookedChicken,
      FoodKind::CookedPorkchop,
      FoodKind::CookedBeef,
      FoodKind::CookedMutton,
    ]
    .map(ItemKind::Food)
    .to_vec(),
    Some(Profession::Cartographer) => {
      vec![ItemKind::EmptyMap, ItemKind::Paper]
    }
    Some(Profession::Cleric) => {
      vec![ItemKind::Redstone, ItemKind::LapisLazuli]
    }
    Some(Profession::Farmer) => {
      [FoodKind::Bread, FoodKind::PumpkinPie, FoodKind::Cookie]
        .map(ItemKind::Food)
        .to_vec()
    }
    Some(Profession::Fisherman) => {
      [FoodKind::Cod, FoodKind::Salmon].map(ItemKind::Food).to_vec()
    }
    Some(Profession::Fletcher) => return fletcher_gift(rng, c),
    Some(Profession::Leatherworker) => vec![ItemKind::Leather],
    Some(Profession::Librarian) => vec![ItemKind::Book],
    Some(Profession::Mason) => vec![ItemKind::Block(BlockKind::Clay)],
    Some(Profession::Shepherd) => DyeColor::ALL
      .map(|dye| ItemKind::Block(BlockKind::Wool(dye)))
      .to_vec(),
    Some(Profession::Toolsmith) => [
      ToolKind::Pickaxe,
      ToolKind::Axe,
      ToolKind::Hoe,
      ToolKind::Shovel,
    ]
    .map(|tool| ItemKind::Tool(tool, ToolMaterial::Stone))
    .to_vec(),
    Some(Profession::Weaponsmith) => {
      [ToolMaterial::Stone, ToolMaterial::Gold, ToolMaterial::Iron]
        .map(|material| ItemKind::Tool(ToolKind::Axe, material))
        .to_vec()
    }
  };
  let n = u32::try_from(list.len()).expect("a list is short");
  Some(ItemStack::of(list[rng.below(n) as usize], 1, c))
}

/// The gift of a fletcher: a plain arrow in 26 of 39 cases, and else "0 or
/// 1 tipped arrow", both equally likely (APPROX).
fn fletcher_gift(rng: &mut Rng, c: &Content) -> Option<ItemStack> {
  let roll = rng.below(FLETCHER_ROLLS) as usize;
  let Some(tip) = roll.checked_sub(PLAIN_ROLLS) else {
    return Some(ItemStack::of(ItemKind::Arrow, 1, c));
  };
  if rng.below(2) == 0 {
    return None;
  }
  let potion = PotionType::new(TIPS[tip], PotionTier::Normal);
  let arrow = ItemStack::of(ItemKind::TippedArrow, 1, c);
  Some(arrow.with_potion(potion, c))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn r575_every_villager_gives_the_items_of_its_list() {
    // Villager document 9.4: how many different gifts each one has.
    let c = Content::get();
    let mut rng = Rng::new(6);
    let sizes = [
      (None, 1),
      (Some(Profession::Armorer), 4),
      (Some(Profession::Butcher), 5),
      (Some(Profession::Cartographer), 2),
      (Some(Profession::Cleric), 2),
      (Some(Profession::Farmer), 3),
      (Some(Profession::Fisherman), 2),
      (Some(Profession::Fletcher), 2),
      (Some(Profession::Leatherworker), 1),
      (Some(Profession::Librarian), 1),
      (Some(Profession::Mason), 1),
      (Some(Profession::Shepherd), 16),
      (Some(Profession::Toolsmith), 4),
      (Some(Profession::Weaponsmith), 3),
    ];
    assert_eq!(sizes.len(), Profession::ALL.len() + 1);
    for (job, size) in sizes {
      let mut seen = HashSet::new();
      for _ in 0..400 {
        if let Some(gift) = hero_gift(job, false, &mut rng, c) {
          assert_eq!(gift.count, 1);
          seen.insert(gift.def(c).kind);
        }
      }
      assert_eq!(seen.len(), size, "{job:?} gives {seen:?}");
    }
    let farmer = Some(Profession::Farmer);
    let child = hero_gift(farmer, true, &mut rng, c).expect("a poppy");
    let poppy = ItemKind::Block(BlockKind::Flower(SmallFlower::Poppy));
    assert_eq!(child.def(c).kind, poppy);
  }

  #[test]
  fn r575_a_fletcher_gives_an_arrow_in_two_of_three_cases() {
    // Villager document 9.4: 26 in 39, and else 0 or 1 tipped arrow.
    let c = Content::get();
    let mut rng = Rng::new(6);
    let (mut plain, mut tipped, mut nothing) = (0, 0, 0);
    let mut tips = HashSet::new();
    for _ in 0..3_900 {
      match fletcher_gift(&mut rng, c) {
        None => nothing += 1,
        Some(gift) => match gift.potion {
          None => plain += 1,
          Some(potion) => {
            assert!(potion.exists(), "{potion:?}");
            tips.insert(potion);
            tipped += 1;
          }
        },
      }
    }
    assert!((2_450..2_750).contains(&plain), "{plain} plain arrows");
    assert!((540..760).contains(&tipped), "{tipped} tipped arrows");
    assert!((540..760).contains(&nothing), "{nothing} times nothing");
    assert_eq!(tips.len(), TIPS.len());
  }
}
