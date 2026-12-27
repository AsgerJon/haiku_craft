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
  // [L2909] Dried Kelp Block burns 4001 ticks. R400 lifts the gap that
  // crates/content/README.md named.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Block(BlockKind::DriedKelpBlock)),
    ticks: 4001,
  },
  // [L2910] Blaze Rod burns 2400 ticks. R79 and R197 held it back; R257
  // adds it on the user's request. Blaze Powder is no furnace fuel (L2926).
  FuelRow {
    item: IngredientRow::Item(ItemKind::BlazeRod),
    ticks: 2400,
  },
  // [L2911] Coal and Charcoal burn 1600 ticks.
  FuelRow {
    item: IngredientRow::Tag(ItemTag::Coals),
    ticks: 1600,
  },
  // [L2912] Boats and rafts burn 1200 ticks (R554).
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Boat(WoodType::Oak),
      ItemKind::Boat(WoodType::Spruce),
      ItemKind::Boat(WoodType::Birch),
      ItemKind::Boat(WoodType::Jungle),
      ItemKind::Boat(WoodType::Acacia),
      ItemKind::Boat(WoodType::Cherry),
      ItemKind::Boat(WoodType::DarkOak),
      ItemKind::Boat(WoodType::PaleOak),
      ItemKind::Boat(WoodType::Mangrove),
      ItemKind::Boat(WoodType::Poplar),
      ItemKind::Boat(WoodType::Bamboo),
    ]),
    ticks: 1200,
  },
  // [L2914] Wooden sword, shovel, pickaxe, axe, and hoe burn 200 ticks.
  // The spear has no variant. Signs follow below (R374).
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
  // chests, trapped chests (R242), barrels, composters (R231), lecterns
  // (R246), crafting table, ladder, fences, fence gates, and stairs burn 300
  // ticks, for each wood type. The stations of R233 follow below (R572).
  // Other members have no variant.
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
      ItemKind::Block(BlockKind::TrappedChest),
      ItemKind::Block(BlockKind::Barrel),
      ItemKind::Block(BlockKind::Composter),
      ItemKind::Block(BlockKind::Lectern),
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
      // [L2915] The bamboo forms (R207): planks, the block and its
      // stripped form, fence, gate, stairs, and mosaic.
      ItemKind::Block(BlockKind::Planks(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::Log(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::StrippedLog(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::Fence(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::FenceGate(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::BambooMosaic),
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
  // [L2918] Wooden slabs burn 150 ticks, the bamboo slab and the bamboo
  // mosaic slab included (R207).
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
      ItemKind::Block(BlockKind::WoodSlab(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::BambooMosaicSlab),
    ]),
    ticks: 150,
  },
  // [L2919] Saplings, Stick, Dead Bush, dry grass (Short and Tall Dry
  // Grass, L1687), and Leaf Litter burn 100 ticks. Mangrove Propagule is
  // the Mangrove sapling. Azalea and Flowering Azalea join them (R218).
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
      ItemKind::Block(BlockKind::Azalea),
      ItemKind::Block(BlockKind::FloweringAzalea),
    ]),
    ticks: 100,
  },
  // [L2920] Bowl burns 100 ticks.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Bowl),
    ticks: 100,
  },
  // [L2920] Wooden buttons burn 100 ticks, for each wood type (R301).
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodButton(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Crimson)),
      ItemKind::Block(BlockKind::WoodButton(WoodType::Warped)),
    ]),
    ticks: 100,
  },
  // [L2914] Wooden doors burn 200 ticks, for each wood type (R372). APPROX:
  // Crimson and Warped are included, as the wooden buttons and pressure
  // plates include them (R301, R302), though L2915 calls them not wooden.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Crimson)),
      ItemKind::Block(BlockKind::WoodDoor(WoodType::Warped)),
    ]),
    ticks: 200,
  },
  // [L2914] Wooden signs burn 200 ticks, for each wood type (R374).
  // APPROX: Crimson and Warped are included, as the wooden doors are
  // (R372), though L2915 calls them not wooden.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodSign(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Crimson)),
      ItemKind::Block(BlockKind::WoodSign(WoodType::Warped)),
    ]),
    ticks: 200,
  },
  // [L2913] Hanging signs burn 800 ticks, for each wood type (R374).
  // APPROX: Crimson and Warped are included, as for the signs above.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Crimson)),
      ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Warped)),
    ]),
    ticks: 800,
  },
  // [L2915] Wooden trapdoors burn 300 ticks, for each wood type (R373).
  // APPROX: Crimson and Warped are included, as the wooden pressure plates
  // include them (R302), though L2915 names trapdoors among wooden items.
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Crimson)),
      ItemKind::Block(BlockKind::WoodTrapdoor(WoodType::Warped)),
    ]),
    ticks: 300,
  },
  // [L2915] Wooden pressure plates burn 300 ticks, for each wood type
  // (R302).
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Oak)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Spruce)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Birch)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Jungle)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Acacia)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Cherry)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::DarkOak)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::PaleOak)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Mangrove)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Poplar)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Bamboo)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Crimson)),
      ItemKind::Block(BlockKind::WoodPressurePlate(WoodType::Warped)),
    ]),
    ticks: 300,
  },
  // [L2915] The Daylight Detector burns 300 ticks (R306).
  FuelRow {
    item: IngredientRow::Item(ItemKind::Block(BlockKind::DaylightDetector)),
    ticks: 300,
  },
  // [L2915] The Jukebox, the Note Block, the Loom, and the Cartography,
  // Fletching, and Smithing Tables burn 300 ticks (R572).
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::Block(BlockKind::Jukebox),
      ItemKind::Block(BlockKind::NoteBlock),
      ItemKind::Block(BlockKind::Loom),
      ItemKind::Block(BlockKind::CartographyTable),
      ItemKind::Block(BlockKind::FletchingTable),
      ItemKind::Block(BlockKind::SmithingTable),
    ]),
    ticks: 300,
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
  // [L2924] Scaffolding burns 50 ticks (R230). Bamboo, the other member,
  // is the stalk (L2046), which is not built.
  FuelRow {
    item: IngredientRow::Item(ItemKind::Block(BlockKind::Scaffolding)),
    ticks: 50,
  },
  // [L2912] Boats and rafts with a chest burn 1200 ticks, as the plain
  // ones do (R568).
  FuelRow {
    item: IngredientRow::AnyOf(&[
      ItemKind::ChestBoat(WoodType::Oak),
      ItemKind::ChestBoat(WoodType::Spruce),
      ItemKind::ChestBoat(WoodType::Birch),
      ItemKind::ChestBoat(WoodType::Jungle),
      ItemKind::ChestBoat(WoodType::Acacia),
      ItemKind::ChestBoat(WoodType::Cherry),
      ItemKind::ChestBoat(WoodType::DarkOak),
      ItemKind::ChestBoat(WoodType::PaleOak),
      ItemKind::ChestBoat(WoodType::Mangrove),
      ItemKind::ChestBoat(WoodType::Poplar),
      ItemKind::ChestBoat(WoodType::Bamboo),
    ]),
    ticks: 1200,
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
