//! LootTables: the loot of the structures' chests (Spec 3.14, R191).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockKind, DyeColor, FoodKind, ItemKind,
  MineralKind, PatternItem, RockKind, SeedKind, ToolKind, ToolMaterial,
  WoodType,
};

use crate::loot_entry::LootEntry;
use crate::loot_pool::LootPool;
use crate::loot_table::LootTable;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The igloo chest: 2 to 8 picks from the igloo's list, then one Golden
/// Apple (L1372). It is one pool, so it gives the same loot per seed as
/// before pools existed (R350).
pub const IGLOO_CHEST: LootTable = LootTable {
  pools: &IGLOO_POOLS,
  guaranteed: &[(ItemKind::Food(FoodKind::GoldenApple), 1)],
};

/// The igloo's pools: one pool of 2 to 8 picks (L1372).
const IGLOO_POOLS: [LootPool; 1] = [LootPool {
  picks: (2, 8),
  entries: &IGLOO_PICKS,
}];

/// The igloo's picks, with their weights and count ranges (L1372). Apple
/// is 1 to 3 and Coal 1 to 4; Wheat is 2 to 3. The other picks name no
/// count range, so each gives one (APPROX, R191).
const IGLOO_PICKS: [LootEntry; 7] = [
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::Apple)),
    weight: 15,
    min: 1,
    max: 3,
  },
  LootEntry {
    item: Some(ItemKind::Coal),
    weight: 15,
    min: 1,
    max: 4,
  },
  LootEntry {
    item: Some(ItemKind::GoldNugget),
    weight: 10,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone)),
    weight: 2,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::RottenFlesh)),
    weight: 10,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Emerald),
    weight: 1,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Wheat),
    weight: 10,
    min: 2,
    max: 3,
  },
];

/// The Buried Treasure chest: one Heart of the Sea, then four pools of
/// picks [L1377] (R352). The items the game lacks are dropped, and each
/// drop is a gap named in the row of R352.
pub const BURIED_TREASURE_CHEST: LootTable = LootTable {
  pools: &BURIED_TREASURE_POOLS,
  guaranteed: &[(ItemKind::HeartOfTheSea, 1)],
};

/// The Buried Treasure pools, in the order of the spec's list [L1377].
///
/// The potions roll and the nautilus armour roll are not here, since
/// every item of the nautilus roll and both potion items are gaps (R352).
const BURIED_TREASURE_POOLS: [LootPool; 4] = [
  LootPool {
    picks: (5, 8),
    entries: &BURIED_TREASURE_INGOTS,
  },
  LootPool {
    picks: (1, 3),
    entries: &BURIED_TREASURE_GEMS,
  },
  LootPool {
    picks: (0, 1),
    entries: &BURIED_TREASURE_GEAR,
  },
  LootPool {
    picks: (2, 2),
    entries: &BURIED_TREASURE_FOOD,
  },
];

/// The ingot pool: 5 to 8 picks of Iron Ingot (20), Gold Ingot (10), and
/// TNT (5) [L1377]. Each pick gives one item: no count is named (APPROX,
/// R352).
const BURIED_TREASURE_INGOTS: [LootEntry; 3] = [
  LootEntry {
    item: Some(ItemKind::IronIngot),
    weight: 20,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::GoldIngot),
    weight: 10,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::Tnt)),
    weight: 5,
    min: 1,
    max: 1,
  },
];

/// The gem pool: 1 to 3 picks of Emerald (5, 4 to 8), Diamond (5), and
/// Prismarine Crystals (5) [L1377]. Diamond and Prismarine Crystals name
/// no count, so each gives one (APPROX, R352).
const BURIED_TREASURE_GEMS: [LootEntry; 3] = [
  LootEntry {
    item: Some(ItemKind::Emerald),
    weight: 5,
    min: 4,
    max: 8,
  },
  LootEntry {
    item: Some(ItemKind::Diamond),
    weight: 5,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::PrismarineCrystals),
    weight: 5,
    min: 1,
    max: 1,
  },
];

/// The gear pool: 0 to 1 of Leather Chestplate and Iron Sword [L1377].
/// The Iron Spear is dropped (a gap, R352). The spec gives no weights, so
/// the two entries weigh the same (APPROX), and each gives one item.
const BURIED_TREASURE_GEAR: [LootEntry; 2] = [
  LootEntry {
    item: Some(ItemKind::Armor(
      ArmorPiece::Chestplate,
      ArmorMaterial::Leather,
    )),
    weight: 1,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron)),
    weight: 1,
    min: 1,
    max: 1,
  },
];

/// The food pool: 2 picks of Cooked Cod or Cooked Salmon [L1377]. The
/// spec gives no weights, so the two weigh the same (APPROX, R352), and
/// each pick gives one item.
const BURIED_TREASURE_FOOD: [LootEntry; 2] = [
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::CookedCod)),
    weight: 1,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::CookedSalmon)),
    weight: 1,
    min: 1,
    max: 1,
  },
];

/// The Desert Pyramid chest: 2 to 4 picks of the pyramid's list, then 4
/// picks of sand and its neighbours, then a roll of nothing [L1363]
/// (R353). The spec gives one table for the four chests, so each of them
/// gets this one (APPROX). The Enchanted Book, the horse armours and the
/// Dune Armor Trim templates are dropped, and so is the suspicious sand
/// loot: each is a gap (R353).
pub const DESERT_PYRAMID_CHEST: LootTable = LootTable {
  pools: &DESERT_PYRAMID_POOLS,
  guaranteed: &[],
};

/// The Desert Pyramid pools, in the order of the spec's list [L1363].
///
/// The last pool holds only its nothing entry, since its one item (Dune
/// Armor Trim, weight 1) is a gap. It gives no stack, and it is kept so
/// that a later unit adds the trim with the spec's weights.
const DESERT_PYRAMID_POOLS: [LootPool; 3] = [
  LootPool {
    picks: (2, 4),
    entries: &DESERT_PYRAMID_PICKS,
  },
  LootPool {
    picks: (4, 4),
    entries: &DESERT_PYRAMID_SAND,
  },
  LootPool {
    picks: (1, 1),
    entries: &DESERT_PYRAMID_TRIM_ROLL,
  },
];

/// The first Desert Pyramid pool: the listed picks, then nothing (15)
/// [L1363]. Each pick gives one item, since the spec names no count for
/// these (APPROX, R353). The Enchanted Book (20) and the horse armours
/// (Copper 15, Iron 15, Golden 10, Diamond 5) are gaps, so they are
/// dropped, and the other weights keep their spec values.
const DESERT_PYRAMID_PICKS: [LootEntry; 11] = [
  LootEntry {
    item: Some(ItemKind::Diamond),
    weight: 5,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::IronIngot),
    weight: 15,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::GoldIngot),
    weight: 15,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Emerald),
    weight: 15,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Bone),
    weight: 25,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::SpiderEye)),
    weight: 25,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::RottenFlesh)),
    weight: 25,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Leather),
    weight: 20,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::GoldenApple)),
    weight: 20,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::EnchantedGoldenApple)),
    weight: 2,
    min: 1,
    max: 1,
  },
  LootEntry::nothing(15),
];

/// The second Desert Pyramid pool: 4 picks of Bone, Gunpowder, Rotten
/// Flesh, String or Sand, at 10 each, each pick a stack of 1 to 8
/// [L1363] (R353). The count range is read as the count of each pick
/// (APPROX).
const DESERT_PYRAMID_SAND: [LootEntry; 5] = [
  LootEntry {
    item: Some(ItemKind::Bone),
    weight: 10,
    min: 1,
    max: 8,
  },
  LootEntry {
    item: Some(ItemKind::Gunpowder),
    weight: 10,
    min: 1,
    max: 8,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::RottenFlesh)),
    weight: 10,
    min: 1,
    max: 8,
  },
  LootEntry {
    item: Some(ItemKind::String),
    weight: 10,
    min: 1,
    max: 8,
  },
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::Sand)),
    weight: 10,
    min: 1,
    max: 8,
  },
];

/// The third Desert Pyramid pool: nothing (6) alone, since the two Dune
/// Armor Trim templates (1) are a gap (R353). A pool that gives nothing
/// still draws its pick, so it keeps the spec's weight for the nothing
/// option.
const DESERT_PYRAMID_TRIM_ROLL: [LootEntry; 1] = [LootEntry::nothing(6)];

/// The Jungle Temple chest: 2 to 6 picks of the temple's list, then a
/// roll of nothing [L1366] (R353). The spec gives one table for the main
/// and the hidden chest, so both get this one (APPROX). The Bamboo item
/// (15), the Enchanted Book (1), the horse armours and the Wild Armor
/// Trim templates are dropped, and each is a gap (R353).
pub const JUNGLE_TEMPLE_CHEST: LootTable = LootTable {
  pools: &JUNGLE_TEMPLE_POOLS,
  guaranteed: &[],
};

/// The Jungle Temple pools, in the order of the spec's list [L1366].
const JUNGLE_TEMPLE_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (2, 6),
    entries: &JUNGLE_TEMPLE_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &JUNGLE_TEMPLE_TRIM_ROLL,
  },
];

/// The first Jungle Temple pool: the listed picks [L1366]. Each pick
/// gives one item, since the spec names no count (APPROX, R353). The
/// other weights keep their spec values.
const JUNGLE_TEMPLE_PICKS: [LootEntry; 7] = [
  LootEntry {
    item: Some(ItemKind::Diamond),
    weight: 3,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::IronIngot),
    weight: 10,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::GoldIngot),
    weight: 15,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Emerald),
    weight: 2,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Bone),
    weight: 20,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Food(FoodKind::RottenFlesh)),
    weight: 16,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: Some(ItemKind::Leather),
    weight: 3,
    min: 1,
    max: 1,
  },
];

/// The second Jungle Temple pool: nothing (2) alone, since the two Wild
/// Armor Trim templates (1) are a gap (R353). As for the Desert Pyramid's
/// trim roll, it keeps the nothing weight for a later unit.
const JUNGLE_TEMPLE_TRIM_ROLL: [LootEntry; 1] = [LootEntry::nothing(2)];

/// The Shipwreck supply chest: 3 to 10 picks of the supply list, then one
/// roll of nothing for the trims and one for the nautilus armour [L1380]
/// (R354). The Coast Armor Trim and the nautilus armour are gaps, so each
/// of those rolls keeps only its nothing entry.
pub const SHIPWRECK_SUPPLY_CHEST: LootTable = LootTable {
  pools: &SHIPWRECK_SUPPLY_POOLS,
  guaranteed: &[],
};

/// The supply pools, in the order of the spec's list [L1380] (R354).
const SHIPWRECK_SUPPLY_POOLS: [LootPool; 3] = [
  LootPool {
    picks: (3, 10),
    entries: &SHIPWRECK_SUPPLY_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &SHIPWRECK_TRIM_ROLL,
  },
  LootPool {
    picks: (1, 1),
    entries: &SHIPWRECK_NAUTILUS_ROLL,
  },
];

/// The weight of the stew among the supply picks: 60 of 504, which is the
/// 10 of 84 of the suspicious stew document (6.4; R596).
const SUPPLY_STEW: u32 = 60;

/// The weight of each other supply pick. APPROX: the documents give none
/// for them, so the twelve share what the stew leaves in equal parts.
const SUPPLY_OTHER: u32 = 37;

/// The supply picks [L1380] (R354, R596). Each pick gives one item
/// (APPROX). The spec names "enchanted Leather armor" with no piece, so it
/// is drawn as a Leather Chestplate (APPROX), without its enchantment (a
/// gap). Bamboo is a gap (R353), so it is dropped. The stew gets its
/// effect from `StewDraw::SHIPWRECK`.
const SHIPWRECK_SUPPLY_PICKS: [LootEntry; 13] = [
  pick(ItemKind::Paper, SUPPLY_OTHER),
  pick(ItemKind::Food(FoodKind::Potato), SUPPLY_OTHER),
  pick(ItemKind::Block(BlockKind::MossBlock), SUPPLY_OTHER),
  pick(ItemKind::Food(FoodKind::PoisonousPotato), SUPPLY_OTHER),
  pick(ItemKind::Food(FoodKind::Carrot), SUPPLY_OTHER),
  pick(ItemKind::Wheat, SUPPLY_OTHER),
  pick(ItemKind::Food(FoodKind::SuspiciousStew), SUPPLY_STEW),
  pick(ItemKind::Coal, SUPPLY_OTHER),
  pick(ItemKind::Food(FoodKind::RottenFlesh), SUPPLY_OTHER),
  pick(ItemKind::Block(BlockKind::Pumpkin), SUPPLY_OTHER),
  pick(ItemKind::Gunpowder, SUPPLY_OTHER),
  pick(ItemKind::Block(BlockKind::Tnt), SUPPLY_OTHER),
  pick(
    ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
    SUPPLY_OTHER,
  ),
];

/// The Shipwreck map chest: one Buried Treasure Map, then 3 picks and the
/// same two rolls of nothing as the supply chest [L1380] (R354). The map
/// is a gap, and so are the Compass and the Clock, so the map item is
/// dropped with them.
pub const SHIPWRECK_MAP_CHEST: LootTable = LootTable {
  pools: &SHIPWRECK_MAP_POOLS,
  guaranteed: &[],
};

/// The map pools: the picks, then the trim and nautilus rolls (R354).
const SHIPWRECK_MAP_POOLS: [LootPool; 3] = [
  LootPool {
    picks: (3, 3),
    entries: &SHIPWRECK_MAP_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &SHIPWRECK_TRIM_ROLL,
  },
  LootPool {
    picks: (1, 1),
    entries: &SHIPWRECK_NAUTILUS_ROLL,
  },
];

/// The map picks: Paper (20), Feather (10) and Book (5) [L1380] (R354).
/// Each pick gives one item (APPROX). The Compass, Map and Clock are gaps.
const SHIPWRECK_MAP_PICKS: [LootEntry; 3] = [
  pick(ItemKind::Paper, 20),
  pick(ItemKind::Feather, 10),
  pick(ItemKind::Book, 5),
];

/// The Shipwreck treasure chest: 3 to 6 picks of ingots and gems, then 2
/// to 5 picks of nuggets and lapis, then the same two rolls of nothing
/// [L1380] (R354). The Bottle o' Enchanting is a gap, so it is dropped.
pub const SHIPWRECK_TREASURE_CHEST: LootTable = LootTable {
  pools: &SHIPWRECK_TREASURE_POOLS,
  guaranteed: &[],
};

/// The treasure pools, in the order of the spec's list [L1380] (R354).
const SHIPWRECK_TREASURE_POOLS: [LootPool; 4] = [
  LootPool {
    picks: (3, 6),
    entries: &SHIPWRECK_INGOTS,
  },
  LootPool {
    picks: (2, 5),
    entries: &SHIPWRECK_NUGGETS,
  },
  LootPool {
    picks: (1, 1),
    entries: &SHIPWRECK_TRIM_ROLL,
  },
  LootPool {
    picks: (1, 1),
    entries: &SHIPWRECK_NAUTILUS_ROLL,
  },
];

/// The ingot picks: Iron Ingot (90), Gold Ingot (10), Emerald (40) and
/// Diamond (5) [L1380] (R354). Each pick gives one item (APPROX).
const SHIPWRECK_INGOTS: [LootEntry; 4] = [
  pick(ItemKind::IronIngot, 90),
  pick(ItemKind::GoldIngot, 10),
  pick(ItemKind::Emerald, 40),
  pick(ItemKind::Diamond, 5),
];

/// The nugget picks: Iron Nugget (50), Gold Nugget (10) and Lapis Lazuli
/// (20) [L1380] (R354). Each pick gives one item (APPROX).
const SHIPWRECK_NUGGETS: [LootEntry; 3] = [
  pick(ItemKind::IronNugget, 50),
  pick(ItemKind::GoldNugget, 10),
  pick(ItemKind::LapisLazuli, 20),
];

/// The roll of nothing for the trims (5). Its Coast Armor Trim (1) is a
/// gap and is dropped, so the roll gives nothing (R354).
const SHIPWRECK_TRIM_ROLL: [LootEntry; 1] = [LootEntry::nothing(5)];

/// The roll of nothing for the nautilus armour (148). Its armour is a gap,
/// so the roll gives nothing (R354).
const SHIPWRECK_NAUTILUS_ROLL: [LootEntry; 1] = [LootEntry::nothing(148)];

/// The small Ocean Ruin chest: 2 to 8 picks of the ruin list, then one pick
/// of the armour list [L1383] (R354). The Stone Spear, the Fishing Rod and
/// the Buried Treasure Map are gaps and are dropped. The nautilus armour
/// roll names no weights and only gaps, so it is not built.
pub const OCEAN_RUIN_SMALL_CHEST: LootTable = LootTable {
  pools: &OCEAN_RUIN_SMALL_POOLS,
  guaranteed: &[],
};

/// The small ruin pools, in the order of the spec's list [L1383] (R354).
const OCEAN_RUIN_SMALL_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (2, 8),
    entries: &OCEAN_RUIN_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &OCEAN_RUIN_GEAR,
  },
];

/// The big Ocean Ruin chest: the small table with a Golden Apple added to
/// its picks, since the spec says "similar with Golden Apple and Enchanted
/// Book" [L1383] (R354). The Enchanted Book is a gap, and the bigger map
/// chance has no map item, so both are dropped. The Golden Apple weighs 1
/// (APPROX: no weight is named).
pub const OCEAN_RUIN_BIG_CHEST: LootTable = LootTable {
  pools: &OCEAN_RUIN_BIG_POOLS,
  guaranteed: &[],
};

/// The big ruin pools: the picks with the Golden Apple, then the armour
/// pick (R354).
const OCEAN_RUIN_BIG_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (2, 8),
    entries: &OCEAN_RUIN_BIG_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &OCEAN_RUIN_GEAR,
  },
];

/// The ruin picks: Coal, Gold Nugget, Stone Axe, Rotten Flesh, Emerald and
/// Wheat [L1383] (R354). The spec gives no weights, so each weighs 1
/// (APPROX), and each pick gives one item (APPROX).
const OCEAN_RUIN_PICKS: [LootEntry; 6] = [
  pick(ItemKind::Coal, 1),
  pick(ItemKind::GoldNugget, 1),
  pick(
    ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
    1,
  ),
  pick(ItemKind::Food(FoodKind::RottenFlesh), 1),
  pick(ItemKind::Emerald, 1),
  pick(ItemKind::Wheat, 1),
];

/// The big ruin picks: the ruin picks and a Golden Apple (R354).
const OCEAN_RUIN_BIG_PICKS: [LootEntry; 7] = [
  pick(ItemKind::Coal, 1),
  pick(ItemKind::GoldNugget, 1),
  pick(
    ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
    1,
  ),
  pick(ItemKind::Food(FoodKind::RottenFlesh), 1),
  pick(ItemKind::Emerald, 1),
  pick(ItemKind::Wheat, 1),
  pick(ItemKind::Food(FoodKind::GoldenApple), 1),
];

/// The ruin's armour pick: Leather Chestplate and Golden Helmet, each
/// weighing 1 (APPROX, the spec names no weights) [L1383] (R354).
const OCEAN_RUIN_GEAR: [LootEntry; 2] = [
  pick(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather), 1),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden), 1),
];

/// The Mineshaft chest, of the Mineshaft and of the Mesa Mineshaft [L1358]
/// (R355): one pick of the first pool, then 2 to 4 picks of the stock, then
/// 3 torches. The spec gives one table for every chest of a mineshaft, so
/// each takes this one (APPROX). The Name Tag, the Enchanted Book, the
/// rails, the Music Disc Bounce are dropped, since the game lacks them, and
/// each is a gap (R355).
pub const MINESHAFT_CHEST: LootTable = LootTable {
  pools: &MINESHAFT_POOLS,
  guaranteed: &[],
};

/// The Mineshaft pools, in the order of the spec's list [L1358] (R355).
///
/// The last pool holds the rails and the torch, and its three picks are
/// three of them (R359; the rails were absent under R355).
const MINESHAFT_POOLS: [LootPool; 3] = [
  LootPool {
    picks: (1, 1),
    entries: &MINESHAFT_PICKS,
  },
  LootPool {
    picks: (2, 4),
    entries: &MINESHAFT_STOCK,
  },
  LootPool {
    picks: (3, 3),
    entries: &MINESHAFT_RAILS_AND_TORCHES,
  },
];

/// The first Mineshaft pool: a Golden Apple (20), an Enchanted Golden Apple
/// (1), an Iron Pickaxe (5) or nothing (5) [L1358] (R355). The Name Tag (30)
/// and the Enchanted Book (10) are gaps, so they are dropped.
const MINESHAFT_PICKS: [LootEntry; 4] = [
  pick(ItemKind::Food(FoodKind::GoldenApple), 20),
  pick(ItemKind::Food(FoodKind::EnchantedGoldenApple), 1),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron), 5),
  LootEntry::nothing(5),
];

/// The stock of the second Mineshaft pool, 2 to 4 picks [L1358] (R355).
/// The Iron Ingot counts 1 to 5 and the Redstone 4 to 9 [L1358]. The other
/// picks give one each, since the spec names no count for them (APPROX).
const MINESHAFT_STOCK: [LootEntry; 11] = [
  LootEntry {
    item: Some(ItemKind::IronIngot),
    weight: 10,
    min: 1,
    max: 5,
  },
  pick(ItemKind::GoldIngot, 5),
  LootEntry {
    item: Some(ItemKind::Redstone),
    weight: 5,
    min: 4,
    max: 9,
  },
  pick(ItemKind::LapisLazuli, 5),
  pick(ItemKind::Diamond, 3),
  pick(ItemKind::Coal, 10),
  pick(ItemKind::Food(FoodKind::Bread), 15),
  pick(ItemKind::Food(FoodKind::GlowBerries), 15),
  pick(ItemKind::Seeds(SeedKind::Melon), 10),
  pick(ItemKind::Seeds(SeedKind::Pumpkin), 10),
  pick(ItemKind::Seeds(SeedKind::Beetroot), 10),
];

/// The third Mineshaft pool: 3 picks of a Rail (20, 4 to 8), Powered Rail
/// (5), Detector Rail (5), Activator Rail (5) or Torch (15) [L1358] (R359).
/// The rails are block items, so they stay (R355 dropped them while rails
/// were absent). The Music Disc Bounce (10) is a gap, so it is dropped.
const MINESHAFT_RAILS_AND_TORCHES: [LootEntry; 5] = [
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::Rail)),
    weight: 20,
    min: 4,
    max: 8,
  },
  pick(ItemKind::Block(BlockKind::PoweredRail), 5),
  pick(ItemKind::Block(BlockKind::DetectorRail), 5),
  pick(ItemKind::Block(BlockKind::ActivatorRail), 5),
  pick(ItemKind::Block(BlockKind::Torch), 15),
];

/// The Stronghold corridor chest: 2 to 3 picks, then one roll of nothing
/// [L1348] (R355). The spec's roll is nothing (9) or an Eye Armor Trim (1),
/// and the trim is a gap, so only the nothing (9) stays.
pub const STRONGHOLD_CORRIDOR_CHEST: LootTable = LootTable {
  pools: &STRONGHOLD_CORRIDOR_POOLS,
  guaranteed: &[],
};

/// The Stronghold corridor pools, in the order of the spec's list (R355).
const STRONGHOLD_CORRIDOR_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (2, 3),
    entries: &STRONGHOLD_CORRIDOR_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &STRONGHOLD_CORRIDOR_TRIM_ROLL,
  },
];

/// The first corridor pool [L1348] (R355): an Ender Pearl (10), a Diamond
/// (3), Iron Ingot (10), Gold Ingot (5), Redstone (5), Bread (15), Apple
/// (15) and Golden Apple (1). Leather has no weight in the spec, so it
/// takes 1 (APPROX). The spec's "iron tools and armor (5 each)" names the
/// family and not its pieces, so each of the five iron tools and four
/// iron armour pieces takes 5 (APPROX). The horse armours, the Music Disc
/// Otherside and the Enchanted Book (level 30) are gaps, so they are
/// dropped.
const STRONGHOLD_CORRIDOR_PICKS: [LootEntry; 18] = [
  pick(ItemKind::EnderPearl, 10),
  pick(ItemKind::Diamond, 3),
  pick(ItemKind::IronIngot, 10),
  pick(ItemKind::GoldIngot, 5),
  pick(ItemKind::Redstone, 5),
  pick(ItemKind::Food(FoodKind::Bread), 15),
  pick(ItemKind::Food(FoodKind::Apple), 15),
  pick(ItemKind::Food(FoodKind::GoldenApple), 1),
  pick(ItemKind::Leather, 1),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron), 5),
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 5),
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron), 5),
  pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Iron), 5),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 5),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 5),
  pick(
    ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
    5,
  ),
  pick(
    ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
    5,
  ),
  pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 5),
];

/// The corridor's trim roll: nothing (9) alone (R355). The Eye Armor Trim
/// is a gap, so this pool gives no stack, as in R353.
const STRONGHOLD_CORRIDOR_TRIM_ROLL: [LootEntry; 1] =
  [LootEntry::nothing(9)];

/// The Stronghold crossing chest: 1 to 4 picks [L1348] (R355). The spec
/// gives no weights, so each option takes 1 (APPROX). The Enchanted Book is
/// a gap, so it is dropped.
pub const STRONGHOLD_CROSSING_CHEST: LootTable = LootTable {
  pools: &STRONGHOLD_CROSSING_POOLS,
  guaranteed: &[],
};

/// The crossing's one pool, of 1 to 4 picks (R355).
const STRONGHOLD_CROSSING_POOLS: [LootPool; 1] = [LootPool {
  picks: (1, 4),
  entries: &STRONGHOLD_CROSSING_PICKS,
}];

/// The crossing's picks: an Iron Ingot, a Gold Ingot, Redstone, Coal,
/// Bread, Apple and an Iron Pickaxe, at 1 each (APPROX, R355).
const STRONGHOLD_CROSSING_PICKS: [LootEntry; 7] = [
  pick(ItemKind::IronIngot, 1),
  pick(ItemKind::GoldIngot, 1),
  pick(ItemKind::Redstone, 1),
  pick(ItemKind::Coal, 1),
  pick(ItemKind::Food(FoodKind::Bread), 1),
  pick(ItemKind::Food(FoodKind::Apple), 1),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron), 1),
];

/// The Stronghold library chest: 2 to 10 picks [L1348] (R355). The Book
/// (20, 1 to 3) and the Paper (20, 2 to 7) are kept. The Map, the Compass,
/// the Enchanted Book (level 30) and the Eye Armor Trim are gaps, so they
/// are dropped.
pub const STRONGHOLD_LIBRARY_CHEST: LootTable = LootTable {
  pools: &STRONGHOLD_LIBRARY_POOLS,
  guaranteed: &[],
};

/// The library's one pool, of 2 to 10 picks (R355).
const STRONGHOLD_LIBRARY_POOLS: [LootPool; 1] = [LootPool {
  picks: (2, 10),
  entries: &STRONGHOLD_LIBRARY_PICKS,
}];

/// The library's picks: the Book (20, 1 to 3) and the Paper (20, 2 to 7)
/// [L1348] (R355).
const STRONGHOLD_LIBRARY_PICKS: [LootEntry; 2] = [
  LootEntry {
    item: Some(ItemKind::Book),
    weight: 20,
    min: 1,
    max: 3,
  },
  LootEntry {
    item: Some(ItemKind::Paper),
    weight: 20,
    min: 2,
    max: 7,
  },
];

/// The Ruined Portal chest: a pool of 4 to 8 picks, then a pool of one roll
/// of nothing or a Lodestone [L1402] (R356). The spec gives each pick its
/// own weight. Dropped as gaps, since the game lacks them: the Fire Charge,
/// the enchanted gold tools and armour (no enchantments), the Golden Horse
/// Armor, the Light Weighted Pressure Plate, the Clock and the Bell.
pub const RUINED_PORTAL_CHEST: LootTable = LootTable {
  pools: &RUINED_PORTAL_POOLS,
  guaranteed: &[],
};

/// The Ruined Portal's pools, in the spec's order (R356).
const RUINED_PORTAL_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (4, 8),
    entries: &RUINED_PORTAL_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &RUINED_PORTAL_LODESTONE,
  },
];

/// The Ruined Portal's picks, each with its weight [L1402] (R356). Obsidian
/// counts 1 to 2, Flint 1 to 4, Iron Nugget 9 to 18 and Gold Nugget 4 to 24.
const RUINED_PORTAL_PICKS: [LootEntry; 11] = [
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::Obsidian)),
    weight: 40,
    min: 1,
    max: 2,
  },
  LootEntry {
    item: Some(ItemKind::Flint),
    weight: 40,
    min: 1,
    max: 4,
  },
  LootEntry {
    item: Some(ItemKind::IronNugget),
    weight: 40,
    min: 9,
    max: 18,
  },
  pick(ItemKind::FlintAndSteel, 40),
  pick(ItemKind::Food(FoodKind::GoldenApple), 15),
  LootEntry {
    item: Some(ItemKind::GoldNugget),
    weight: 15,
    min: 4,
    max: 24,
  },
  pick(ItemKind::GlisteringMelonSlice, 5),
  pick(ItemKind::Food(FoodKind::GoldenCarrot), 5),
  pick(ItemKind::GoldIngot, 5),
  pick(ItemKind::Food(FoodKind::EnchantedGoldenApple), 1),
  pick(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Gold)), 1),
];

/// The Ruined Portal's last pool: a roll of nothing (1) or a Lodestone
/// (2, one or two) [L1402] (R356).
const RUINED_PORTAL_LODESTONE: [LootEntry; 2] = [
  LootEntry::nothing(1),
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::Lodestone)),
    weight: 2,
    min: 1,
    max: 2,
  },
];

/// The Nether Fortress chest, from spec 8.2: pool A gives 2 to 4 picks by
/// weight out of 78, then pool B gives one draw, nothing (14) or the
/// template (1). Each substitute for an item the game lacks is named at
/// its row and labelled APPROX (spec 8.2 lets the game use its own items).
pub const NETHER_BRIDGE_CHEST: LootTable = LootTable {
  pools: &NETHER_BRIDGE_POOLS,
  guaranteed: &[],
};

/// The Nether Fortress pools (spec 8.2): pool A, the picks, then pool B,
/// the template roll.
const NETHER_BRIDGE_POOLS: [LootPool; 2] = [
  LootPool {
    picks: (2, 4),
    entries: &NETHER_BRIDGE_PICKS,
  },
  LootPool {
    picks: (1, 1),
    entries: &NETHER_BRIDGE_TEMPLATE_ROLL,
  },
];

/// Pool A of spec 8.2, in the spec's row order. Every row has a count of
/// at least one, so each pick gives one stack. The Saddle keeps its row.
/// The four horse armours have no game item, so each takes the helmet of
/// its metal (APPROX). The weights sum to 78.
const NETHER_BRIDGE_PICKS: [LootEntry; 13] = [
  ranged(ItemKind::GoldIngot, 15, 1, 3),
  pick(ItemKind::Saddle, 10),
  // APPROX: substitute for Golden horse armor, a Golden Helmet.
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden), 8),
  ranged(ItemKind::NetherWart, 5, 3, 7),
  ranged(ItemKind::IronIngot, 5, 1, 5),
  ranged(ItemKind::Diamond, 5, 1, 3),
  pick(ItemKind::FlintAndSteel, 5),
  // APPROX: substitute for Copper horse armor, a Copper Helmet.
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Copper), 5),
  // APPROX: substitute for Iron horse armor, an Iron Helmet.
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 5),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold), 5),
  pick(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Golden), 5),
  // APPROX: substitute for Diamond horse armor, a Diamond Helmet.
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond), 3),
  ranged(ItemKind::Block(BlockKind::Obsidian), 2, 2, 4),
];

/// Pool B of spec 8.2: one draw, nothing (14) or the template (1), so the
/// template comes up 1 time in 15. APPROX: the Netherite Upgrade Smithing
/// Template stands in the row of the Rib Armor Trim smithing template,
/// which is an item since R566 but is in no loot table yet.
const NETHER_BRIDGE_TEMPLATE_ROLL: [LootEntry; 2] = [
  LootEntry::nothing(14),
  pick(ItemKind::NetheriteUpgradeSmithingTemplate, 1),
];

/// The Bastion Remnant chest of the housing layout, from the Other table:
/// one pick, then two picks, then 3 to 4 picks, then two rolls of nothing
/// [L1333] (R356). Dropped as gaps: the Crossbow, the Spectral Arrow, the
/// Music Disc Pigstep and the Enchanted Book, the Snout Armor Trim and the
/// Netherite Upgrade Template. The spec gives no weights in these lists, so
/// each pick takes weight 1 (APPROX). The Piglin Banner Pattern, which is
/// the Snout, came with R652.
pub const BASTION_OTHER_CHEST: LootTable = LootTable {
  pools: &BASTION_OTHER_POOLS,
  guaranteed: &[],
};

/// The Other table's pools, in the spec's order (R356).
const BASTION_OTHER_POOLS: [LootPool; 5] = [
  LootPool {
    picks: (1, 1),
    entries: &BASTION_OTHER_ONE,
  },
  LootPool {
    picks: (2, 2),
    entries: &BASTION_OTHER_GEAR,
  },
  LootPool {
    picks: (3, 4),
    entries: &BASTION_OTHER_STOCK,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_11,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_9,
  },
];

/// The Other table's single pick (R356): Diamond Pickaxe, Diamond Shovel,
/// Ancient Debris, Netherite Scrap, Golden Carrot, Golden Apple and the
/// Piglin Banner Pattern (R652).
const BASTION_OTHER_ONE: [LootEntry; 7] = [
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond), 1),
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Diamond), 1),
  pick(ItemKind::Block(BlockKind::AncientDebris), 1),
  pick(ItemKind::NetheriteScrap, 1),
  pick(ItemKind::Food(FoodKind::GoldenCarrot), 1),
  pick(ItemKind::Food(FoodKind::GoldenApple), 1),
  pick(ItemKind::BannerPattern(PatternItem::Snout), 1),
];

/// The Other table's two picks of iron and gold tools and armour, the
/// blocks of iron and gold, the ingots and Crying Obsidian (R356).
const BASTION_OTHER_GEAR: [LootEntry; 23] = [
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron), 1),
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 1),
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron), 1),
  pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Iron), 1),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 1),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Gold), 1),
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold), 1),
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Gold), 1),
  pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Gold), 1),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold), 1),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron), 1),
  pick(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron), 1),
  pick(ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron), 1),
  pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 1),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden), 1),
  pick(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Golden), 1),
  pick(ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Golden), 1),
  pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Golden), 1),
  pick(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Iron)), 1),
  pick(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Gold)), 1),
  pick(ItemKind::IronIngot, 1),
  pick(ItemKind::GoldIngot, 1),
  pick(ItemKind::Block(BlockKind::CryingObsidian), 1),
];

/// The Other table's three to four picks of stock (R356). The Chain is the
/// Iron Chain here, since the tree has no other chain of that name.
const BASTION_OTHER_STOCK: [LootEntry; 10] = [
  pick(ItemKind::Block(BlockKind::Rock(RockKind::GildedBlackstone)), 1),
  pick(ItemKind::Block(BlockKind::IronChain), 1),
  pick(ItemKind::MagmaCream, 1),
  pick(ItemKind::Block(BlockKind::BoneBlock), 1),
  pick(ItemKind::IronNugget, 1),
  pick(ItemKind::Block(BlockKind::Obsidian), 1),
  pick(ItemKind::GoldNugget, 1),
  pick(ItemKind::String, 1),
  pick(ItemKind::Arrow, 1),
  pick(ItemKind::Food(FoodKind::CookedPorkchop), 1),
];

/// The Bastion chest of the bridge layout, from the Bridge table: a
/// guaranteed Lodestone [L1334], then one or two picks, then two to four
/// picks, then the trim and upgrade rolls (R356). Dropped as gaps: the
/// Crossbow and the Spectral Arrow. The weights are not given, so each pick
/// takes weight 1 (APPROX).
pub const BASTION_BRIDGE_CHEST: LootTable = LootTable {
  pools: &BASTION_BRIDGE_POOLS,
  guaranteed: &[(ItemKind::Block(BlockKind::Lodestone), 1)],
};

/// The Bridge table's pools, in the spec's order (R356).
const BASTION_BRIDGE_POOLS: [LootPool; 4] = [
  LootPool {
    picks: (1, 2),
    entries: &BASTION_BRIDGE_PICKS,
  },
  LootPool {
    picks: (2, 4),
    entries: &BASTION_BRIDGE_STOCK,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_11,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_9,
  },
];

/// The Bridge table's one to two picks (R356): Gilded Blackstone, Crying
/// Obsidian, Gold Block, the Iron and Gold Ingots, the gold armour and the
/// Golden Axe.
const BASTION_BRIDGE_PICKS: [LootEntry; 10] = [
  pick(ItemKind::Block(BlockKind::Rock(RockKind::GildedBlackstone)), 1),
  pick(ItemKind::Block(BlockKind::CryingObsidian), 1),
  pick(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Gold)), 1),
  pick(ItemKind::IronIngot, 1),
  pick(ItemKind::GoldIngot, 1),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden), 1),
  pick(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Golden), 1),
  pick(ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Golden), 1),
  pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Golden), 1),
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold), 1),
];

/// The Bridge table's two to four picks of stock (R356).
const BASTION_BRIDGE_STOCK: [LootEntry; 5] = [
  pick(ItemKind::String, 1),
  pick(ItemKind::Leather, 1),
  pick(ItemKind::Arrow, 1),
  pick(ItemKind::IronNugget, 1),
  pick(ItemKind::GoldNugget, 1),
];

/// The Bastion chest of the hoglin stable, from the Hoglin stable table:
/// one pick, then three to four picks, then the trim and upgrade rolls
/// [L1335] (R356). The Saddle (12) is a gap, so it is dropped. The Ancient
/// Debris entry of weight 5 counts 2 [L1335], and the other entries count 1
/// unless the spec gives a range.
pub const BASTION_HOGLIN_STABLE_CHEST: LootTable = LootTable {
  pools: &BASTION_HOGLIN_POOLS,
  guaranteed: &[],
};

/// The Hoglin stable's pools, in the spec's order (R356).
const BASTION_HOGLIN_POOLS: [LootPool; 4] = [
  LootPool {
    picks: (1, 1),
    entries: &BASTION_HOGLIN_ONE,
  },
  LootPool {
    picks: (3, 4),
    entries: &BASTION_HOGLIN_STOCK,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_11,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_9,
  },
];

/// The Hoglin stable's one pick [L1335] (R356). Gold Block counts 2 to 4.
const BASTION_HOGLIN_ONE: [LootEntry; 8] = [
  pick(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Diamond), 15),
  pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond), 12),
  pick(ItemKind::NetheriteScrap, 8),
  pick(ItemKind::Block(BlockKind::AncientDebris), 12),
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::AncientDebris)),
    weight: 5,
    min: 2,
    max: 2,
  },
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Gold))),
    weight: 16,
    min: 2,
    max: 4,
  },
  pick(ItemKind::Food(FoodKind::GoldenCarrot), 10),
  pick(ItemKind::Food(FoodKind::GoldenApple), 10),
];

/// The Hoglin stable's three to four picks [L1335] (R356). Each takes
/// weight 1, since the spec gives no weights here (APPROX).
const BASTION_HOGLIN_STOCK: [LootEntry; 14] = [
  pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold), 1),
  pick(ItemKind::Block(BlockKind::CryingObsidian), 1),
  pick(ItemKind::Block(BlockKind::Glowstone), 1),
  pick(ItemKind::Block(BlockKind::Rock(RockKind::GildedBlackstone)), 1),
  pick(ItemKind::Block(BlockKind::SoulSand), 1),
  pick(ItemKind::Block(BlockKind::CrimsonNylium), 1),
  pick(ItemKind::GoldNugget, 1),
  pick(ItemKind::Leather, 1),
  pick(ItemKind::Arrow, 1),
  pick(ItemKind::String, 1),
  pick(ItemKind::Food(FoodKind::Porkchop), 1),
  pick(ItemKind::Food(FoodKind::CookedPorkchop), 1),
  pick(ItemKind::Block(BlockKind::CrimsonFungus), 1),
  pick(ItemKind::Block(BlockKind::CrimsonRoots), 1),
];

/// The Bastion chest of the treasure room, from the Treasure table: three
/// picks, then three to four picks, then a roll of nothing [L1336] (R356).
/// The Netherite Upgrade Template and the Snout Armor Trim are gaps, and
/// the Spectral Arrow and the Enchanted Diamond gear are dropped. The
/// diamond weapons and armour without enchantments take weight 5, the lower
/// of the spec's two weights (APPROX).
pub const BASTION_TREASURE_CHEST: LootTable = LootTable {
  pools: &BASTION_TREASURE_POOLS,
  guaranteed: &[],
};

/// The Treasure table's pools, in the spec's order (R356).
const BASTION_TREASURE_POOLS: [LootPool; 3] = [
  LootPool {
    picks: (3, 3),
    entries: &BASTION_TREASURE_ONE,
  },
  LootPool {
    picks: (3, 4),
    entries: &BASTION_TREASURE_STOCK,
  },
  LootPool {
    picks: (1, 1),
    entries: &BASTION_NOTHING_11,
  },
];

/// The Treasure table's three picks [L1336] (R356). Ancient Debris counts 1
/// at weight 10 and 2 at weight 4, and Diamond counts 2 to 6.
const BASTION_TREASURE_ONE: [LootEntry; 11] = [
  pick(ItemKind::NetheriteIngot, 15),
  pick(ItemKind::Block(BlockKind::AncientDebris), 10),
  LootEntry {
    item: Some(ItemKind::Block(BlockKind::AncientDebris)),
    weight: 4,
    min: 2,
    max: 2,
  },
  pick(ItemKind::NetheriteScrap, 8),
  pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond), 5),
  pick(ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond), 5),
  pick(ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond), 5),
  pick(ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Diamond), 5),
  pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond), 5),
  LootEntry {
    item: Some(ItemKind::Diamond),
    weight: 5,
    min: 2,
    max: 6,
  },
  pick(ItemKind::Food(FoodKind::EnchantedGoldenApple), 2),
];

/// The Treasure table's three to four picks [L1336] (R356). Each takes
/// weight 1, since the spec gives no weights here (APPROX).
const BASTION_TREASURE_STOCK: [LootEntry; 8] = [
  pick(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Gold)), 1),
  pick(ItemKind::Block(BlockKind::MineralBlock(MineralKind::Iron)), 1),
  pick(ItemKind::IronIngot, 1),
  pick(ItemKind::GoldIngot, 1),
  pick(ItemKind::Block(BlockKind::CryingObsidian), 1),
  pick(ItemKind::NetherQuartz, 1),
  pick(ItemKind::Block(BlockKind::Rock(RockKind::GildedBlackstone)), 1),
  pick(ItemKind::MagmaCream, 1),
];

/// The trim roll of the Other and Bridge tables: nothing (11) only, since
/// the Snout Armor Trim (1) is a gap (R356).
const BASTION_NOTHING_11: [LootEntry; 1] = [LootEntry::nothing(11)];

/// The upgrade roll of the Other and Bridge tables: nothing (9) only, since
/// the Netherite Upgrade Template (1) is a gap (R356).
const BASTION_NOTHING_9: [LootEntry; 1] = [LootEntry::nothing(9)];

/// The Pillager Outpost tower chest: 2 to 3 picks of crops, 1 to 3 Dark
/// Oak Logs, and 2 to 3 picks of stock [L1200] (R358). The Crossbow, the
/// Goat Horn and the trim roll are gaps, so their pools are dropped. The
/// Bottle o' Enchanting (weight 7), Tripwire Hook and Enchanted Book are
/// gaps too, so the stock picks only String, Arrow and Iron Ingot.
pub const PILLAGER_OUTPOST_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (2, 3),
      entries: &[
        ranged(ItemKind::Wheat, 7, 3, 5),
        ranged(ItemKind::Food(FoodKind::Potato), 5, 2, 5),
        ranged(ItemKind::Food(FoodKind::Carrot), 5, 3, 5),
      ],
    },
    LootPool {
      picks: (1, 3),
      entries: &[ranged(
        ItemKind::Block(BlockKind::Log(WoodType::DarkOak)),
        1,
        2,
        3,
      )],
    },
    LootPool {
      picks: (2, 3),
      entries: &[
        pick(ItemKind::String, 1),
        pick(ItemKind::Arrow, 1),
        pick(ItemKind::IronIngot, 1),
      ],
    },
  ],
  guaranteed: &[],
};

/// The Abandoned Camp's common chest: 4 to 6 picks of supplies, then 2
/// picks of gear [L1212] (R358). The Map, Compass, Fishing Rod, Lead,
/// Bundle, Saddle, Copper Spear and Spyglass are gaps, and the locator map
/// pick is dropped with them. The weights are equal (L1212), so each listed
/// item weighs 1 (APPROX: the spec gives no weight).
pub const ABANDONED_CAMP_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (4, 6),
      entries: &[
        ranged(ItemKind::Arrow, 1, 4, 4),
        ranged(ItemKind::Bone, 1, 2, 4),
        pick(ItemKind::Block(BlockKind::Cobweb), 1),
        ranged(ItemKind::Gunpowder, 1, 2, 4),
        pick(ItemKind::FlintAndSteel, 1),
        ranged(ItemKind::GlassBottle, 1, 1, 4),
        ranged(ItemKind::Leather, 1, 1, 4),
        ranged(ItemKind::RabbitHide, 1, 1, 4),
        ranged(
          ItemKind::Block(BlockKind::DyedCandle(DyeColor::White)),
          1,
          1,
          3,
        ),
      ],
    },
    LootPool {
      picks: (2, 2),
      entries: &[
        pick(ItemKind::Bow, 1),
        pick(ItemKind::Bucket, 1),
        pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Copper), 1),
        pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Copper), 1),
        pick(
          ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Copper),
          1,
        ),
        pick(
          ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Copper),
          1,
        ),
        pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Copper), 1),
        pick(ItemKind::Shears, 1),
      ],
    },
  ],
  guaranteed: &[],
};

/// The Abandoned Camp's barrel, of the barrel camps and of each tent: 4 to
/// 8 picks of supplies, then one pick of a Wooden Axe [L1214] (R358). The
/// Bundle, Straw Bed, White Cushion and Fishing Rod are gaps, so the last
/// pick is always the Wooden Axe.
pub const ABANDONED_CAMP_BARREL: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (4, 8),
      entries: &[
        ranged(ItemKind::Arrow, 1, 1, 3),
        pick(ItemKind::Bone, 1),
        pick(ItemKind::Bowl, 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Coal, 1),
        pick(ItemKind::Block(BlockKind::Cobweb), 1),
        pick(ItemKind::GlassBottle, 1),
        pick(ItemKind::Leather, 1),
        pick(ItemKind::RabbitHide, 1),
        pick(ItemKind::String, 1),
        pick(ItemKind::Wheat, 1),
        pick(ItemKind::Block(BlockKind::DyedCandle(DyeColor::White)), 1),
      ],
    },
    LootPool {
      picks: (1, 1),
      entries: &[pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood), 1)],
    },
  ],
  guaranteed: &[],
};

/// The Abandoned Camp's hidden copper chest of the special camps: 2 picks
/// of Diamond, 4 to 6 picks of metal, and 0 to 1 pick of iron gear
/// [L1213] (R358). The four potions, the treasure map and the Iron Spear
/// are gaps, so the first pool is Diamond alone.
pub const ABANDONED_CAMP_SECRET_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (2, 2),
      entries: &[pick(ItemKind::Diamond, 1)],
    },
    LootPool {
      picks: (4, 6),
      entries: &[
        ranged(ItemKind::CopperIngot, 1, 1, 2),
        ranged(ItemKind::GoldIngot, 1, 1, 2),
        pick(ItemKind::IronIngot, 1),
      ],
    },
    LootPool {
      picks: (0, 1),
      entries: &[
        pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 1),
        pick(ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron), 1),
        pick(
          ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
          1,
        ),
      ],
    },
  ],
  guaranteed: &[],
};

/// The Trial Chamber entrance chest: 2 to 3 picks [L1247] (R358). The Trial
/// Key is a gap, so its weight of 1 leaves the other four picks.
pub const TRIAL_CHAMBER_ENTRANCE_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (2, 3),
    entries: &[
      pick(ItemKind::Stick, 5),
      pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood), 10),
      ranged(ItemKind::Honeycomb, 10, 2, 8),
      ranged(ItemKind::Arrow, 10, 5, 10),
    ],
  }],
  guaranteed: &[],
};

/// The Trial Chamber supply chest: 3 to 5 picks [L1248] (R358). The tipped
/// arrows, the four potions and the damaged Stone Pickaxe are gaps. Arrow
/// has weight 2 (L1248), and the other picks weigh 1 (APPROX).
pub const TRIAL_CHAMBER_SUPPLY_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (3, 5),
    entries: &[
      pick(ItemKind::Arrow, 2),
      pick(ItemKind::Food(FoodKind::BakedPotato), 1),
      pick(ItemKind::Food(FoodKind::GlowBerries), 1),
      pick(ItemKind::Block(BlockKind::Planks(WoodType::Acacia)), 1),
      pick(ItemKind::Block(BlockKind::MossBlock), 1),
      pick(ItemKind::BoneMeal, 1),
      pick(ItemKind::Block(BlockKind::Rock(RockKind::Tuff)), 1),
      pick(ItemKind::Block(BlockKind::Torch), 1),
      pick(ItemKind::MilkBucket, 1),
    ],
  }],
  guaranteed: &[],
};

/// The Trial Chamber corridor chest: 1 to 3 picks [L1249] (R358). The
/// Iron Axe is plain (its enchantment is a gap). The Bamboo Hanging Sign
/// is listed (R374), at weight 1 like the other picks.
pub const TRIAL_CHAMBER_CORRIDOR_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 3),
    entries: &[
      pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron), 1),
      pick(ItemKind::Honeycomb, 1),
      pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone), 1),
      pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Stone), 1),
      ranged(ItemKind::EnderPearl, 1, 1, 2),
      pick(
        ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Bamboo)),
        1,
      ),
      pick(ItemKind::Block(BlockKind::Planks(WoodType::Bamboo)), 1),
      pick(ItemKind::Block(BlockKind::Scaffolding), 1),
      pick(ItemKind::Block(BlockKind::Torch), 1),
      pick(ItemKind::Block(BlockKind::Rock(RockKind::Tuff)), 1),
    ],
  }],
  guaranteed: &[],
};

/// The Trial Chamber intersection chest: 1 to 3 picks [L1250] (R358). The
/// damaged Diamond Pickaxe is a gap.
pub const TRIAL_CHAMBER_INTERSECTION_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 3),
    entries: &[
      pick(
        ItemKind::Block(BlockKind::MineralBlock(MineralKind::Diamond)),
        1,
      ),
      pick(
        ItemKind::Block(BlockKind::MineralBlock(MineralKind::Emerald)),
        1,
      ),
      pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond), 1),
      pick(ItemKind::Diamond, 1),
      pick(ItemKind::Block(BlockKind::Cake), 1),
      ranged(ItemKind::AmethystShard, 1, 8, 20),
      pick(
        ItemKind::Block(BlockKind::MineralBlock(MineralKind::Iron)),
        1,
      ),
    ],
  }],
  guaranteed: &[],
};

/// The Trial Chamber intersection barrel: 1 to 3 picks [L1251] (R358). The
/// Compass is a gap.
pub const TRIAL_CHAMBER_INTERSECTION_BARREL: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 3),
    entries: &[
      pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond), 1),
      pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond), 1),
      pick(ItemKind::Diamond, 1),
      pick(ItemKind::Bucket, 1),
      pick(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold), 1),
      pick(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Gold), 1),
      pick(ItemKind::Block(BlockKind::Planks(WoodType::Bamboo)), 1),
      pick(ItemKind::Food(FoodKind::BakedPotato), 1),
    ],
  }],
  guaranteed: &[],
};

/// The Trial Chamber corridor dispenser: 1 pick of Arrow, 4 to 8 [L1252]
/// (R359). The spec gives the entry as one pick with a count range, so the
/// lone entry's weight is not read (APPROX).
pub const TRIAL_CHAMBER_CORRIDOR_DISPENSER: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 1),
    entries: &[LootEntry {
      item: Some(ItemKind::Arrow),
      weight: 1,
      min: 4,
      max: 8,
    }],
  }],
  guaranteed: &[],
};

/// The Trial Chamber chamber dispenser: 1 pick of Water Bucket (4), Arrow
/// (4), Snowball (6) or Egg (2) [L1253] (R359). The Fire Charge (6) and the
/// splash and lingering potions are gaps, so they are dropped. The spec
/// names no count for these picks, so each gives one (APPROX).
pub const TRIAL_CHAMBER_CHAMBER_DISPENSER: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 1),
    entries: &[
      pick(ItemKind::WaterBucket, 4),
      pick(ItemKind::Arrow, 4),
      pick(ItemKind::Snowball, 6),
      pick(ItemKind::Egg, 2),
    ],
  }],
  guaranteed: &[],
};

/// The Ancient City's main chest: 5 to 10 picks by weight [L1223] (R358).
/// Each listed item weighs 1 unless the spec gives a weight (APPROX). The
/// discs, Compass, Lead, Diamond Horse Armor, Enchanted Books, potions and
/// the Bottle o' Enchanting are gaps, and the enchantments are gaps too.
pub const ANCIENT_CITY_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (5, 10),
    entries: &[
      ranged(ItemKind::Food(FoodKind::EnchantedGoldenApple), 1, 1, 2),
      ranged(ItemKind::Block(BlockKind::SculkCatalyst), 1, 1, 2),
      pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond), 1),
      pick(ItemKind::Leather, 1),
      pick(
        ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Diamond),
        1,
      ),
      ranged(ItemKind::Block(BlockKind::Sculk), 1, 4, 10),
      ranged(ItemKind::Block(BlockKind::SculkSensor), 1, 1, 3),
      ranged(ItemKind::Block(BlockKind::Candle), 1, 1, 4),
      ranged(ItemKind::AmethystShard, 1, 1, 15),
      ranged(ItemKind::Food(FoodKind::GlowBerries), 1, 1, 15),
      pick(
        ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
        1,
      ),
      ranged(ItemKind::EchoShard, 1, 1, 3),
      ranged(ItemKind::DiscFragment, 1, 1, 3),
      ranged(ItemKind::Book, 1, 3, 10),
      ranged(ItemKind::Bone, 1, 1, 15),
      ranged(ItemKind::Block(BlockKind::SoulTorch), 1, 1, 15),
      ranged(ItemKind::Coal, 1, 6, 15),
    ],
  }],
  guaranteed: &[],
};

/// The Ancient City's ice box chest: 4 to 10 picks by weight [L1223]
/// (R358). A stew has a chance of 1 in 9 in each draw, and a hit gives 2
/// to 6 of them, each a stack of its own (suspicious stew document, 6.4;
/// R596). They get their effects from `StewDraw::ICE_BOX`.
pub const ANCIENT_CITY_ICE_BOX_CHEST: LootTable = LootTable {
  pools: &[LootPool {
    picks: (4, 10),
    entries: &[
      ranged(ItemKind::Food(FoodKind::SuspiciousStew), 1, 2, 6),
      ranged(ItemKind::Food(FoodKind::GoldenCarrot), 1, 1, 10),
      ranged(ItemKind::Food(FoodKind::BakedPotato), 1, 1, 10),
      ranged(ItemKind::Block(BlockKind::PackedIce), 2, 2, 6),
      ranged(ItemKind::Snowball, 4, 2, 6),
    ],
  }],
  guaranteed: &[],
};

/// The suspicious sand of a desert well: a single draw, one stew in 1 case
/// of 8, which is 12.5% (suspicious stew document, 6.4; R596). The stew
/// gets its effect from `StewDraw::SHIPWRECK`.
///
/// Nothing rolls it yet: no desert well is generated (L878), and there is
/// no Brush to dig the sand with (L1609, L2453). APPROX: no document says
/// what else lies in the sand, so the other 7 cases give nothing.
pub const DESERT_WELL_SAND: LootTable = LootTable {
  pools: &[LootPool {
    picks: (1, 1),
    entries: &[
      pick(ItemKind::Food(FoodKind::SuspiciousStew), 1),
      LootEntry::nothing(7),
    ],
  }],
  guaranteed: &[],
};

/// The Woodland Mansion chest: three pools [L1407] (R358). The Lead, the
/// two discs, the Enchanted Book and the Vex Armor Trim are gaps. Resin
/// Clump has weight 50 (L1407), and the other picks weigh 1 (APPROX).
pub const WOODLAND_MANSION_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (1, 3),
      entries: &[
        pick(ItemKind::Food(FoodKind::GoldenApple), 15),
        pick(ItemKind::Food(FoodKind::EnchantedGoldenApple), 2),
        pick(
          ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Chainmail),
          10,
        ),
        pick(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond), 15),
        pick(
          ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond),
          5,
        ),
      ],
    },
    LootPool {
      picks: (1, 4),
      entries: &[
        pick(ItemKind::IronIngot, 1),
        pick(ItemKind::GoldIngot, 1),
        pick(ItemKind::Food(FoodKind::Bread), 1),
        pick(ItemKind::Wheat, 1),
        pick(ItemKind::Bucket, 1),
        pick(ItemKind::Redstone, 1),
        pick(ItemKind::Coal, 1),
        pick(ItemKind::Seeds(SeedKind::Wheat), 1),
        ranged(ItemKind::Block(BlockKind::ResinClump), 50, 2, 4),
      ],
    },
    LootPool {
      picks: (3, 3),
      entries: &[
        pick(ItemKind::Bone, 1),
        pick(ItemKind::Gunpowder, 1),
        pick(ItemKind::Food(FoodKind::RottenFlesh), 1),
        pick(ItemKind::String, 1),
      ],
    },
  ],
  guaranteed: &[],
};

/// The monster room chest: one pick of the prizes, 2 to 4 picks of the
/// stock, then 2 or 3 picks of what the creatures of the room leave
/// (R578).
///
/// APPROX, the whole table: the spec gives the room "chests" [L884] and
/// names no items for them, so the items, the weights and the counts are
/// our own. A room is far more common than a mineshaft or a pyramid and
/// has two chests, so one chest holds fewer golden apples and diamonds on
/// average than a chest of either. The last two pools have no nothing
/// option, so a chest holds at least four stacks, and at most eight.
pub const MONSTER_ROOM_CHEST: LootTable = LootTable {
  pools: &[
    LootPool {
      picks: (1, 1),
      entries: &[
        pick(ItemKind::Food(FoodKind::GoldenApple), 8),
        pick(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 10),
        pick(ItemKind::Bow, 10),
        ranged(ItemKind::Diamond, 2, 1, 2),
        LootEntry::nothing(30),
      ],
    },
    LootPool {
      picks: (2, 4),
      entries: &[
        ranged(ItemKind::IronIngot, 8, 1, 3),
        pick(ItemKind::GoldIngot, 4),
        ranged(ItemKind::Coal, 12, 1, 4),
        ranged(ItemKind::Redstone, 6, 1, 4),
        ranged(ItemKind::Food(FoodKind::Bread), 10, 1, 2),
        ranged(ItemKind::Block(BlockKind::Torch), 10, 2, 6),
        ranged(ItemKind::Arrow, 10, 2, 8),
      ],
    },
    LootPool {
      picks: (2, 3),
      entries: &[
        ranged(ItemKind::Food(FoodKind::RottenFlesh), 10, 1, 4),
        ranged(ItemKind::Bone, 10, 1, 4),
        ranged(ItemKind::String, 10, 1, 4),
        ranged(ItemKind::Gunpowder, 10, 1, 4),
      ],
    },
  ],
  guaranteed: &[],
};

/// A pick of `item` with weight `weight` and a count from `min` to `max`,
/// both included (R358).
const fn ranged(item: ItemKind, weight: u32, min: u8, max: u8) -> LootEntry {
  LootEntry {
    item: Some(item),
    weight,
    min,
    max,
  }
}

/// One pick of `item` with weight `weight`, giving one item (R354).
const fn pick(item: ItemKind, weight: u32) -> LootEntry {
  LootEntry {
    item: Some(item),
    weight,
    min: 1,
    max: 1,
  }
}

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
  use haiku_content::Content;
  use haiku_core::Rng;

  use super::*;
  use crate::item_stack::ItemStack;

  /// The igloo roll as it was before pools (R191): the picks, each by
  /// weight with its count, then the Golden Apple. It is the oracle that
  /// the pooled table must match for every seed (R350).
  fn igloo_roll_before_pools(rng: &mut Rng, c: &Content) -> Vec<ItemStack> {
    let total: u32 = IGLOO_PICKS.iter().map(|e| e.weight).sum();
    let picks = rng.range_i32(2, 8);
    let mut out = Vec::new();
    for _ in 0..picks {
      let mut mark = rng.below(total);
      let mut chosen = None;
      for entry in &IGLOO_PICKS {
        if mark < entry.weight {
          chosen = Some(entry);
          break;
        }
        mark -= entry.weight;
      }
      let entry = chosen.expect("the marks cover the total weight");
      let count = rng.range_i32(i32::from(entry.min), i32::from(entry.max));
      let count = u8::try_from(count).expect("a count fits a byte");
      let item = entry.item.expect("the igloo has no nothing entry");
      out.push(ItemStack::of(item, count, c));
    }
    out.push(ItemStack::of(ItemKind::Food(FoodKind::GoldenApple), 1, c));
    out
  }

  #[test]
  fn the_igloo_chest_holds_a_golden_apple_and_only_listed_items() {
    let c = Content::get();
    let golden = ItemKind::Food(FoodKind::GoldenApple);
    let listed: Vec<ItemKind> = IGLOO_PICKS
      .iter()
      .filter_map(|e| e.item)
      .chain([golden])
      .collect();
    for seed in 0..200_u64 {
      let stacks = IGLOO_CHEST.roll(&mut Rng::new(seed), c);
      assert!(
        stacks.iter().any(|s| s.def(c).kind == golden),
        "seed {seed} has no golden apple"
      );
      for stack in &stacks {
        assert!(
          listed.contains(&stack.def(c).kind),
          "seed {seed} has an unlisted item"
        );
      }
    }
  }

  #[test]
  fn r350_the_igloo_chest_gives_the_same_loot_as_before_the_pools() {
    let c = Content::get();
    for seed in 0..300_u64 {
      let pooled = IGLOO_CHEST.roll(&mut Rng::new(seed), c);
      let before = igloo_roll_before_pools(&mut Rng::new(seed), c);
      assert_eq!(pooled, before, "seed {seed}");
    }
  }

  #[test]
  fn r352_the_buried_treasure_chest_holds_one_heart_of_the_sea() {
    let c = Content::get();
    for seed in 0..200_u64 {
      let stacks = BURIED_TREASURE_CHEST.roll(&mut Rng::new(seed), c);
      let hearts = stacks
        .iter()
        .filter(|s| s.def(c).kind == ItemKind::HeartOfTheSea)
        .count();
      assert_eq!(hearts, 1, "seed {seed}");
    }
  }

  #[test]
  fn r352_the_buried_treasure_chest_holds_only_listed_items() {
    let c = Content::get();
    let mut listed: Vec<ItemKind> = BURIED_TREASURE_CHEST
      .guaranteed
      .iter()
      .map(|&(item, _)| item)
      .collect();
    for pool in BURIED_TREASURE_CHEST.pools {
      listed.extend(pool.entries.iter().filter_map(|e| e.item));
    }
    for seed in 0..300_u64 {
      for stack in BURIED_TREASURE_CHEST.roll(&mut Rng::new(seed), c) {
        assert!(
          listed.contains(&stack.def(c).kind),
          "seed {seed} has an unlisted item"
        );
      }
    }
  }

  #[test]
  fn r352_buried_treasure_emeralds_come_in_four_to_eight() {
    let c = Content::get();
    let mut seen = 0_u32;
    for seed in 0..300_u64 {
      for stack in BURIED_TREASURE_CHEST.roll(&mut Rng::new(seed), c) {
        if stack.def(c).kind == ItemKind::Emerald {
          seen += 1;
          assert!(
            (4..=8).contains(&stack.count),
            "seed {seed} gave {} emeralds",
            stack.count
          );
        }
      }
    }
    assert!(seen > 0, "no emerald in 300 buried treasure chests");
  }

  /// Every item a table can give, its guarantees included.
  fn listed_items(table: &LootTable) -> Vec<ItemKind> {
    let mut listed: Vec<ItemKind> =
      table.guaranteed.iter().map(|&(item, _)| item).collect();
    for pool in table.pools {
      listed.extend(pool.entries.iter().filter_map(|e| e.item));
    }
    listed
  }

  /// The weight of the nothing option of a pool, or `None` when the pool
  /// has none (R353).
  fn nothing_weight(pool: &LootPool) -> Option<u32> {
    let nothing = pool.entries.iter().find(|e| e.item.is_none());
    nothing.map(|e| e.weight)
  }

  #[test]
  fn r353_the_desert_pyramid_chest_holds_only_listed_items() {
    let c = Content::get();
    let listed = listed_items(&DESERT_PYRAMID_CHEST);
    for seed in 0..300_u64 {
      for stack in DESERT_PYRAMID_CHEST.roll(&mut Rng::new(seed), c) {
        assert!(
          listed.contains(&stack.def(c).kind),
          "seed {seed} has an unlisted item"
        );
      }
    }
  }

  #[test]
  fn r353_the_desert_pyramid_chest_has_four_to_eight_stacks() {
    // The first pool gives 0 to 4 stacks, since its nothing option gives
    // none. The second gives exactly 4, and the third gives none.
    let c = Content::get();
    for seed in 0..300_u64 {
      let stacks = DESERT_PYRAMID_CHEST.roll(&mut Rng::new(seed), c);
      let n = stacks.len();
      assert!((4..=8).contains(&n), "seed {seed} gave {n} stacks");
    }
  }

  #[test]
  fn r353_desert_pyramid_sand_comes_in_stacks_of_one_to_eight() {
    let c = Content::get();
    let mut seen = 0_u32;
    for seed in 0..300_u64 {
      for stack in DESERT_PYRAMID_CHEST.roll(&mut Rng::new(seed), c) {
        if stack.def(c).kind == ItemKind::Block(BlockKind::Sand) {
          seen += 1;
          assert!((1..=8).contains(&stack.count), "seed {seed}");
        }
      }
    }
    assert!(seen > 0, "no sand in 300 desert pyramid chests");
  }

  #[test]
  fn r353_the_desert_pyramid_pools_have_the_spec_pick_counts() {
    let picks: Vec<(u8, u8)> =
      DESERT_PYRAMID_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(picks, [(2, 4), (4, 4), (1, 1)], "the pools of L1363");
  }

  #[test]
  fn r353_the_desert_pyramid_nothing_weights_are_the_spec_ones() {
    let weights: Vec<Option<u32>> = DESERT_PYRAMID_CHEST
      .pools
      .iter()
      .map(nothing_weight)
      .collect();
    assert_eq!(weights, [Some(15), None, Some(6)], "L1363");
  }

  #[test]
  fn r353_the_jungle_temple_chest_holds_only_listed_items() {
    let c = Content::get();
    let listed = listed_items(&JUNGLE_TEMPLE_CHEST);
    for seed in 0..300_u64 {
      for stack in JUNGLE_TEMPLE_CHEST.roll(&mut Rng::new(seed), c) {
        assert!(
          listed.contains(&stack.def(c).kind),
          "seed {seed} has an unlisted item"
        );
      }
    }
  }

  #[test]
  fn r353_the_jungle_temple_chest_gives_two_to_six_stacks() {
    // The first pool gives exactly its picks, since it has no nothing
    // option, and the second gives none.
    let c = Content::get();
    for seed in 0..300_u64 {
      let stacks = JUNGLE_TEMPLE_CHEST.roll(&mut Rng::new(seed), c);
      let n = stacks.len();
      assert!((2..=6).contains(&n), "seed {seed} gave {n} stacks");
    }
  }

  #[test]
  fn r353_the_jungle_temple_pools_have_the_spec_pick_counts() {
    let picks: Vec<(u8, u8)> =
      JUNGLE_TEMPLE_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(picks, [(2, 6), (1, 1)], "the pools of L1366");
  }

  #[test]
  fn r353_the_jungle_temple_nothing_weight_is_the_spec_one() {
    let weights: Vec<Option<u32>> = JUNGLE_TEMPLE_CHEST
      .pools
      .iter()
      .map(nothing_weight)
      .collect();
    assert_eq!(weights, [None, Some(2)], "L1366");
  }

  /// Checks over 300 seeds that a roll of `table` gives only its listed
  /// items (R354).
  fn rolls_only_listed(table: &LootTable) {
    let c = Content::get();
    let listed = listed_items(table);
    for seed in 0..300_u64 {
      for stack in table.roll(&mut Rng::new(seed), c) {
        let kind = stack.def(c).kind;
        assert!(listed.contains(&kind), "seed {seed} has an unlisted item");
      }
    }
  }

  #[test]
  fn r354_the_shipwreck_supply_holds_only_listed_items() {
    rolls_only_listed(&SHIPWRECK_SUPPLY_CHEST);
  }

  #[test]
  fn r354_the_shipwreck_map_holds_only_listed_items() {
    rolls_only_listed(&SHIPWRECK_MAP_CHEST);
  }

  #[test]
  fn r354_the_shipwreck_treasure_holds_only_listed_items() {
    rolls_only_listed(&SHIPWRECK_TREASURE_CHEST);
  }

  #[test]
  fn r354_the_ocean_ruin_chests_hold_only_listed_items() {
    rolls_only_listed(&OCEAN_RUIN_SMALL_CHEST);
    rolls_only_listed(&OCEAN_RUIN_BIG_CHEST);
  }

  #[test]
  fn r354_the_shipwreck_pools_have_the_spec_pick_counts() {
    let supply: Vec<(u8, u8)> =
      SHIPWRECK_SUPPLY_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(supply, [(3, 10), (1, 1), (1, 1)], "the supply of L1380");
    let map: Vec<(u8, u8)> =
      SHIPWRECK_MAP_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(map, [(3, 3), (1, 1), (1, 1)], "the map of L1380");
    let treasure: Vec<(u8, u8)> =
      SHIPWRECK_TREASURE_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(treasure, [(3, 6), (2, 5), (1, 1), (1, 1)], "L1380");
  }

  #[test]
  fn r354_the_shipwreck_rolls_keep_their_nothing_weights() {
    let supply: Vec<Option<u32>> = SHIPWRECK_SUPPLY_CHEST
      .pools
      .iter()
      .map(nothing_weight)
      .collect();
    assert_eq!(supply, [None, Some(5), Some(148)], "the rolls of L1380");
    let map_trim = nothing_weight(&SHIPWRECK_MAP_CHEST.pools[1]);
    assert_eq!(map_trim, Some(5), "the map's trim roll");
    let nautilus = &SHIPWRECK_TREASURE_CHEST.pools[3];
    assert_eq!(nothing_weight(nautilus), Some(148), "the nautilus roll");
  }

  #[test]
  fn r354_the_ocean_ruin_pools_give_two_to_eight_picks_and_one_armour() {
    for table in [&OCEAN_RUIN_SMALL_CHEST, &OCEAN_RUIN_BIG_CHEST] {
      let picks: Vec<(u8, u8)> =
        table.pools.iter().map(|p| p.picks).collect();
      assert_eq!(picks, [(2, 8), (1, 1)], "L1383");
    }
  }

  #[test]
  fn r354_the_big_ruin_adds_a_golden_apple_to_the_small_list() {
    let golden = ItemKind::Food(FoodKind::GoldenApple);
    assert!(listed_items(&OCEAN_RUIN_BIG_CHEST).contains(&golden));
    assert!(!listed_items(&OCEAN_RUIN_SMALL_CHEST).contains(&golden));
  }

  /// The pick ranges of the pools of `table`, in order (R355).
  fn picks_of(table: &LootTable) -> Vec<(u8, u8)> {
    table.pools.iter().map(|p| p.picks).collect()
  }

  #[test]
  fn r355_the_mineshaft_chest_holds_only_listed_items() {
    rolls_only_listed(&MINESHAFT_CHEST);
  }

  #[test]
  fn r355_the_mineshaft_chest_gives_five_to_eight_stacks() {
    let c = Content::get();
    for seed in 0..300_u64 {
      let stacks = MINESHAFT_CHEST.roll(&mut Rng::new(seed), c).len();
      assert!((5..=8).contains(&stacks), "seed {seed} gives {stacks}");
    }
  }

  #[test]
  fn r359_the_mineshaft_third_pool_gives_three_rails_or_torches() {
    // R355 gave three torches, since the rails were absent. R359 adds the
    // rails as block items, so the third pool gives three of the rails and
    // the torch. No other pool of the table holds one of them.
    let c = Content::get();
    for seed in 0..100_u64 {
      let stacks = MINESHAFT_CHEST.roll(&mut Rng::new(seed), c);
      let track = stacks
        .iter()
        .filter(|s| {
          matches!(
            s.def(c).kind,
            ItemKind::Block(
              BlockKind::Rail
                | BlockKind::PoweredRail
                | BlockKind::DetectorRail
                | BlockKind::ActivatorRail
                | BlockKind::Torch
            )
          )
        })
        .count();
      assert_eq!(track, 3, "seed {seed}");
    }
  }

  #[test]
  fn r359_the_trial_corridor_dispenser_gives_one_arrow_stack() {
    let c = Content::get();
    for seed in 0..200_u64 {
      let stacks =
        TRIAL_CHAMBER_CORRIDOR_DISPENSER.roll(&mut Rng::new(seed), c);
      assert_eq!(stacks.len(), 1, "seed {seed}");
      assert_eq!(stacks[0].def(c).kind, ItemKind::Arrow, "seed {seed}");
      assert!((4..=8).contains(&stacks[0].count), "seed {seed}");
    }
  }

  #[test]
  fn r359_the_trial_chamber_dispenser_gives_one_listed_pick() {
    let c = Content::get();
    let listed = [
      ItemKind::WaterBucket,
      ItemKind::Arrow,
      ItemKind::Snowball,
      ItemKind::Egg,
    ];
    for seed in 0..200_u64 {
      let stacks =
        TRIAL_CHAMBER_CHAMBER_DISPENSER.roll(&mut Rng::new(seed), c);
      assert_eq!(stacks.len(), 1, "seed {seed}");
      let kind = stacks[0].def(c).kind;
      assert!(listed.contains(&kind), "seed {seed} rolled {kind:?}");
      assert_eq!(stacks[0].count, 1, "seed {seed}: one each (APPROX)");
    }
  }

  #[test]
  fn r355_the_mineshaft_pools_have_the_spec_pick_counts() {
    let picks: Vec<(u8, u8)> =
      MINESHAFT_CHEST.pools.iter().map(|p| p.picks).collect();
    assert_eq!(picks, [(1, 1), (2, 4), (3, 3)], "L1358");
    assert_eq!(nothing_weight(&MINESHAFT_CHEST.pools[0]), Some(5));
  }

  #[test]
  fn r355_the_stronghold_corridor_holds_only_listed_items() {
    rolls_only_listed(&STRONGHOLD_CORRIDOR_CHEST);
  }

  #[test]
  fn r355_the_stronghold_corridor_gives_two_or_three_stacks() {
    let c = Content::get();
    for seed in 0..300_u64 {
      let roll = STRONGHOLD_CORRIDOR_CHEST.roll(&mut Rng::new(seed), c);
      let stacks = roll.len();
      assert!((2..=3).contains(&stacks), "seed {seed} gives {stacks}");
    }
  }

  #[test]
  fn r355_the_stronghold_corridor_trim_roll_is_nothing_only() {
    let trim = &STRONGHOLD_CORRIDOR_CHEST.pools[1];
    assert_eq!(nothing_weight(trim), Some(9), "L1348");
    assert_eq!(trim.entries.len(), 1, "the trim is a gap");
    let picks = picks_of(&STRONGHOLD_CORRIDOR_CHEST);
    assert_eq!(picks, [(2, 3), (1, 1)], "L1348");
  }

  #[test]
  fn r355_the_stronghold_crossing_gives_one_to_four_listed_stacks() {
    rolls_only_listed(&STRONGHOLD_CROSSING_CHEST);
    let c = Content::get();
    for seed in 0..300_u64 {
      let roll = STRONGHOLD_CROSSING_CHEST.roll(&mut Rng::new(seed), c);
      let stacks = roll.len();
      assert!((1..=4).contains(&stacks), "seed {seed} gives {stacks}");
    }
  }

  #[test]
  fn r355_the_stronghold_library_holds_books_and_paper_only() {
    rolls_only_listed(&STRONGHOLD_LIBRARY_CHEST);
    let c = Content::get();
    let book = ItemKind::Book;
    let paper = ItemKind::Paper;
    for seed in 0..300_u64 {
      let roll = STRONGHOLD_LIBRARY_CHEST.roll(&mut Rng::new(seed), c);
      let stacks = roll.len();
      assert!((2..=10).contains(&stacks), "seed {seed} gives {stacks}");
      for stack in &roll {
        let kind = stack.def(c).kind;
        assert!(kind == book || kind == paper, "seed {seed} has {kind:?}");
      }
    }
  }

  #[test]
  fn r355_the_stronghold_pools_have_the_spec_pick_counts() {
    let crossing = picks_of(&STRONGHOLD_CROSSING_CHEST);
    assert_eq!(crossing, [(1, 4)], "L1348");
    let library = picks_of(&STRONGHOLD_LIBRARY_CHEST);
    assert_eq!(library, [(2, 10)], "L1348");
  }

  /// The lowest and highest stack counts `table` rolls for seeds 0 to 299
  /// (R356).
  fn stack_span(table: &LootTable) -> (usize, usize) {
    let c = Content::get();
    let counts: Vec<usize> = (0..300_u64)
      .map(|seed| table.roll(&mut Rng::new(seed), c).len())
      .collect();
    let low = counts.iter().copied().min().unwrap_or(0);
    let high = counts.iter().copied().max().unwrap_or(0);
    (low, high)
  }

  #[test]
  fn r356_the_ruined_portal_chest_holds_only_listed_items() {
    rolls_only_listed(&RUINED_PORTAL_CHEST);
  }

  #[test]
  fn r356_the_ruined_portal_chest_gives_four_to_nine_stacks() {
    let (low, high) = stack_span(&RUINED_PORTAL_CHEST);
    assert!(low >= 4 && high <= 9, "stacks {low} to {high}");
  }

  #[test]
  fn r356_the_ruined_portal_pools_have_the_spec_picks() {
    assert_eq!(picks_of(&RUINED_PORTAL_CHEST), [(4, 8), (1, 1)], "L1402");
    let lodestone = nothing_weight(&RUINED_PORTAL_CHEST.pools[1]);
    assert_eq!(lodestone, Some(1), "the nothing roll (1) of L1402");
  }

  #[test]
  fn r356_the_nether_bridge_chest_holds_only_listed_items() {
    rolls_only_listed(&NETHER_BRIDGE_CHEST);
  }

  #[test]
  fn nether_fortress_chest_gives_two_to_five_stacks() {
    // Pool A gives 2 to 4 stacks and pool B adds at most one template.
    let (low, high) = stack_span(&NETHER_BRIDGE_CHEST);
    assert!(low >= 2 && high <= 5, "stacks {low} to {high}");
    assert_eq!(picks_of(&NETHER_BRIDGE_CHEST), [(2, 4), (1, 1)], "spec 8.2");
    let nothing = nothing_weight(&NETHER_BRIDGE_CHEST.pools[1]);
    assert_eq!(nothing, Some(14), "the nothing draw (14) of spec 8.2");
  }

  /// The pool A rows of spec 8.2 as (weight, min, max), in spec order.
  const NETHER_SPEC_A_COUNTS: [(u32, u8, u8); 13] = [
    (15, 1, 3),
    (10, 1, 1),
    (8, 1, 1),
    (5, 3, 7),
    (5, 1, 5),
    (5, 1, 3),
    (5, 1, 1),
    (5, 1, 1),
    (5, 1, 1),
    (5, 1, 1),
    (5, 1, 1),
    (3, 1, 1),
    (2, 2, 4),
  ];

  #[test]
  fn nether_fortress_pool_a_has_thirteen_rows_of_weight_78() {
    assert_eq!(NETHER_BRIDGE_PICKS.len(), 13, "spec 8.2 lists 13 items");
    let total: u32 = NETHER_BRIDGE_PICKS.iter().map(|e| e.weight).sum();
    assert_eq!(total, 78, "the pool A weight of spec 8.2");
  }

  #[test]
  fn nether_fortress_pool_a_rows_have_the_spec_weights_and_counts() {
    for (i, (entry, spec)) in
      NETHER_BRIDGE_PICKS.iter().zip(NETHER_SPEC_A_COUNTS).enumerate()
    {
      let got = (entry.weight, entry.min, entry.max);
      assert_eq!(got, spec, "pool A row {i} of spec 8.2");
    }
  }

  #[test]
  fn nether_fortress_pool_a_keeps_the_saddle_row() {
    let saddle = NETHER_BRIDGE_PICKS
      .iter()
      .find(|e| e.item == Some(ItemKind::Saddle));
    let saddle = saddle.expect("the Saddle row of spec 8.2");
    assert_eq!((saddle.weight, saddle.min, saddle.max), (10, 1, 1));
  }

  #[test]
  fn nether_fortress_pool_a_rows_hold_distinct_items() {
    // Each row must have its own item, so the shares of F12 are per row.
    let items: Vec<Option<ItemKind>> =
      NETHER_BRIDGE_PICKS.iter().map(|e| e.item).collect();
    for (i, a) in items.iter().enumerate() {
      assert!(a.is_some(), "pool A row {i} has no item");
      for b in &items[i + 1..] {
        assert_ne!(a, b, "pool A row {i} repeats an item");
      }
    }
  }

  #[test]
  fn nether_fortress_pool_b_is_nothing_fourteen_and_template_one() {
    let pool = &NETHER_BRIDGE_CHEST.pools[1];
    assert_eq!(pool.picks, (1, 1), "pool B is one draw (spec 8.2)");
    assert_eq!(nothing_weight(pool), Some(14), "nothing (14) of spec 8.2");
    let template = pool.entries.iter().find(|e| e.item.is_some());
    let template = template.expect("the template row of spec 8.2");
    assert_eq!(template.weight, 1, "the template weight (spec 8.2)");
    assert_eq!((template.min, template.max), (1, 1), "one template");
  }

  #[test]
  fn nether_fortress_pool_a_always_gives_two_to_four_stacks() {
    let c = Content::get();
    for seed in 0..300_u64 {
      let n = NETHER_BRIDGE_CHEST.pools[0]
        .roll(&mut Rng::new(seed), c)
        .len();
      assert!((2..=4).contains(&n), "seed {seed} gave {n} stacks");
    }
  }

  #[test]
  fn nether_fortress_pool_a_shares_follow_the_weights() {
    // F12: 50000 seeded draws, each share within 0.02 of weight over 78.
    let c = Content::get();
    let mut rng = Rng::new(82);
    let mut counts = [0_u32; 13];
    let mut stacks = 0_u32;
    for _ in 0..50_000 {
      for stack in NETHER_BRIDGE_CHEST.pools[0].roll(&mut rng, c) {
        let kind = stack.def(c).kind;
        let row = NETHER_BRIDGE_PICKS
          .iter()
          .position(|e| e.item == Some(kind))
          .expect("every stack is a pool A row");
        counts[row] += 1;
        stacks += 1;
      }
    }
    for (row, entry) in NETHER_BRIDGE_PICKS.iter().enumerate() {
      let share = f64::from(counts[row]) / f64::from(stacks);
      let want = f64::from(entry.weight) / 78.0;
      assert!(
        (share - want).abs() <= 0.02,
        "pool A row {row}: share {share}, want {want}"
      );
    }
  }

  #[test]
  fn nether_fortress_pool_b_template_share_is_one_in_fifteen() {
    // F12: 50000 seeded draws, the template share within 0.02 of 1/15.
    let c = Content::get();
    let mut rng = Rng::new(83);
    let mut template = 0_u32;
    for _ in 0..50_000 {
      let stacks = NETHER_BRIDGE_CHEST.pools[1].roll(&mut rng, c);
      assert!(stacks.len() <= 1, "pool B gave {} stacks", stacks.len());
      if let Some(stack) = stacks.first() {
        let kind = stack.def(c).kind;
        assert_eq!(kind, ItemKind::NetheriteUpgradeSmithingTemplate);
        template += 1;
      }
    }
    let share = f64::from(template) / 50_000.0;
    assert!((share - 1.0 / 15.0).abs() <= 0.02, "template share {share}");
  }

  #[test]
  fn r356_each_bastion_chest_holds_only_its_listed_items() {
    rolls_only_listed(&BASTION_OTHER_CHEST);
    rolls_only_listed(&BASTION_BRIDGE_CHEST);
    rolls_only_listed(&BASTION_HOGLIN_STABLE_CHEST);
    rolls_only_listed(&BASTION_TREASURE_CHEST);
  }

  #[test]
  fn r356_the_bastion_chests_have_the_spec_picks() {
    let other: [(u8, u8); 5] = [(1, 1), (2, 2), (3, 4), (1, 1), (1, 1)];
    assert_eq!(picks_of(&BASTION_OTHER_CHEST), other, "L1333");
    let bridge: [(u8, u8); 4] = [(1, 2), (2, 4), (1, 1), (1, 1)];
    assert_eq!(picks_of(&BASTION_BRIDGE_CHEST), bridge, "L1334");
    let hoglin: [(u8, u8); 4] = [(1, 1), (3, 4), (1, 1), (1, 1)];
    assert_eq!(picks_of(&BASTION_HOGLIN_STABLE_CHEST), hoglin, "L1335");
    let treasure: [(u8, u8); 3] = [(3, 3), (3, 4), (1, 1)];
    assert_eq!(picks_of(&BASTION_TREASURE_CHEST), treasure, "L1336");
  }

  #[test]
  fn r356_the_bastion_nothing_rolls_keep_their_spec_weights() {
    let weights = |t: &LootTable| -> Vec<Option<u32>> {
      t.pools.iter().map(nothing_weight).collect()
    };
    let other = [None, None, None, Some(11), Some(9)];
    assert_eq!(weights(&BASTION_OTHER_CHEST), other, "L1333");
    let bridge = [None, None, Some(11), Some(9)];
    assert_eq!(weights(&BASTION_BRIDGE_CHEST), bridge, "L1334");
    let hoglin = [None, None, Some(11), Some(9)];
    assert_eq!(weights(&BASTION_HOGLIN_STABLE_CHEST), hoglin, "L1335");
    let treasure = [None, None, Some(11)];
    assert_eq!(weights(&BASTION_TREASURE_CHEST), treasure, "L1336");
  }

  #[test]
  fn r356_the_bastion_chests_give_their_spec_stack_counts() {
    let (low, high) = stack_span(&BASTION_OTHER_CHEST);
    assert!(low >= 6 && high <= 7, "other stacks {low} to {high}");
    let (low, high) = stack_span(&BASTION_BRIDGE_CHEST);
    assert!(low >= 4 && high <= 7, "bridge stacks {low} to {high}");
    let (low, high) = stack_span(&BASTION_HOGLIN_STABLE_CHEST);
    assert!(low >= 4 && high <= 5, "hoglin stacks {low} to {high}");
    let (low, high) = stack_span(&BASTION_TREASURE_CHEST);
    assert!(low >= 6 && high <= 7, "treasure stacks {low} to {high}");
  }

  #[test]
  fn r356_the_bastion_bridge_always_gives_a_lodestone() {
    let c = Content::get();
    let lodestone = ItemKind::Block(BlockKind::Lodestone);
    for seed in 0..100_u64 {
      let stacks = BASTION_BRIDGE_CHEST.roll(&mut Rng::new(seed), c);
      let held = stacks.iter().any(|s| s.def(c).kind == lodestone);
      assert!(held, "seed {seed} has no Lodestone");
    }
  }

  /// Every R358 table, with its name for messages.
  fn r358_tables() -> Vec<(&'static str, &'static LootTable)> {
    vec![
      ("pillager outpost", &PILLAGER_OUTPOST_CHEST),
      ("abandoned camp", &ABANDONED_CAMP_CHEST),
      ("abandoned camp barrel", &ABANDONED_CAMP_BARREL),
      ("abandoned camp secret", &ABANDONED_CAMP_SECRET_CHEST),
      ("trial entrance", &TRIAL_CHAMBER_ENTRANCE_CHEST),
      ("trial supply", &TRIAL_CHAMBER_SUPPLY_CHEST),
      ("trial corridor", &TRIAL_CHAMBER_CORRIDOR_CHEST),
      ("trial intersection", &TRIAL_CHAMBER_INTERSECTION_CHEST),
      (
        "trial intersection barrel",
        &TRIAL_CHAMBER_INTERSECTION_BARREL,
      ),
      ("ancient city", &ANCIENT_CITY_CHEST),
      ("ancient city ice box", &ANCIENT_CITY_ICE_BOX_CHEST),
      ("woodland mansion", &WOODLAND_MANSION_CHEST),
    ]
  }

  /// The items a table names, without the nothing options (R358).
  fn r358_listed(table: &LootTable) -> Vec<ItemKind> {
    let entries = table.pools.iter().flat_map(|p| p.entries.iter());
    entries.filter_map(|e| e.item).collect()
  }

  #[test]
  fn r358_every_table_rolls_only_its_listed_items() {
    let c = Content::get();
    for (name, table) in r358_tables() {
      let listed = r358_listed(table);
      for seed in 0..200_u64 {
        for stack in table.roll(&mut Rng::new(seed), c) {
          let kind = stack.def(c).kind;
          assert!(listed.contains(&kind), "{name} rolled {kind:?}");
        }
      }
    }
  }

  #[test]
  fn r358_the_pick_ranges_are_the_spec_ranges() {
    let cases: [(&LootTable, (u8, u8), &str); 9] = [
      (&PILLAGER_OUTPOST_CHEST, (2, 3), "L1200"),
      (&ABANDONED_CAMP_CHEST, (4, 6), "L1212"),
      (&ABANDONED_CAMP_BARREL, (4, 8), "L1214"),
      (&TRIAL_CHAMBER_ENTRANCE_CHEST, (2, 3), "L1247"),
      (&TRIAL_CHAMBER_SUPPLY_CHEST, (3, 5), "L1248"),
      (&TRIAL_CHAMBER_CORRIDOR_CHEST, (1, 3), "L1249"),
      (&TRIAL_CHAMBER_INTERSECTION_CHEST, (1, 3), "L1250"),
      (&ANCIENT_CITY_CHEST, (5, 10), "L1223"),
      (&ANCIENT_CITY_ICE_BOX_CHEST, (4, 10), "L1223"),
    ];
    for (table, picks, line) in cases {
      assert_eq!(table.pools[0].picks, picks, "{line}");
    }
  }

  #[test]
  fn r358_the_mansion_has_three_pools_and_the_resin_clump_weighs_fifty() {
    assert_eq!(WOODLAND_MANSION_CHEST.pools.len(), 3, "L1407");
    let pool = &WOODLAND_MANSION_CHEST.pools[1];
    let resin = ItemKind::Block(BlockKind::ResinClump);
    let entry = pool.entries.iter().find(|e| e.item == Some(resin));
    let entry = entry.expect("the mansion lists the resin clump");
    assert_eq!(entry.weight, 50, "L1407");
    assert_eq!((entry.min, entry.max), (2, 4), "L1407");
  }

  #[test]
  fn r358_the_camp_gear_gives_two_picks_and_the_barrel_one_axe() {
    assert_eq!(ABANDONED_CAMP_CHEST.pools[1].picks, (2, 2), "L1212");
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood);
    let last = &ABANDONED_CAMP_BARREL.pools[1];
    assert_eq!(last.picks, (1, 1), "L1214");
    assert_eq!(last.entries.len(), 1, "the Bundle and the rod are gaps");
    assert_eq!(last.entries[0].item, Some(axe));
  }

  #[test]
  fn r578_a_monster_room_chest_is_never_empty_and_holds_only_its_list() {
    let c = Content::get();
    let listed = listed_items(&MONSTER_ROOM_CHEST);
    let mut seen: Vec<ItemKind> = Vec::new();
    for seed in 0..2_000_u64 {
      let stacks = MONSTER_ROOM_CHEST.roll(&mut Rng::new(seed), c);
      // 0 or 1 prize, 2 to 4 of the stock, 2 or 3 of the leavings.
      let n = stacks.len();
      assert!((4..=8).contains(&n), "seed {seed} gave {n} stacks");
      for stack in &stacks {
        let kind = stack.def(c).kind;
        assert!(listed.contains(&kind), "seed {seed} rolled {kind:?}");
        assert!(stack.count >= 1, "seed {seed} has a stack of nothing");
        if !seen.contains(&kind) {
          seen.push(kind);
        }
      }
    }
    // The rarest pick, the Diamond, comes in one chest of thirty.
    assert_eq!(seen.len(), listed.len(), "a listed item never comes");
  }

  /// The chance that the first pool of `table` gives a suspicious stew at
  /// least once, in tenths of a percent, worked out from its weights
  /// (R596).
  fn r596_chance_of_a_stew(table: &LootTable) -> u32 {
    let stew = Some(ItemKind::Food(FoodKind::SuspiciousStew));
    let pool = &table.pools[0];
    let total: u32 = pool.entries.iter().map(|e| e.weight).sum();
    let hits = pool.entries.iter().filter(|e| e.item == stew);
    let hit: u32 = hits.map(|e| e.weight).sum();
    let miss = 1.0 - f64::from(hit) / f64::from(total);
    let (low, high) = pool.picks;
    let sum: f64 = (low..=high).map(|n| miss.powi(i32::from(n))).sum();
    let without = sum / f64::from(high - low + 1);
    ((1.0 - without) * 1000.0).round() as u32
  }

  #[test]
  fn r596_the_three_sources_have_the_chances_of_the_table() {
    // Suspicious stew document, 6.4: 54.3%, 54.9% and 12.5%.
    let chances = [
      &SHIPWRECK_SUPPLY_CHEST,
      &ANCIENT_CITY_ICE_BOX_CHEST,
      &DESERT_WELL_SAND,
    ]
    .map(r596_chance_of_a_stew);
    assert_eq!(chances, [543, 549, 125]);
  }

  #[test]
  fn r596_the_stews_of_a_roll_come_as_often_as_the_table_says() {
    let c = Content::get();
    let stew = c.items.id(ItemKind::Food(FoodKind::SuspiciousStew));
    let rows = [
      (&SHIPWRECK_SUPPLY_CHEST, 5_425_u32),
      (&ANCIENT_CITY_ICE_BOX_CHEST, 5_493),
      (&DESERT_WELL_SAND, 1_250),
    ];
    let mut rng = Rng::new(596);
    for (table, expected) in rows {
      let mut with = 0_u32;
      for _ in 0..10_000 {
        let stacks = table.roll(&mut rng, c);
        with += u32::from(stacks.iter().any(|s| s.item == stew));
      }
      // The standard deviation is 50 at most.
      assert!(with.abs_diff(expected) < 300, "{with} of {expected}");
    }
  }

  /// The mean number of `item` in one chest of `table`, its guarantees
  /// left out (R578).
  fn r578_mean_of(table: &LootTable, item: ItemKind) -> f64 {
    let of_pool = |pool: &LootPool| {
      let picks = f64::from(pool.picks.0 + pool.picks.1) / 2.0;
      let total: u32 = pool.entries.iter().map(|e| e.weight).sum();
      let of_item = pool.entries.iter().filter(|e| e.item == Some(item));
      let sum: f64 = of_item
        .map(|e| f64::from(e.weight) * f64::from(e.min + e.max) / 2.0)
        .sum();
      picks * sum / f64::from(total)
    };
    table.pools.iter().map(of_pool).sum()
  }

  #[test]
  fn r578_a_monster_room_chest_is_worth_less_than_the_rare_ones() {
    for item in [ItemKind::Food(FoodKind::GoldenApple), ItemKind::Diamond] {
      let room = r578_mean_of(&MONSTER_ROOM_CHEST, item);
      assert!(room > 0.0, "a monster room holds no {item:?}");
      for rare in [&MINESHAFT_CHEST, &DESERT_PYRAMID_CHEST] {
        let there = r578_mean_of(rare, item);
        assert!(room < there, "{item:?}: {room} here and {there} there");
      }
    }
  }
}
