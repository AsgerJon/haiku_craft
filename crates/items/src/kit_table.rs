//! The six kits of the provision chests (stronghold design 10.3, 10.4,
//! R535). One table, in this file.
//!
//! Kit k is the gear a diligent player would own at the stage of the game
//! where he first meets the creatures of level k. Every kit has the same
//! five parts: armour (a full set of the kit's grade), weapons (one for
//! close combat and one ranged with ammunition) with a shield (the owner;
//! R650), tools, an aid and food.
//! Its armour, weapons, shield and tools bear the Curse of Vanishing (the
//! owner; R666), so they are gone when their holder dies; its supplies do
//! not, so that they stack with those he finds (the owner; R628). No armour
//! of a kit is of the top grade: diamond is the best.
//!
//! APPROX: the design names the rule and the parts and gives no content.
//! Every grade, count and enchantment below is our choice, listed row by
//! row in `ROWS` and in the R535 decision row.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockKind, Content, Enchantment, FoodKind,
  ItemKind, PotionBase, PotionTier, PotionType, RockKind, ToolKind,
  ToolMaterial,
};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of kits: one per level of a stronghold and the camp (design
/// 10.1, 10.3).
pub const KIT_COUNT: u8 = 6;

/// The most stacks a kit holds, so that a provision chest of 27 slots
/// always has room for it beside a few things the player left there.
pub const KIT_MAX_STACKS: usize = 24;

/// The staging place of the camp in the deep hall (design 10.1).
const CAMP_PLACE: u8 = 5;

/// The staging place of the sanctuary (design 10.1, 13.4).
const SANCTUARY_PLACE: u8 = 6;

/// One row of the kit table: the grade and the extras of a kit.
struct Row {
  /// The material of the armour set.
  armour: ArmorMaterial,
  /// The Protection level on every armour piece, 0 for none.
  protection: u8,
  /// The material of the sword and of the three tools.
  tool: ToolMaterial,
  /// The Sharpness level on the sword, 0 for none.
  sharpness: u8,
  /// The Efficiency level on the tools, 0 for none.
  efficiency: u8,
  /// The Power level on the bow, 0 for none.
  power: u8,
  /// The Unbreaking level on the shield, 0 for none (APPROX, R650).
  unbreaking: u8,
  /// The arrows.
  arrows: u8,
  /// The cobblestone for placing and bridging cells.
  stone: u8,
  /// The food and how many of it.
  food: (FoodKind, u8),
  /// The golden apples, 0 for none.
  golden_apples: u8,
}

/// The six kits, level 1 first (design 10.3).
///
/// APPROX: 1 leather and stone; 2 copper; 3 iron; 4 iron with Protection
/// II and an edge; 5 diamond; 6 diamond with Protection III, the best of
/// all. The tool grade follows the armour grade, so kit 6 is the best
/// tool grade the issue allows (diamond, never netherite).
const ROWS: [Row; KIT_COUNT as usize] = [
  Row {
    armour: ArmorMaterial::Leather,
    protection: 0,
    tool: ToolMaterial::Stone,
    sharpness: 0,
    efficiency: 0,
    power: 0,
    unbreaking: 0,
    arrows: 16,
    stone: 32,
    food: (FoodKind::Bread, 6),
    golden_apples: 0,
  },
  Row {
    armour: ArmorMaterial::Copper,
    protection: 0,
    tool: ToolMaterial::Copper,
    sharpness: 0,
    efficiency: 0,
    power: 0,
    unbreaking: 0,
    arrows: 24,
    stone: 48,
    food: (FoodKind::CookedPorkchop, 8),
    golden_apples: 0,
  },
  Row {
    armour: ArmorMaterial::Iron,
    protection: 0,
    tool: ToolMaterial::Iron,
    sharpness: 0,
    efficiency: 0,
    power: 0,
    unbreaking: 0,
    arrows: 32,
    stone: 64,
    food: (FoodKind::CookedBeef, 10),
    golden_apples: 1,
  },
  Row {
    armour: ArmorMaterial::Iron,
    protection: 2,
    tool: ToolMaterial::Iron,
    sharpness: 2,
    efficiency: 2,
    power: 2,
    unbreaking: 1,
    arrows: 40,
    stone: 64,
    food: (FoodKind::CookedBeef, 12),
    golden_apples: 1,
  },
  Row {
    armour: ArmorMaterial::Diamond,
    protection: 1,
    tool: ToolMaterial::Diamond,
    sharpness: 2,
    efficiency: 2,
    power: 3,
    unbreaking: 2,
    arrows: 48,
    stone: 64,
    food: (FoodKind::CookedBeef, 14),
    golden_apples: 2,
  },
  Row {
    armour: ArmorMaterial::Diamond,
    protection: 3,
    tool: ToolMaterial::Diamond,
    sharpness: 3,
    efficiency: 3,
    power: 4,
    unbreaking: 3,
    arrows: 64,
    stone: 64,
    food: (FoodKind::CookedBeef, 16),
    golden_apples: 2,
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The kit a provision place gives: 1 to 5 for the staging halls before
/// levels 1 to 5 (places 0 to 4), 6 for the camp and the sanctuary
/// (places 5 and 6, design 10.3).
///
/// # Panics
///
/// When `place` is above 6.
pub fn kit_of_place(place: u8) -> u8 {
  match place {
    0..=4 => place + 1,
    CAMP_PLACE | SANCTUARY_PLACE => KIT_COUNT,
    other => panic!("a provision place is 0 to 6, got {other}"),
  }
}

/// The full kit `level` (1 to 6) as a list of stacks, armour first, then
/// weapons, tools, aid and food (design 10.3, 10.4; R535). What wears out
/// has the Curse of Vanishing, and the supplies have not (R628, R666).
///
/// # Panics
///
/// When `level` is not 1 to 6, or an item the table names is missing
/// from the catalog.
pub fn kit(level: u8, c: &Content) -> Vec<ItemStack> {
  assert!(
    (1..=KIT_COUNT).contains(&level),
    "a kit is 1 to {KIT_COUNT}, got {level}"
  );
  let row = &ROWS[usize::from(level - 1)];
  let mut out = Vec::new();
  armour(row, c, &mut out);
  weapons(row, c, &mut out);
  tools(row, c, &mut out);
  aid(level, c, &mut out);
  food(row, c, &mut out);
  out.into_iter().map(|stack| stack.with_vanishing(c)).collect()
}

/// The four armour pieces of the row's grade, with its Protection.
fn armour(row: &Row, c: &Content, out: &mut Vec<ItemStack>) {
  for piece in [
    ArmorPiece::Helmet,
    ArmorPiece::Chestplate,
    ArmorPiece::Leggings,
    ArmorPiece::Boots,
  ] {
    let stack = ItemStack::of(ItemKind::Armor(piece, row.armour), 1, c);
    out.push(enchanted(stack, Enchantment::Protection, row.protection, c));
  }
}

/// The sword, the bow with its arrows, and the shield (R650).
fn weapons(row: &Row, c: &Content, out: &mut Vec<ItemStack>) {
  let sword =
    ItemStack::of(ItemKind::Tool(ToolKind::Sword, row.tool), 1, c);
  out.push(enchanted(sword, Enchantment::Sharpness, row.sharpness, c));
  let bow = ItemStack::of(ItemKind::Bow, 1, c);
  out.push(enchanted(bow, Enchantment::Power, row.power, c));
  out.push(ItemStack::of(ItemKind::Arrow, row.arrows, c));
  let shield = ItemStack::of(ItemKind::Shield, 1, c);
  out.push(enchanted(shield, Enchantment::Unbreaking, row.unbreaking, c));
}

/// The pickaxe, axe and shovel, and stone to place.
fn tools(row: &Row, c: &Content, out: &mut Vec<ItemStack>) {
  for tool in [ToolKind::Pickaxe, ToolKind::Axe, ToolKind::Shovel] {
    let stack = ItemStack::of(ItemKind::Tool(tool, row.tool), 1, c);
    out.push(enchanted(stack, Enchantment::Efficiency, row.efficiency, c));
  }
  let stone = ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone));
  out.push(ItemStack::of(stone, row.stone, c));
}

/// The aid of `level`: healing everywhere; breath under water on level 4
/// and fire resistance on level 5 (design 10.3); the best of all, with
/// what the End calls for (slow falling over the void, water against the
/// endermen, pearls), in kit 6.
fn aid(level: u8, c: &Content, out: &mut Vec<ItemStack>) {
  let healing = PotionType::new(PotionBase::Healing, PotionTier::Normal);
  let strong = PotionType::new(PotionBase::Healing, PotionTier::Strong);
  let breath =
    PotionType::new(PotionBase::WaterBreathing, PotionTier::Long);
  let fire = PotionType::new(PotionBase::FireResistance, PotionTier::Long);
  let falling = PotionType::new(PotionBase::SlowFalling, PotionTier::Long);
  let list: Vec<PotionType> = match level {
    1 => vec![healing],
    2 | 3 => vec![healing, healing],
    4 => vec![breath, breath, healing, healing],
    5 => vec![fire, fire, healing, healing],
    _ => vec![breath, fire, strong, strong, falling, falling],
  };
  for potion in list {
    assert!(potion.exists(), "{potion:?} is not a potion type");
    let stack = ItemStack::of(ItemKind::Potion, 1, c);
    out.push(stack.with_potion(potion, c));
  }
  if level == KIT_COUNT {
    out.push(ItemStack::of(ItemKind::WaterBucket, 1, c));
    out.push(ItemStack::of(ItemKind::EnderPearl, 4, c));
  }
}

/// The food, and the golden apples: enough for three fights.
fn food(row: &Row, c: &Content, out: &mut Vec<ItemStack>) {
  let (kind, count) = row.food;
  out.push(ItemStack::of(ItemKind::Food(kind), count, c));
  if row.golden_apples > 0 {
    let apple = ItemKind::Food(FoodKind::GoldenApple);
    out.push(ItemStack::of(apple, row.golden_apples, c));
  }
}

/// `stack` with `level` of `e`, or as it is when `level` is 0.
fn enchanted(
  stack: ItemStack,
  e: Enchantment,
  level: u8,
  c: &Content,
) -> ItemStack {
  if level == 0 {
    return stack;
  }
  stack.with_enchants(vec![(e, level)], c)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn content() -> &'static Content {
    Content::get()
  }

  fn kinds(stacks: &[ItemStack]) -> Vec<ItemKind> {
    let c = content();
    stacks.iter().map(|s| s.def(c).kind).collect()
  }

  #[test]
  fn r666_there_are_six_kits_and_only_their_gear_bears_the_curse() {
    let c = content();
    for level in 1..=KIT_COUNT {
      let stacks = kit(level, c);
      assert!(!stacks.is_empty());
      assert!(stacks.len() <= KIT_MAX_STACKS, "kit {level}");
      // Four pieces of armour, a sword, a bow, a shield and three tools.
      let cursed = stacks.iter().filter(|s| s.vanishes_on_death()).count();
      assert_eq!(cursed, 10, "kit {level}");
      for stack in &stacks {
        let gear = stack.def(c).max_damage > 0;
        assert_eq!(stack.vanishes_on_death(), gear, "kit {level}");
      }
      // R628: the supplies stack with what he finds.
      let stone = ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone));
      for kind in [ItemKind::Arrow, stone] {
        let supplies = stacks.iter().find(|s| s.def(c).kind == kind);
        let found = ItemStack::of(kind, 1, c);
        assert!(supplies.expect("in every kit").stacks_with(&found));
      }
    }
  }

  #[test]
  fn r535_no_armour_of_a_kit_is_netherite_and_diamond_is_the_best() {
    let c = content();
    let mut best = ArmorMaterial::Leather;
    for level in 1..=KIT_COUNT {
      for stack in kit(level, c) {
        if let Some((_, material)) = stack.def(c).armor {
          assert_ne!(material, ArmorMaterial::Netherite, "kit {level}");
          if material == ArmorMaterial::Diamond {
            best = material;
          }
        }
        if let ItemKind::Tool(_, material) = stack.def(c).kind {
          assert_ne!(material, ToolMaterial::Netherite, "kit {level}");
        }
      }
    }
    assert_eq!(best, ArmorMaterial::Diamond, "kit 6 reaches diamond");
    let last: Vec<_> = kit(KIT_COUNT, c)
      .iter()
      .filter_map(|s| s.def(c).armor)
      .collect();
    assert!(last.iter().all(|a| a.1 == ArmorMaterial::Diamond));
  }

  #[test]
  fn r535_every_kit_has_the_five_parts() {
    let c = content();
    for level in 1..=KIT_COUNT {
      let stacks = kit(level, c);
      let kinds = kinds(&stacks);
      for piece in [
        ArmorPiece::Helmet,
        ArmorPiece::Chestplate,
        ArmorPiece::Leggings,
        ArmorPiece::Boots,
      ] {
        let has = kinds.iter().any(
          |k| matches!(k, ItemKind::Armor(p, _) if *p == piece),
        );
        assert!(has, "kit {level} lacks {piece:?}");
      }
      let sword = |k: &ItemKind| {
        matches!(k, ItemKind::Tool(ToolKind::Sword, _))
      };
      assert!(kinds.iter().any(sword), "kit {level} close weapon");
      assert!(kinds.contains(&ItemKind::Bow), "kit {level} bow");
      assert!(kinds.contains(&ItemKind::Arrow), "kit {level} ammunition");
      let pick = |k: &ItemKind| {
        matches!(k, ItemKind::Tool(ToolKind::Pickaxe, _))
      };
      assert!(kinds.iter().any(pick), "kit {level} tools");
      assert!(kinds.contains(&ItemKind::Potion), "kit {level} aid");
      let food = kinds.iter().any(|k| matches!(k, ItemKind::Food(_)));
      assert!(food, "kit {level} food");
    }
  }

  #[test]
  fn r650_every_kit_has_one_shield_after_the_weapons() {
    let c = content();
    for (level, unbreaking) in (1..=KIT_COUNT).zip([0, 0, 0, 1, 2, 3]) {
      let stacks = kit(level, c);
      let kinds = kinds(&stacks);
      let shields = kinds.iter().filter(|k| **k == ItemKind::Shield);
      assert_eq!(shields.count(), 1, "kit {level}");
      let at = kinds
        .iter()
        .position(|k| *k == ItemKind::Shield)
        .expect("counted above");
      assert_eq!(kinds[at - 1], ItemKind::Arrow, "after the weapons");
      let shield = &stacks[at];
      assert!(shield.vanishes_on_death(), "kit {level}");
      assert_eq!(shield.level_of(Enchantment::Unbreaking), unbreaking);
      assert_eq!(shield.enchants.len(), 1 + usize::from(unbreaking > 0));
    }
  }

  #[test]
  fn r535_the_kits_escalate_in_armour_points() {
    let c = content();
    let points = |level: u8| -> u32 {
      kit(level, c)
        .iter()
        .filter_map(|s| s.def(c).armor.map(|_| s))
        .map(|s| {
          let d = s.def(c);
          u32::from(d.max_damage) + 40 * u32::from(s.level_of(
            Enchantment::Protection,
          ))
        })
        .sum()
    };
    for level in 2..=KIT_COUNT {
      assert!(
        points(level) > points(level - 1),
        "kit {level} is not above kit {}",
        level - 1
      );
    }
  }

  #[test]
  fn r535_the_aids_follow_the_hazards_of_the_levels() {
    let c = content();
    let has = |level: u8, base: PotionBase| {
      kit(level, c)
        .iter()
        .any(|s| s.potion.is_some_and(|p| p.base == base))
    };
    assert!(has(4, PotionBase::WaterBreathing), "drowning, level 4");
    assert!(has(5, PotionBase::FireResistance), "fire, level 5");
    assert!(has(6, PotionBase::WaterBreathing));
    assert!(has(6, PotionBase::FireResistance));
    assert!(has(6, PotionBase::SlowFalling), "the End");
    assert!(!has(1, PotionBase::FireResistance));
  }

  #[test]
  fn r535_the_places_name_their_kits() {
    let want = [1, 2, 3, 4, 5, 6, 6];
    for (place, kit) in want.iter().enumerate() {
      let place = u8::try_from(place).expect("a place fits u8");
      assert_eq!(kit_of_place(place), *kit);
    }
  }

  #[test]
  #[should_panic(expected = "a provision place is 0 to 6")]
  fn r535_a_seventh_place_does_not_exist() {
    let _ = kit_of_place(7);
  }

  #[test]
  #[should_panic(expected = "a kit is 1 to 6")]
  fn r535_a_zeroth_kit_does_not_exist() {
    let _ = kit(0, content());
  }
}
