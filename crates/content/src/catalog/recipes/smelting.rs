//! Spec 7.4.3 (L2928-L2936): expected rows one per v1 input group of 7.4.3.
//!
//! `CookingKind::Smelting` rows, 200 ticks, with the experience in
//! parentheses; inputs that are not v1 items stay out.
//!
//! R255 left Nether Quartz Ore out; R400 adds its row (L2932), and the
//! Ancient Debris and Wet Sponge rows (L2932, L2935). Gaps (R400): the
//! Resin Clump row (L2936), although its Resin Brick is an item since
//! R566, and the Chorus Fruit row (L2936), whose Popped Chorus Fruit item
//! is not built.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::cooking_row::CookingRow;
use crate::recipes::ingredient_row::IngredientRow;
use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, CookingKind, DyeColor, FoodKind,
  ItemKind, ItemTag, LeafType, OreKind, RockKind, ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Smelting rows of Spec 7.4.3 (L2928-L2936), one per input group.
pub(crate) const SMELTING: &[CookingRow] = &[
  // [L2932] Iron Ore, Deepslate Iron Ore, Raw Iron give Iron Ingot (0.7).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Iron)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Iron)),
      ItemKind::RawIron,
    ]),
    result: ItemKind::IronIngot,
    xp: 0.7,
    ticks: 200,
  },
  // [L2932] Copper Ore, Deepslate Copper Ore, Raw Copper give Copper Ingot
  // (0.7).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Copper)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Copper)),
      ItemKind::RawCopper,
    ]),
    result: ItemKind::CopperIngot,
    xp: 0.7,
    ticks: 200,
  },
  // [L2932] Gold Ore, Deepslate Gold Ore, Raw Gold give Gold Ingot (1.0).
  // Nether Gold Ore has its own row below.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Gold)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Gold)),
      ItemKind::RawGold,
    ]),
    result: ItemKind::GoldIngot,
    xp: 1.0,
    ticks: 200,
  },
  // [L2932] Nether Gold Ore gives Gold Ingot (1.0).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::NetherGoldOre)),
    result: ItemKind::GoldIngot,
    xp: 1.0,
    ticks: 200,
  },
  // [L2932] Nether Quartz Ore gives Quartz (0.2). R400 lifts R255.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::NetherQuartzOre)),
    result: ItemKind::NetherQuartz,
    xp: 0.2,
    ticks: 200,
  },
  // [L2932] Ancient Debris gives Netherite Scrap (2.0). R400.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::AncientDebris)),
    result: ItemKind::NetheriteScrap,
    xp: 2.0,
    ticks: 200,
  },
  // [L2932] Coal Ore and Deepslate Coal Ore give Coal (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Coal)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Coal)),
    ]),
    result: ItemKind::Coal,
    xp: 0.1,
    ticks: 200,
  },
  // [L2932] Lapis Ore and Deepslate Lapis Ore give Lapis Lazuli (0.2).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Lapis)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Lapis)),
    ]),
    result: ItemKind::LapisLazuli,
    xp: 0.2,
    ticks: 200,
  },
  // [L2932] Redstone Ore and Deepslate Redstone Ore give Redstone (0.7).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Redstone)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Redstone)),
    ]),
    result: ItemKind::Redstone,
    xp: 0.7,
    ticks: 200,
  },
  // [L2932] Diamond Ore and Deepslate Diamond Ore give Diamond (1.0).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Diamond)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Diamond)),
    ]),
    result: ItemKind::Diamond,
    xp: 1.0,
    ticks: 200,
  },
  // [L2932] Emerald Ore and Deepslate Emerald Ore give Emerald (1.0).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Ore(OreKind::Emerald)),
      ItemKind::Block(BlockKind::DeepslateOre(OreKind::Emerald)),
    ]),
    result: ItemKind::Emerald,
    xp: 1.0,
    ticks: 200,
  },
  // [L2933] Copper tools and armor give Copper Nugget (0.1).
  // Spear, horse armor, and nautilus armor have no variant.
  CookingRow {
    kind: CookingKind::Smelting,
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
  // [L2933] Gold tools and armor give Gold Nugget (0.1).
  // Spear, horse armor, and nautilus armor have no variant.
  CookingRow {
    kind: CookingKind::Smelting,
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
  // [L2933] Iron tools and armor, and chainmail armor, give Iron Nugget
  // (0.1). Spear, horse armor, and nautilus armor have no variant.
  CookingRow {
    kind: CookingKind::Smelting,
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
  // [L2934] Potato gives Baked Potato.
  // APPROX xp 0.35: the spec gives no xp for Potato.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Potato)),
    result: ItemKind::Food(FoodKind::BakedPotato),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Beef gives Steak (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Beef)),
    result: ItemKind::Food(FoodKind::CookedBeef),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Chicken gives Cooked Chicken (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Chicken)),
    result: ItemKind::Food(FoodKind::CookedChicken),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Cod gives Cooked Cod (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Cod)),
    result: ItemKind::Food(FoodKind::CookedCod),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Mutton gives Cooked Mutton (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Mutton)),
    result: ItemKind::Food(FoodKind::CookedMutton),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Porkchop gives Cooked Porkchop (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Porkchop)),
    result: ItemKind::Food(FoodKind::CookedPorkchop),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Rabbit gives Cooked Rabbit (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Rabbit)),
    result: ItemKind::Food(FoodKind::CookedRabbit),
    xp: 0.35,
    ticks: 200,
  },
  // [L2934] Salmon gives Cooked Salmon (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Food(FoodKind::Salmon)),
    result: ItemKind::Food(FoodKind::CookedSalmon),
    xp: 0.35,
    ticks: 200,
  },
  // [L2935] Cobblestone gives Stone (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::Cobblestone,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Stone gives Smooth Stone (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::Stone,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::SmoothStone)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Cobbled Deepslate gives Deepslate (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::CobbledDeepslate,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Quartz Block gives Smooth Quartz Block (0.1), R219.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::QuartzBlock,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::SmoothQuartz)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Sandstone gives Smooth Sandstone (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::Sandstone,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::SmoothSandstone)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Red Sandstone gives Smooth Red Sandstone (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::RedSandstone,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::SmoothRedSandstone)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Basalt gives Smooth Basalt (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::Basalt,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::SmoothBasalt)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Stone Bricks give Cracked Stone Bricks (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::StoneBricks,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::CrackedStoneBricks)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Deepslate Bricks give Cracked Deepslate Bricks (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::DeepslateBricks,
    ))),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::CrackedDeepslateBricks,
    )),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Deepslate Tiles give Cracked Deepslate Tiles (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::DeepslateTiles,
    ))),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::CrackedDeepslateTiles,
    )),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Nether Bricks give Cracked Nether Bricks (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::NetherBricks,
    ))),
    result: ItemKind::Block(BlockKind::Rock(RockKind::CrackedNetherBricks)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Polished Blackstone Bricks give Cracked Polished Blackstone
  // Bricks (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
      RockKind::PolishedBlackstoneBricks,
    ))),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::CrackedPolishedBlackstoneBricks,
    )),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Any sand gives Glass (0.1). Sand and Red Sand.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Tag(ItemTag::Sand),
    result: ItemKind::Block(BlockKind::Glass),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Clay gives Terracotta (0.35).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Clay)),
    result: ItemKind::Block(BlockKind::Terracotta),
    xp: 0.35,
    ticks: 200,
  },
  // [L2936] Netherrack gives Nether Brick (0.1). The Nether Brick item is
  // not built, so this row is left out.
  // [L2936] Resin Clump gives Resin Brick (0.1). Gap (R400): the Resin
  // Brick is an item since R566, but this row is not built yet.
  // [L2936] Chorus Fruit gives Popped Chorus Fruit (0.1). Gap (R400): the
  // Popped Chorus Fruit item is not built, so this row is left out.
  // [L2936] Clay Ball gives Brick (0.3).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::ClayBall),
    result: ItemKind::Brick,
    xp: 0.3,
    ticks: 200,
  },
  // [L2936] Any burnable log gives Charcoal (0.15). The Logs tag.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Tag(ItemTag::Logs),
    result: ItemKind::Charcoal,
    xp: 0.15,
    ticks: 200,
  },
  // [L2936] Cactus gives Green Dye (1.0).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Cactus)),
    result: ItemKind::Dye(DyeColor::Green),
    xp: 1.0,
    ticks: 200,
  },
  // [L2936] Sea Pickle gives Lime Dye (0.1). APPROX: one dye per smelt,
  // whatever the pickle count (the spec gives no count rule). R238.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::SeaPickle)),
    result: ItemKind::Dye(DyeColor::Lime),
    xp: 0.1,
    ticks: 200,
  },
  // [L2934] Kelp gives Dried Kelp (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::Kelp)),
    result: ItemKind::Food(FoodKind::DriedKelp),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] White Terracotta gives White Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::White,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::White)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Orange Terracotta gives Orange Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Orange,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Orange)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Magenta Terracotta gives Magenta Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Magenta,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Magenta)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Light Blue Terracotta gives Light Blue Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::LightBlue,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(
      DyeColor::LightBlue,
    )),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Yellow Terracotta gives Yellow Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Yellow,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Yellow)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Lime Terracotta gives Lime Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Lime,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Lime)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Pink Terracotta gives Pink Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Pink,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Pink)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Gray Terracotta gives Gray Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Gray,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Gray)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Light Gray Terracotta gives Light Gray Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::LightGray,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(
      DyeColor::LightGray,
    )),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Cyan Terracotta gives Cyan Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Cyan,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Cyan)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Purple Terracotta gives Purple Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Purple,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Purple)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Blue Terracotta gives Blue Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Blue,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Blue)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Brown Terracotta gives Brown Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Brown,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Brown)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Green Terracotta gives Green Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Green,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Green)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Red Terracotta gives Red Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Red,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Red)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Black Terracotta gives Black Glazed Terracotta (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::DyedTerracotta(
      DyeColor::Black,
    ))),
    result: ItemKind::Block(BlockKind::GlazedTerracotta(DyeColor::Black)),
    xp: 0.1,
    ticks: 200,
  },
  // [L2935] Wet Sponge gives Sponge (0.15). R400 lifts the gap that
  // crates/content/README.md named.
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::Item(ItemKind::Block(BlockKind::WetSponge)),
    result: ItemKind::Block(BlockKind::Sponge),
    xp: 0.15,
    ticks: 200,
  },
  // [L2935] Any leaves give Leaf Litter (0.1).
  CookingRow {
    kind: CookingKind::Smelting,
    input: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Leaves(LeafType::Oak)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Spruce)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Birch)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Jungle)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Acacia)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Cherry)),
      ItemKind::Block(BlockKind::Leaves(LeafType::DarkOak)),
      ItemKind::Block(BlockKind::Leaves(LeafType::PaleOak)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Mangrove)),
      ItemKind::Block(BlockKind::Leaves(LeafType::RedPoplar)),
      ItemKind::Block(BlockKind::Leaves(LeafType::OrangePoplar)),
      ItemKind::Block(BlockKind::Leaves(LeafType::YellowPoplar)),
      ItemKind::Block(BlockKind::Leaves(LeafType::Azalea)),
      ItemKind::Block(BlockKind::Leaves(LeafType::FloweringAzalea)),
    ]),
    result: ItemKind::Block(BlockKind::LeafLitter),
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
