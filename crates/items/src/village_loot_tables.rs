//! VillageLootTables: the loot of the village chests (Spec 3.4.5, L1171 to
//! L1188, R357).
//!
//! The spec gives each container's rolls and typical contents, but no
//! weights or counts, so every listed item weighs 1 and gives one item
//! (APPROX). A "plus 1" roll is a second pool of "Bundle or nothing". The
//! Bundle is a gap, so that pool keeps only its nothing option, with
//! weight 1 (APPROX: the spec gives no weight), except the cartographer's
//! roll, which keeps the spec's weight of 2 (L1175). Items the game lacks
//! are dropped, and each drop is a gap named in the row of R357: Map,
//! Compass, Bundle, Saddle, Iron and Copper Spear, horse armour, and the
//! Bundle. The Spruce Sign is listed in the taiga house (R374).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockKind, DyeColor, FoodKind, ItemKind,
  RockKind, SeedKind, SmallFlower, ToolKind, ToolMaterial, WoodType,
};

use crate::loot_entry::LootEntry;
use crate::loot_pool::LootPool;
use crate::loot_table::LootTable;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The plains house chest: 3 to 8 picks, then one roll of a Bundle or
/// nothing [L1180] (R357). The Bundle is dropped, so the roll is nothing.
pub const VILLAGE_PLAINS_HOUSE_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (3, 8),
      entries: &[
        pick(ItemKind::GoldNugget, 1),
        pick(
          ItemKind::Block(BlockKind::Flower(SmallFlower::Dandelion)),
          1,
        ),
        pick(ItemKind::Block(BlockKind::Flower(SmallFlower::Poppy)), 1),
        pick(ItemKind::Food(FoodKind::Potato), 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Food(FoodKind::Apple), 1),
        pick(ItemKind::Book, 1),
        pick(ItemKind::Feather, 1),
        pick(ItemKind::Emerald, 1),
        pick(ItemKind::Block(BlockKind::Sapling(WoodType::Oak)), 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The desert house chest: 3 to 8 picks, then one roll of a Bundle or
/// nothing [L1176] (R357).
pub const VILLAGE_DESERT_HOUSE_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (3, 8),
      entries: &[
        pick(ItemKind::ClayBall, 1),
        pick(ItemKind::Dye(DyeColor::Green), 1),
        pick(ItemKind::Block(BlockKind::Cactus), 1),
        pick(ItemKind::Wheat, 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Book, 1),
        pick(ItemKind::Block(BlockKind::DeadBush), 1),
        pick(ItemKind::Emerald, 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The savanna house chest: 3 to 8 picks, then one roll of a Bundle or
/// nothing [L1181] (R357). The saddle is a gap.
pub const VILLAGE_SAVANNA_HOUSE_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (3, 8),
      entries: &[
        pick(ItemKind::GoldNugget, 1),
        pick(ItemKind::Block(BlockKind::ShortGrass), 1),
        pick(ItemKind::Block(BlockKind::TallGrass), 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Seeds(SeedKind::Wheat), 1),
        pick(ItemKind::Emerald, 1),
        pick(ItemKind::Block(BlockKind::Sapling(WoodType::Acacia)), 1),
        pick(ItemKind::Block(BlockKind::Torch), 1),
        pick(ItemKind::Bucket, 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The snowy house chest: 3 to 8 picks, then one roll of a Bundle or
/// nothing [L1183] (R357).
pub const VILLAGE_SNOWY_HOUSE_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (3, 8),
      entries: &[
        pick(ItemKind::Block(BlockKind::BlueIce), 1),
        pick(ItemKind::Block(BlockKind::SnowBlock), 1),
        pick(ItemKind::Food(FoodKind::Potato), 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Seeds(SeedKind::Beetroot), 1),
        pick(ItemKind::Food(FoodKind::BeetrootSoup), 1),
        pick(ItemKind::Block(BlockKind::Furnace), 1),
        pick(ItemKind::Emerald, 1),
        pick(ItemKind::Snowball, 1),
        pick(ItemKind::Coal, 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The taiga house chest: 3 to 8 picks, then one roll of a Bundle or
/// nothing [L1184] (R357). The spruce sign is listed (R374).
pub const VILLAGE_TAIGA_HOUSE_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (3, 8),
      entries: &[
        pick(ItemKind::IronNugget, 1),
        pick(ItemKind::Block(BlockKind::Fern), 1),
        pick(ItemKind::Block(BlockKind::LargeFern), 1),
        pick(ItemKind::Food(FoodKind::Potato), 1),
        pick(ItemKind::Food(FoodKind::SweetBerries), 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Seeds(SeedKind::Pumpkin), 1),
        pick(ItemKind::Food(FoodKind::PumpkinPie), 1),
        pick(ItemKind::Emerald, 1),
        pick(ItemKind::Block(BlockKind::Sapling(WoodType::Spruce)), 1),
        pick(ItemKind::Block(BlockKind::Log(WoodType::Spruce)), 1),
        pick(ItemKind::Block(BlockKind::WoodSign(WoodType::Spruce)), 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The armorer's chest, of snowy villages only: 1 to 5 picks [L1173]
/// (R357).
pub const VILLAGE_ARMORER_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 5),
    entries: &[
      pick(ItemKind::IronIngot, 1),
      pick(ItemKind::Food(FoodKind::Bread), 1),
      pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 1),
      pick(ItemKind::Emerald, 1),
    ],
  }],
  guaranteed: &[],
};

/// The butcher's chest: 1 to 5 picks [L1174] (R357).
pub const VILLAGE_BUTCHER_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 5),
    entries: &[
      pick(ItemKind::Emerald, 1),
      pick(ItemKind::Food(FoodKind::Porkchop), 1),
      pick(ItemKind::Wheat, 1),
      pick(ItemKind::Food(FoodKind::Beef), 1),
      pick(ItemKind::Food(FoodKind::Mutton), 1),
      pick(ItemKind::Coal, 1),
    ],
  }],
  guaranteed: &[],
};

/// The cartographer's chest: 1 to 5 picks, then one pick of a Bundle or
/// nothing, weight 2 [L1175] (R357). The map and the compass are gaps.
pub const VILLAGE_CARTOGRAPHER_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (1, 5),
      entries: &[
        pick(ItemKind::Paper, 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Stick, 1),
      ],
    },
    LootPool {
      picks: (1, 1),
      entries: &[LootEntry::nothing(2)],
    },
  ],
  guaranteed: &[],
};

/// The fisher's chest: 1 to 5 picks [L1177] (R357).
pub const VILLAGE_FISHER_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 5),
    entries: &[
      pick(ItemKind::Emerald, 1),
      pick(ItemKind::Food(FoodKind::Cod), 1),
      pick(ItemKind::Food(FoodKind::Salmon), 1),
      pick(ItemKind::WaterBucket, 1),
      pick(ItemKind::Block(BlockKind::Barrel), 1),
      pick(ItemKind::Seeds(SeedKind::Wheat), 1),
      pick(ItemKind::Coal, 1),
    ],
  }],
  guaranteed: &[],
};

/// The fletcher's chest: 1 to 5 picks [L1178] (R357).
pub const VILLAGE_FLETCHER_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 5),
    entries: &[
      pick(ItemKind::Emerald, 1),
      pick(ItemKind::Arrow, 1),
      pick(ItemKind::Feather, 1),
      pick(ItemKind::Egg, 1),
      pick(ItemKind::Flint, 1),
      pick(ItemKind::Stick, 1),
    ],
  }],
  guaranteed: &[],
};

/// The mason's chest: 1 to 5 picks [L1179] (R357).
pub const VILLAGE_MASON_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 5),
    entries: &[
      pick(ItemKind::ClayBall, 1),
      pick(ItemKind::Block(BlockKind::FlowerPot), 1),
      pick(ItemKind::Block(BlockKind::Rock(RockKind::Stone)), 1),
      pick(ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)), 1),
      pick(ItemKind::Food(FoodKind::Bread), 1),
      pick(ItemKind::Dye(DyeColor::Yellow), 1),
      pick(ItemKind::Block(BlockKind::Rock(RockKind::SmoothStone)), 1),
      pick(ItemKind::Emerald, 1),
    ],
  }],
  guaranteed: &[],
};

/// The shepherd's chest, of snowy villages only: 1 to 5 picks [L1182]
/// (R357).
pub const VILLAGE_SHEPHERD_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 5),
    entries: &[
      pick(ItemKind::Block(BlockKind::Wool(DyeColor::White)), 1),
      pick(ItemKind::Block(BlockKind::Wool(DyeColor::Black)), 1),
      pick(ItemKind::Block(BlockKind::Wool(DyeColor::Gray)), 1),
      pick(ItemKind::Block(BlockKind::Wool(DyeColor::Brown)), 1),
      pick(ItemKind::Block(BlockKind::Wool(DyeColor::LightGray)), 1),
      pick(ItemKind::Emerald, 1),
      pick(ItemKind::Shears, 1),
      pick(ItemKind::Wheat, 1),
    ],
  }],
  guaranteed: &[],
};

/// The tannery's chest: 1 to 5 picks, then one roll of a Bundle or nothing
/// [L1185] (R357). The leather armour is the four leather pieces, and the
/// saddle is a gap.
pub const VILLAGE_TANNERY_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (1, 5),
      entries: &[
        pick(ItemKind::Leather, 1),
        pick(
          ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
          1,
        ),
        pick(
          ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
          1,
        ),
        pick(
          ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Leather),
          1,
        ),
        pick(
          ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather),
          1,
        ),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Emerald, 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The temple chest: 3 to 8 picks [L1186] (R357).
pub const VILLAGE_TEMPLE_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (3, 8),
    entries: &[
      pick(ItemKind::Redstone, 1),
      pick(ItemKind::Food(FoodKind::Bread), 1),
      pick(ItemKind::Food(FoodKind::RottenFlesh), 1),
      pick(ItemKind::LapisLazuli, 1),
      pick(ItemKind::GoldIngot, 1),
      pick(ItemKind::Emerald, 1),
    ],
  }],
  guaranteed: &[],
};

/// The tool smith's chest: 3 to 8 picks [L1187] (R357).
pub const VILLAGE_TOOLSMITH_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (3, 8),
    entries: &[
      pick(ItemKind::Diamond, 1),
      pick(ItemKind::IronIngot, 1),
      pick(ItemKind::GoldIngot, 1),
      pick(ItemKind::Food(FoodKind::Bread), 1),
      pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron), 1),
      pick(ItemKind::Coal, 1),
      pick(ItemKind::Stick, 1),
      pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron), 1),
    ],
  }],
  guaranteed: &[],
};

/// The weaponsmith's chest: 3 to 8 picks, then one roll of a Bundle or
/// nothing [L1188] (R357). The spears, the saddle and the horse armours are
/// gaps.
pub const VILLAGE_WEAPONSMITH_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (3, 8),
      entries: &[
        pick(ItemKind::Diamond, 1),
        pick(ItemKind::IronIngot, 1),
        pick(ItemKind::GoldIngot, 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Food(FoodKind::Apple), 1),
        pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 1),
        pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 1),
        pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 1),
        pick(
          ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
          1,
        ),
        pick(
          ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
          1,
        ),
        pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 1),
        pick(ItemKind::Block(BlockKind::Obsidian), 1),
        pick(ItemKind::Block(BlockKind::Sapling(WoodType::Oak)), 1),
      ],
    },
    NOTHING_ROLL,
  ],
  guaranteed: &[],
};

/// The second pool of the "plus 1" rolls: one pick of a Bundle or nothing,
/// with the Bundle dropped and the nothing weight 1 (APPROX, R357).
const NOTHING_ROLL: LootPool = LootPool {
  picks: (1, 1),
  entries: &[LootEntry::nothing(1)],
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// One pick of `item` with weight `weight`, giving one item (R357).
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
  use super::{
    VILLAGE_ARMORER_CHEST, VILLAGE_BUTCHER_CHEST,
    VILLAGE_CARTOGRAPHER_CHEST, VILLAGE_DESERT_HOUSE_CHEST,
    VILLAGE_FISHER_CHEST, VILLAGE_FLETCHER_CHEST, VILLAGE_MASON_CHEST,
    VILLAGE_PLAINS_HOUSE_CHEST, VILLAGE_SAVANNA_HOUSE_CHEST,
    VILLAGE_SHEPHERD_CHEST, VILLAGE_SNOWY_HOUSE_CHEST,
    VILLAGE_TAIGA_HOUSE_CHEST, VILLAGE_TANNERY_CHEST, VILLAGE_TEMPLE_CHEST,
    VILLAGE_TOOLSMITH_CHEST, VILLAGE_WEAPONSMITH_CHEST,
  };
  use crate::loot_table::LootTable;
  use haiku_content::{Content, ItemKind};
  use haiku_core::Rng;

  /// Every village table, with its name for messages.
  fn tables() -> Vec<(&'static str, &'static LootTable)> {
    vec![
      ("plains house", &VILLAGE_PLAINS_HOUSE_CHEST),
      ("desert house", &VILLAGE_DESERT_HOUSE_CHEST),
      ("savanna house", &VILLAGE_SAVANNA_HOUSE_CHEST),
      ("snowy house", &VILLAGE_SNOWY_HOUSE_CHEST),
      ("taiga house", &VILLAGE_TAIGA_HOUSE_CHEST),
      ("armorer", &VILLAGE_ARMORER_CHEST),
      ("butcher", &VILLAGE_BUTCHER_CHEST),
      ("cartographer", &VILLAGE_CARTOGRAPHER_CHEST),
      ("fisher", &VILLAGE_FISHER_CHEST),
      ("fletcher", &VILLAGE_FLETCHER_CHEST),
      ("mason", &VILLAGE_MASON_CHEST),
      ("shepherd", &VILLAGE_SHEPHERD_CHEST),
      ("tannery", &VILLAGE_TANNERY_CHEST),
      ("temple", &VILLAGE_TEMPLE_CHEST),
      ("toolsmith", &VILLAGE_TOOLSMITH_CHEST),
      ("weaponsmith", &VILLAGE_WEAPONSMITH_CHEST),
    ]
  }

  /// The items a table names, without the nothing options.
  fn listed_items(table: &LootTable) -> Vec<ItemKind> {
    let mut out = Vec::new();
    for pool in table.pools {
      for entry in pool.entries {
        if let Some(item) = entry.item {
          out.push(item);
        }
      }
    }
    out
  }

  #[test]
  fn r357_there_are_sixteen_village_tables() {
    assert_eq!(tables().len(), 16, "the 16 containers of L1173 to L1188");
  }

  #[test]
  fn r357_every_village_table_rolls_only_listed_items() {
    let c = Content::get();
    for (name, table) in tables() {
      let listed = listed_items(table);
      for seed in 0..200_u64 {
        for stack in table.roll(&mut Rng::new(seed), c) {
          let kind = stack.def(c).kind;
          assert!(listed.contains(&kind), "{name} rolled {kind:?}");
        }
      }
    }
  }

  #[test]
  fn r357_every_house_table_ends_in_a_nothing_roll() {
    let houses = [
      &VILLAGE_PLAINS_HOUSE_CHEST,
      &VILLAGE_DESERT_HOUSE_CHEST,
      &VILLAGE_SAVANNA_HOUSE_CHEST,
      &VILLAGE_SNOWY_HOUSE_CHEST,
      &VILLAGE_TAIGA_HOUSE_CHEST,
    ];
    for table in houses {
      assert_eq!(table.pools.len(), 2, "a pick pool and a plus 1 pool");
      let last = &table.pools[1];
      assert_eq!(last.picks, (1, 1), "one pick of the plus 1 roll");
      assert!(last.entries.iter().all(|e| e.item.is_none()));
    }
  }

  #[test]
  fn r357_the_house_picks_are_three_to_eight() {
    for table in [
      &VILLAGE_PLAINS_HOUSE_CHEST,
      &VILLAGE_DESERT_HOUSE_CHEST,
      &VILLAGE_SAVANNA_HOUSE_CHEST,
      &VILLAGE_SNOWY_HOUSE_CHEST,
      &VILLAGE_TAIGA_HOUSE_CHEST,
    ] {
      assert_eq!(table.pools[0].picks, (3, 8), "L1176 to L1184");
    }
  }

  #[test]
  fn r357_the_cartographer_keeps_its_nothing_weight_of_two() {
    let nothing = &VILLAGE_CARTOGRAPHER_CHEST.pools[1];
    assert_eq!(nothing.entries.len(), 1, "the Bundle is a gap");
    assert_eq!(nothing.entries[0].weight, 2, "weight 2 [L1175]");
  }

  #[test]
  fn r357_the_armorer_takes_one_to_five_picks() {
    assert_eq!(VILLAGE_ARMORER_CHEST.pools[0].picks, (1, 5), "L1173");
    assert_eq!(VILLAGE_TEMPLE_CHEST.pools[0].picks, (3, 8), "L1186");
  }

  #[test]
  fn r357_the_shepherd_lists_five_wools() {
    let wools = listed_items(&VILLAGE_SHEPHERD_CHEST)
      .iter()
      .filter(|item| matches!(item, ItemKind::Block(_)))
      .count();
    assert_eq!(wools, 5, "White, Black, Gray, Brown and Light Gray [L1182]");
  }
}
