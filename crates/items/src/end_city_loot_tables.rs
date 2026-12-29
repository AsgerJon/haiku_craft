//! EndCityLootTables: the loot of the chest in the hold of an End ship
//! (Spec 3.17.2, L1410; R567).
//!
//! The spec gives one list for the chests of an End City: 2 to 6 picks
//! by weight, then one roll of nothing (14) or a Spire Armor Trim (1). It
//! puts the Elytra of the ship in an item frame. This game has no item
//! frame, so the chest of the ship holds the picks of the city and
//! exactly one Elytra.
//!
//! Gaps, each dropped from the list: the horse armours (1 each), which
//! are not items here; the Spire Armor Trim, so its roll keeps only the
//! nothing option with its weight of 14; and the enchantments of the
//! gear (level 20 to 39), so the gear is plain, as in R358.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, ItemKind, SeedKind, ToolKind, ToolMaterial,
};

use crate::loot_entry::LootEntry;
use crate::loot_pool::LootPool;
use crate::loot_table::LootTable;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chest in the hold of an End ship: the two pools of an End City
/// chest, then one Elytra [L1410] (R567). No pool lists the Elytra, so a
/// roll holds exactly one.
pub const END_SHIP_CHEST: LootTable = LootTable {
  pools: &END_CITY_POOLS,
  guaranteed: &[(ItemKind::Elytra, 1)],
};

/// The chest in the chart hall of a great End ship: the two pools of an
/// End City chest and no Elytra (R600). APPROX: the owner wants the player
/// to get his Elytra out of the machine aboard, so no chest there holds a
/// whole one.
pub const SHIP_CHART_CHEST: LootTable = LootTable {
  pools: &END_CITY_POOLS,
  guaranteed: &[],
};

/// The pools of an End City chest, in the order of the spec's list
/// [L1410]: 2 to 6 picks, then the trim roll.
const END_CITY_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (2, 6),
    entries: &END_CITY_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &END_CITY_TRIM_ROLL,
  },
];

/// The picks of an End City chest [L1410]: Diamond (5, 2 to 7), Iron
/// Ingot (10, 4 to 8), Gold Ingot (15), Emerald (2), Beetroot Seeds (5)
/// and Saddle (3). Gold Ingot, Emerald and Beetroot Seeds name no count,
/// so each gives one (APPROX). The spec's "enchanted diamond and iron
/// gear (3 each)" names the two families and not their pieces, so each of
/// the five tools and four armour pieces of both takes 3, as R355 reads
/// the iron family of the Stronghold (APPROX). The weights sum to 94.
const END_CITY_PICKS: [LootEntry; 24] = [
  ranged(ItemKind::Diamond, 5, 2, 7),
  ranged(ItemKind::IronIngot, 10, 4, 8),
  pick(ItemKind::GoldIngot, 15),
  pick(ItemKind::Emerald, 2),
  pick(ItemKind::Seeds(SeedKind::Beetroot), 5),
  pick(ItemKind::Saddle, 3),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond), 3),
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond), 3),
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Diamond), 3),
  pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond), 3),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond), 3),
  pick(
    ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond),
    3,
  ),
  pick(
    ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond),
    3,
  ),
  pick(
    ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Diamond),
    3,
  ),
  pick(
    ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond),
    3,
  ),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron), 3),
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 3),
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron), 3),
  pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Iron), 3),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 3),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 3),
  pick(
    ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
    3,
  ),
  pick(
    ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
    3,
  ),
  pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 3),
];

/// The trim roll of an End City chest: nothing (14) alone [L1410]. The
/// Spire Armor Trim (1) is a gap, so this pool gives no stack, as in
/// R353.
const END_CITY_TRIM_ROLL: [LootEntry; 1] = [LootEntry::nothing(14)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A pick of `item` with weight `weight` and a count from `min` to `max`,
/// both included (R567).
const fn ranged(item: ItemKind, weight: u32, min: u8, max: u8) -> LootEntry {
  LootEntry {
    item: Some(item),
    weight,
    min,
    max,
  }
}

/// One pick of `item` with weight `weight`, giving one item (R567).
const fn pick(item: ItemKind, weight: u32) -> LootEntry {
  LootEntry {
    item: Some(item),
    weight,
    min: 1,
    max: 1,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;
  use haiku_core::Rng;

  use super::*;

  /// The weight and the count range of the pick of `item`.
  fn row(item: ItemKind) -> (u32, u8, u8) {
    let entry = END_CITY_PICKS
      .iter()
      .find(|e| e.item == Some(item))
      .unwrap_or_else(|| panic!("{item:?} is not a pick of the city"));
    (entry.weight, entry.min, entry.max)
  }

  #[test]
  fn r567_the_ship_chest_holds_exactly_one_elytra() {
    let c = Content::get();
    for seed in 0..500_u64 {
      let stacks = END_SHIP_CHEST.roll(&mut Rng::new(seed), c);
      let wings: Vec<u8> = stacks
        .iter()
        .filter(|s| s.def(c).kind == ItemKind::Elytra)
        .map(|s| s.count)
        .collect();
      assert_eq!(wings, [1], "seed {seed}");
    }
  }

  #[test]
  fn r600_the_chart_chest_rolls_the_picks_of_the_city_and_no_elytra() {
    let c = Content::get();
    for seed in 0..500_u64 {
      let stacks = SHIP_CHART_CHEST.roll(&mut Rng::new(seed), c);
      assert!((2..=6).contains(&stacks.len()), "seed {seed}");
      let wings =
        stacks.iter().any(|s| s.def(c).kind == ItemKind::Elytra);
      assert!(!wings, "seed {seed} rolled an Elytra");
      // The same rolls as the small ship's chest, without its Elytra.
      let mut small = END_SHIP_CHEST.roll(&mut Rng::new(seed), c);
      small.retain(|s| s.def(c).kind != ItemKind::Elytra);
      assert_eq!(small, stacks, "seed {seed}");
    }
  }

  #[test]
  fn r567_the_ship_chest_rolls_only_the_picks_of_the_city() {
    let c = Content::get();
    let mut listed: Vec<ItemKind> =
      END_CITY_PICKS.iter().filter_map(|e| e.item).collect();
    assert!(!listed.contains(&ItemKind::Elytra), "no pick is an Elytra");
    listed.push(ItemKind::Elytra);
    for seed in 0..500_u64 {
      let stacks = END_SHIP_CHEST.roll(&mut Rng::new(seed), c);
      // Two to six picks of at least one item each, and the Elytra.
      assert!((3..=7).contains(&stacks.len()), "seed {seed}");
      for stack in stacks {
        let kind = stack.def(c).kind;
        assert!(listed.contains(&kind), "seed {seed} rolled {kind:?}");
      }
    }
  }

  #[test]
  fn r567_the_pools_have_the_picks_and_the_weights_of_l1410() {
    let picks: Vec<(u8, u8)> =
      END_SHIP_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(picks, [(2, 6), (1, 1)], "L1410");
    assert_eq!(row(ItemKind::Diamond), (5, 2, 7));
    assert_eq!(row(ItemKind::IronIngot), (10, 4, 8));
    assert_eq!(row(ItemKind::GoldIngot), (15, 1, 1));
    assert_eq!(row(ItemKind::Emerald), (2, 1, 1));
    assert_eq!(row(ItemKind::Seeds(SeedKind::Beetroot)), (5, 1, 1));
    assert_eq!(row(ItemKind::Saddle), (3, 1, 1));
    let gear: Vec<&LootEntry> = END_CITY_PICKS
      .iter()
      .filter(|e| {
        matches!(e.item, Some(ItemKind::Tool(..) | ItemKind::Armor(..)))
      })
      .collect();
    assert_eq!(gear.len(), 18, "nine pieces of diamond and nine of iron");
    assert!(gear.iter().all(|e| (e.weight, e.min, e.max) == (3, 1, 1)));
    let total: u32 = END_CITY_PICKS.iter().map(|e| e.weight).sum();
    assert_eq!(total, 94);
  }

  #[test]
  fn r567_no_pick_of_the_city_is_listed_twice() {
    for (i, a) in END_CITY_PICKS.iter().enumerate() {
      for b in &END_CITY_PICKS[i + 1..] {
        assert_ne!(a.item, b.item, "{:?} is listed twice", a.item);
      }
    }
  }

  #[test]
  fn r567_the_trim_roll_is_nothing_with_its_weight_of_14() {
    assert_eq!(END_CITY_TRIM_ROLL, [LootEntry::nothing(14)], "L1410");
    let pool = &END_SHIP_CHEST.pools[1];
    let c = Content::get();
    for seed in 0..50_u64 {
      assert!(pool.roll(&mut Rng::new(seed), c).is_empty(), "seed {seed}");
    }
  }
}
