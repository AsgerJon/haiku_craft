//! Spec 7.4.4 (L2938-L2941): expected rows one per v1 input group of 7.4.4.
//!
//! `CookingKind::Blasting` and `CookingKind::Smoking` rows, 200 base ticks;
//! campfire cooking is DEFER.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::cooking_row::CookingRow;
use crate::recipes::ingredient_row::IngredientRow;
use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, CookingKind, FoodKind, ItemKind,
  OreKind, ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Blasting and smoking rows of Spec 7.4.4 (L2938-L2941).
pub(crate) const BLASTING_AND_SMOKING: &[CookingRow] = &[
  // [L2932][L2940] Iron Ore, Deepslate Iron Ore, Raw Iron give
  // Iron Ingot (0.7).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Iron)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Iron)),
      ItemKind::RawIron,
    ]),
    result: ItemKind::IronIngot,
    xp: 0.7,
    ticks: 200,
  },
  // [L2932][L2940] Copper Ore, Deepslate Copper Ore, Raw Copper give
  // Copper Ingot (0.7).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Copper)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Copper)),
      ItemKind::RawCopper,
    ]),
    result: ItemKind::CopperIngot,
    xp: 0.7,
    ticks: 200,
  },
  // [L2932][L2940] Gold Ore, Deepslate Gold Ore, Raw Gold, and Nether
  // Gold Ore give Gold Ingot (1.0). R400 adds the Nether Gold Ore.
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Gold)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Gold)),
      ItemKind::Block(BlockKind::NetherGoldOre),
      ItemKind::RawGold,
    ]),
    result: ItemKind::GoldIngot,
    xp: 1.0,
    ticks: 200,
  },
  // [L2932][L2940] Coal Ore and Deepslate Coal Ore give Coal (0.1).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Coal)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Coal)),
    ]),
    result: ItemKind::Coal,
    xp: 0.1,
    ticks: 200,
  },
  // [L2932][L2940] Lapis Ore and Deepslate Lapis Ore give Lapis Lazuli
  // (0.2).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Lapis)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Lapis)),
    ]),
    result: ItemKind::LapisLazuli,
    xp: 0.2,
    ticks: 200,
  },
  // [L2932][L2940] Redstone Ore and Deepslate Redstone Ore give
  // Redstone (0.7).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Redstone)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Redstone)),
    ]),
    result: ItemKind::Redstone,
    xp: 0.7,
    ticks: 200,
  },
  // [L2932][L2940] Diamond Ore and Deepslate Diamond Ore give Diamond
  // (1.0).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Diamond)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Diamond)),
    ]),
    result: ItemKind::Diamond,
    xp: 1.0,
    ticks: 200,
  },
  // [L2932][L2940] Emerald Ore and Deepslate Emerald Ore give Emerald
  // (1.0).
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Emerald)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Emerald)),
    ]),
    result: ItemKind::Emerald,
    xp: 1.0,
    ticks: 200,
  },
  // [L2932][L2940] Nether Quartz Ore gives Quartz (0.2). R400 lifts R255.
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::NetherQuartzOre)),
    result: ItemKind::NetherQuartz,
    xp: 0.2,
    ticks: 200,
  },
  // [L2932][L2940] Ancient Debris gives Netherite Scrap (2.0). R400.
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::AncientDebris)),
    result: ItemKind::NetheriteScrap,
    xp: 2.0,
    ticks: 200,
  },
  // [L2933][L2940] Copper tools and armor give Copper Nugget (0.1).
  // Spear, horse armor, and nautilus armor have no variant.
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Copper),
      ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Copper),
      ItemKind::Tool(ToolKind::Axe, ToolMaterial::Copper),
      ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Copper),
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Copper),
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Copper),
      ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Copper),
      ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Copper),
      ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Copper),
    ]),
    result: ItemKind::CopperNugget,
    xp: 0.1,
    ticks: 200,
  },
  // [L2933][L2940] Gold tools and armor give Gold Nugget (0.1).
  // Spear, horse armor, and nautilus armor have no variant.
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Gold),
      ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Gold),
      ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold),
      ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Gold),
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold),
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden),
      ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Golden),
      ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Golden),
      ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Golden),
    ]),
    result: ItemKind::GoldNugget,
    xp: 0.1,
    ticks: 200,
  },
  // [L2933][L2940] Iron tools and armor, and chainmail armor, give
  // Iron Nugget (0.1). Spear, horse armor, and nautilus armor have no
  // variant.
  CookingRow {
    kind: CookingKind::Blasting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
      ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
      ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
      ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron),
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Chainmail),
      ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Chainmail),
      ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Chainmail),
      ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Chainmail),
    ]),
    result: ItemKind::IronNugget,
    xp: 0.1,
    ticks: 200,
  },
  // [L2934][L2941] Potato gives Baked Potato.
  // APPROX xp 0.35: the food line gives no xp for Potato.
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Potato)),
    result: ItemKind::Food(FoodKind::BakedPotato),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Beef gives Steak (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Beef)),
    result: ItemKind::Food(FoodKind::CookedBeef),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Chicken gives Cooked Chicken (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Chicken)),
    result: ItemKind::Food(FoodKind::CookedChicken),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Cod gives Cooked Cod (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Cod)),
    result: ItemKind::Food(FoodKind::CookedCod),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Mutton gives Cooked Mutton (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Mutton)),
    result: ItemKind::Food(FoodKind::CookedMutton),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Porkchop gives Cooked Porkchop (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Porkchop)),
    result: ItemKind::Food(FoodKind::CookedPorkchop),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Rabbit gives Cooked Rabbit (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Rabbit)),
    result: ItemKind::Food(FoodKind::CookedRabbit),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Salmon gives Cooked Salmon (0.35).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Salmon)),
    result: ItemKind::Food(FoodKind::CookedSalmon),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934][L2941] Kelp gives Dried Kelp (0.1).
  CookingRow {
    kind: CookingKind::Smoking,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Kelp)),
    result: ItemKind::Food(FoodKind::DriedKelp),
    xp: 0.1,
    ticks: 200,
  },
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
