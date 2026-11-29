//! Spec 7.4.2 (L2901-L2926): expected rows one per v1 fuel line of 7.4.2.
//!
//! Each row names an item, a list, or a tag and its ticks; an item may
//! appear in one row only.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::fuel_row::FuelRow;
use crate::recipes::ingredient_row::IngredientRow;
use crate::{
  BlockKind, DyeColor, ItemKind, ItemTag, MineralKind, ToolKind,
  ToolMaterial, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Fuel rows of Spec 7.4.2 (L2901-L2926), one per v1 fuel line.
pub(crate) const FUELS: &[FuelRow] = &[
  // [L2907] Lava Bucket burns 20000 ticks.
  FuelRow {
    item: IngredientRow::Item(ItemKind::LavaBucket),
    ticks: 20000,
  },
  // [L2908] Block of Coal burns 16000 ticks.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Block(BlockKind::MineralBlock(
      MineralKind::Coal,
    ))),
    ticks: 16000,
  },
  // [L2911] Coal and Charcoal burn 1600 ticks.
  FuelRow {
    item: IngredientRow::Tag(ItemTag::Coals),
    ticks: 1600,
  },
  // [L2914] Wooden sword, shovel, pickaxe, axe, and hoe burn 200 ticks.
  // Doors, signs, and spear have no variant.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Wood),
      ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Wood),
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood),
      ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood),
      ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood),
    ]),
    ticks: 200,
  },
  // [L2915] Wooden planks, logs, stripped logs and wood, bookshelves,
  // chests, crafting table, ladder, fences, fence gates, and stairs burn
  // 300 ticks, for each wood type. Other members have no variant.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Planks(WoodType::Oak)),
      ItemKind::Block(BlockKind::Planks(WoodType::Spruce)),
      ItemKind::Block(BlockKind::Planks(WoodType::Birch)),
      ItemKind::Block(BlockKind::Planks(WoodType::Jungle)),
      ItemKind::Block(BlockKind::Planks(WoodType::Acacia)),
      ItemKind::Block(BlockKind::Planks(WoodType::Cherry)),
      ItemKind::Block(BlockKind::Planks(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::Planks(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::Planks(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::Planks(WoodType::Poplar)),
      ItemKind::Block(BlockKind::Log(WoodType::Oak)),
      ItemKind::Block(BlockKind::Log(WoodType::Spruce)),
      ItemKind::Block(BlockKind::Log(WoodType::Birch)),
      ItemKind::Block(BlockKind::Log(WoodType::Jungle)),
      ItemKind::Block(BlockKind::Log(WoodType::Acacia)),
      ItemKind::Block(BlockKind::Log(WoodType::Cherry)),
      ItemKind::Block(BlockKind::Log(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::Log(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::Log(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::Log(WoodType::Poplar)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Oak)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Spruce)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Birch)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Jungle)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Acacia)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Cherry)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Poplar)),
      ItemKind::Block(BlockKind::Wood(WoodType::Oak)),
      ItemKind::Block(BlockKind::Wood(WoodType::Spruce)),
      ItemKind::Block(BlockKind::Wood(WoodType::Birch)),
      ItemKind::Block(BlockKind::Wood(WoodType::Jungle)),
      ItemKind::Block(BlockKind::Wood(WoodType::Acacia)),
      ItemKind::Block(BlockKind::Wood(WoodType::Cherry)),
      ItemKind::Block(BlockKind::Wood(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::Wood(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::Wood(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::Wood(WoodType::Poplar)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Oak)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Spruce)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Birch)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Jungle)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Acacia)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Cherry)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::StrippedWood(WoodType::Poplar)),
      ItemKind::Block(BlockKind::Bookshelf),
      ItemKind::Block(BlockKind::Chest),
      ItemKind::Block(BlockKind::CraftingTable),
      ItemKind::Block(BlockKind::Ladder),
      ItemKind::Block(BlockKind::Fence(WoodType::Oak)),
      ItemKind::Block(BlockKind::Fence(WoodType::Spruce)),
      ItemKind::Block(BlockKind::Fence(WoodType::Birch)),
      ItemKind::Block(BlockKind::Fence(WoodType::Jungle)),
      ItemKind::Block(BlockKind::Fence(WoodType::Acacia)),
      ItemKind::Block(BlockKind::Fence(WoodType::Cherry)),
      ItemKind::Block(BlockKind::Fence(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::Fence(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::Fence(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::Fence(WoodType::Poplar)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Oak)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Spruce)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Birch)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Jungle)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Acacia)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Cherry)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Poplar)),
    ]),
    ticks: 300,
  },
  // [L2916] Bow burns 300 ticks; fishing rod and crossbow have no variant.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Bow),
    ticks: 300,
  },
  // [L2917] Mangrove Roots burn 300 ticks.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Block(BlockKind::MangroveRoots)),
    ticks: 300,
  },
  // [L2918] Wooden slabs burn 150 ticks; bamboo mosaic slab has no
  // variant.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Poplar)),
    ]),
    ticks: 150,
  },
  // [L2919] Saplings, Stick, Dead Bush, dry grass (Short and Tall Dry
  // Grass, L1687), and Leaf Litter burn 100 ticks. Mangrove Propagule is
  // the Mangrove sapling; Azalea has no variant.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Sapling(WoodType::Oak)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Spruce)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Birch)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Jungle)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Acacia)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Cherry)),
      ItemKind::Block(BlockKind::Sapling(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::Sapling(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::Sapling(WoodType::Poplar)),
      ItemKind::Stick,
      ItemKind::Block(BlockKind::DeadBush),
      ItemKind::Block(BlockKind::ShortDryGrass),
      ItemKind::Block(BlockKind::TallDryGrass),
      ItemKind::Block(BlockKind::LeafLitter),
    ]),
    ticks: 100,
  },
  // [L2920] Bowl burns 100 ticks; wooden buttons have no variant.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Bowl),
    ticks: 100,
  },
  // [L2921] Wool blocks (all 16 colours) burn 100 ticks.
  FuelRow {
    item: IngredientRow::Tag(ItemTag::Wool),
    ticks: 100,
  },
  // [L2922] Wool carpets burn 67 ticks.
  FuelRow {
    item: IngredientRow::Tag(ItemTag::WoolCarpets),
    ticks: 67,
  },
  // [L2923] Wool slabs (all 16 colours) burn 50 ticks.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::White)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Orange)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Magenta)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::LightBlue)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Yellow)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Lime)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Pink)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Gray)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::LightGray)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Cyan)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Purple)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Blue)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Brown)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Green)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Red)),
      ItemKind::Block(BlockKind::WoolSlab(DyeColor::Black)),
    ]),
    ticks: 50,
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
