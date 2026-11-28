//! Spec 4.4.7, 4.4.14 (L1681-L1692)(L1751): expected rows 54.
//!
//! Kinds: ShortGrass, Fern, TallGrass, LargeFern, DeadBush, Bush,
//! FireflyBush, ShortDryGrass, TallDryGrass, Wildflowers, LeafLitter,
//! `Flower(f)` for the 13 `SmallFlower`s, `TallFlower(f)` for the 4
//! `TallFlower`s, Cactus, CactusFlower, SweetBerryBush, Vine, LilyPad,
//! Seagrass, TallSeagrass, Kelp, KelpPlant, Cocoa, SugarCane,
//! BrownMushroom, RedMushroom, the three huge mushroom blocks, `Crop(c)`
//! for the 4 `CropKind`s, PumpkinStem, MelonStem, Pumpkin, CarvedPumpkin,
//! JackOLantern, Melon. Crops, stems, Sweet Berry Bush, Cocoa, Tall
//! Seagrass, and Kelp Plant have no item (seeds, food, and other items
//! place them).
//! Seagrass and Kelp always hold water (`fluid`, R80).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, CropKind, Flammability,
  FluidKind, FoodKind, ItemKind, PropertyKey, PropertySpec, SeedKind,
  SmallFlower, StateFlags, TallFlower, TintKind, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Plants that burn (L2045, L1492): 60 / 100 for grasses, ferns,
/// flowers, and dead bush. Cross-shaped, no collision, and washed away
/// by fluids (L1683, L1862).
const BURNING_PLANT: BlockRow = BlockRow {
  flammability: Some(Flammability::PLANTS),
  ..BlockRow::PLANT
};

/// The plants, flowers, crops, stems, and pumpkin family of Spec 4.4.7
/// and 4.4.14, one row per block.
pub(crate) const PLANTS_AND_CROPS: &[BlockRow] = &[
  // [L1687][L1683][L6050] Short Grass 0 hardness; resistance APPROX.
  // Shears give itself, else 12.5 percent Wheat Seeds (L1687).
  BlockRow {
    kind: BlockKind::ShortGrass,
    name: "short_grass",
    display_name: "Short Grass",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    tint: TintKind::Grass,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::ShortGrass),
      sheared_count: 1,
      otherwise: ItemKind::Seeds(SeedKind::Wheat),
      chance: 0.125,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1683][L6050] Fern 0 hardness; resistance APPROX.
  // Shears give itself, else 12.5 percent Wheat Seeds (L1687).
  BlockRow {
    kind: BlockKind::Fern,
    name: "fern",
    display_name: "Fern",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    tint: TintKind::Grass,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Fern),
      sheared_count: 1,
      otherwise: ItemKind::Seeds(SeedKind::Wheat),
      chance: 0.125,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1683][L6050] Tall Grass, two blocks; resistance APPROX.
  // Shears give 2 Short Grass (L1687). Without shears the Wheat Seeds
  // chance 0.125 and count 1 are APPROX (the spec gives neither).
  BlockRow {
    kind: BlockKind::TallGrass,
    name: "tall_grass",
    display_name: "Tall Grass",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    tint: TintKind::Grass,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::ShortGrass),
      sheared_count: 2,
      otherwise: ItemKind::Seeds(SeedKind::Wheat),
      chance: 0.125,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1683][L6050] Large Fern, two blocks; resistance APPROX.
  // Shears give 2 Fern (L1687). Without shears the Wheat Seeds chance
  // 0.125 and count 1 are APPROX (the spec gives neither).
  BlockRow {
    kind: BlockKind::LargeFern,
    name: "large_fern",
    display_name: "Large Fern",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    tint: TintKind::Grass,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Fern),
      sheared_count: 2,
      otherwise: ItemKind::Seeds(SeedKind::Wheat),
      chance: 0.125,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1683] Dead Bush 0 hardness; resistance APPROX. Shears give
  // itself, else Sticks; the count 1 and chance 1.0 are APPROX.
  BlockRow {
    kind: BlockKind::DeadBush,
    name: "dead_bush",
    display_name: "Dead Bush",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::DeadBush),
      sheared_count: 1,
      otherwise: ItemKind::Stick,
      chance: 1.0,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1683][L1492] Bush: 0 hardness, burns 60 / 100, replaceable
  // (L1792). APPROX: resistance 0, grass tint; only shears drop it
  // (L1687 lists it with the plants marked "shears").
  BlockRow {
    kind: BlockKind::Bush,
    name: "bush",
    display_name: "Bush",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    tint: TintKind::Grass,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Bush),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::Bush),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1735][L1492] Firefly Bush: 0 hardness, light 2, burns
  // 60 / 100. APPROX: resistance 0; it drops itself.
  BlockRow {
    kind: BlockKind::FireflyBush,
    name: "firefly_bush",
    display_name: "Firefly Bush",
    hardness: 0.0,
    resistance: 0.0,
    light: 2,
    ..BURNING_PLANT
  },
  // [L1687][L1683][L1492] Short Dry Grass: 0 hardness, burns 60 / 100,
  // replaceable (L1792); shears only (L1687). Resistance APPROX.
  BlockRow {
    kind: BlockKind::ShortDryGrass,
    name: "short_dry_grass",
    display_name: "Short Dry Grass",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::ShortDryGrass),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::ShortDryGrass),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1683][L1492] Tall Dry Grass: one block (only tall grass
  // and large fern are 2 tall, L1687), burns 60 / 100, replaceable
  // (L1792); shears only (L1687). Resistance APPROX.
  BlockRow {
    kind: BlockKind::TallDryGrass,
    name: "tall_dry_grass",
    display_name: "Tall Dry Grass",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::TallDryGrass),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::TallDryGrass),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1685][L1520][L1492] Wildflowers: 1 to 4 per block, drops equal
  // the amount; burns 60 / 100. APPROX: resistance 0, flat 1-pixel
  // outline (the carpet shape) without collision.
  BlockRow {
    kind: BlockKind::Wildflowers,
    name: "wildflowers",
    display_name: "Wildflowers",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Carpet,
    properties: PropertySpec::FLOWER_BED,
    collision: CollisionRule::Empty,
    loot: BlockLoot::Amount {
      key: PropertyKey::FlowerAmount,
    },
    ..BURNING_PLANT
  },
  // [L1685][L1520][L1492] Leaf Litter: 1 to 4 segments, drops equal the
  // amount; burns 60 / 100; replaceable (L1792). APPROX: resistance
  // 0, flat 1-pixel outline (the carpet shape) without collision.
  BlockRow {
    kind: BlockKind::LeafLitter,
    name: "leaf_litter",
    display_name: "Leaf Litter",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Carpet,
    properties: PropertySpec::LEAF_LITTER,
    collision: CollisionRule::Empty,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    loot: BlockLoot::Amount {
      key: PropertyKey::SegmentAmount,
    },
    ..BURNING_PLANT
  },
  // [L1685][L1683] Dandelion 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::Dandelion),
    name: "dandelion",
    display_name: "Dandelion",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Poppy 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::Poppy),
    name: "poppy",
    display_name: "Poppy",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Blue Orchid 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::BlueOrchid),
    name: "blue_orchid",
    display_name: "Blue Orchid",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Allium 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::Allium),
    name: "allium",
    display_name: "Allium",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Azure Bluet 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::AzureBluet),
    name: "azure_bluet",
    display_name: "Azure Bluet",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Red Tulip 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::RedTulip),
    name: "red_tulip",
    display_name: "Red Tulip",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Orange Tulip 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::OrangeTulip),
    name: "orange_tulip",
    display_name: "Orange Tulip",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] White Tulip 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::WhiteTulip),
    name: "white_tulip",
    display_name: "White Tulip",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Pink Tulip 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::PinkTulip),
    name: "pink_tulip",
    display_name: "Pink Tulip",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Oxeye Daisy 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::OxeyeDaisy),
    name: "oxeye_daisy",
    display_name: "Oxeye Daisy",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Cornflower 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::Cornflower),
    name: "cornflower",
    display_name: "Cornflower",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Lily of the Valley 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::LilyOfTheValley),
    name: "lily_of_the_valley",
    display_name: "Lily of the Valley",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L2853] Golden Dandelion 0 hardness; resistance APPROX.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::GoldenDandelion),
    name: "golden_dandelion",
    display_name: "Golden Dandelion",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Sunflower, two blocks; drops from the lower half
  // only (L1685). Resistance APPROX.
  BlockRow {
    kind: BlockKind::TallFlower(TallFlower::Sunflower),
    name: "sunflower",
    display_name: "Sunflower",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    loot: BlockLoot::LowerHalf,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Lilac, two blocks; lower half drops. Resistance
  // APPROX.
  BlockRow {
    kind: BlockKind::TallFlower(TallFlower::Lilac),
    name: "lilac",
    display_name: "Lilac",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    loot: BlockLoot::LowerHalf,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Rose Bush, two blocks; lower half drops. Resistance
  // APPROX.
  BlockRow {
    kind: BlockKind::TallFlower(TallFlower::RoseBush),
    name: "rose_bush",
    display_name: "Rose Bush",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    loot: BlockLoot::LowerHalf,
    ..BURNING_PLANT
  },
  // [L1685][L1683] Peony, two blocks; lower half drops. Resistance
  // APPROX.
  BlockRow {
    kind: BlockKind::TallFlower(TallFlower::Peony),
    name: "peony",
    display_name: "Peony",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    loot: BlockLoot::LowerHalf,
    ..BURNING_PLANT
  },
  // [L1687][L1683] Cactus: age 0 to 15; random ticks (L1508). Not a
  // full shape, so opacity 0. Resistance APPROX.
  BlockRow {
    kind: BlockKind::Cactus,
    name: "cactus",
    display_name: "Cactus",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Cactus,
    properties: PropertySpec::AGE_15,
    opacity: 0,
    flags: StateFlags::RANDOM_TICKS,
    ..BlockRow::SOLID
  },
  // [L1687][L1683][L1492] Cactus Flower: 0 hardness, burns 60 / 100;
  // it drops itself. Resistance APPROX.
  BlockRow {
    kind: BlockKind::CactusFlower,
    name: "cactus_flower",
    display_name: "Cactus Flower",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1687][L1492][L1508] Sweet Berry Bush: age 0 to 3, 2 or 3 berries
  // when ripe; burns 60 / 100. APPROX: resistance 0; one berry
  // before ripe (the Crop rule). No item: Sweet Berries place it.
  BlockRow {
    kind: BlockKind::SweetBerryBush,
    name: "sweet_berry_bush",
    display_name: "Sweet Berry Bush",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::AGE_3,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 3,
      crop: ItemKind::Food(FoodKind::SweetBerries),
      ripe_min: 2,
      ripe_max: 3,
      seed: None,
      seed_min: 0,
      seed_max: 0,
      rare: None,
    },
    ..BURNING_PLANT
  },
  // [L1687][L1491][L1779] Vine: climbable, shears only, burns
  // 15 / 100, axe; replaceable (L1792); grows (L1769). APPROX:
  // hardness 0 and resistance 0 (L1683), foliage tint.
  BlockRow {
    kind: BlockKind::Vine,
    name: "vine",
    display_name: "Vine",
    hardness: 0.0,
    resistance: 0.0,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Vine,
    properties: PropertySpec::VINE,
    flammability: Some(Flammability::TNT),
    flags: StateFlags::REPLACEABLE
      .union(StateFlags::CLIMBABLE)
      .union(StateFlags::RANDOM_TICKS)
      .union(StateFlags::WASHABLE),
    tint: TintKind::Foliage,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Vine),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::Vine),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1561][L1683] Lily Pad: 14 wide, flat, on water; drops itself.
  // APPROX: hardness 0, resistance 0.
  BlockRow {
    kind: BlockKind::LilyPad,
    name: "lily_pad",
    display_name: "Lily Pad",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::LilyPad,
    ..BlockRow::PLANT
  },
  // [L1687][L870] Seagrass: always under water, shears only,
  // replaceable (L1792). APPROX: hardness 0, resistance 0.
  BlockRow {
    kind: BlockKind::Seagrass,
    name: "seagrass",
    display_name: "Seagrass",
    hardness: 0.0,
    resistance: 0.0,
    fluid: Some(FluidKind::Water),
    flags: StateFlags::REPLACEABLE,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Seagrass),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::Seagrass),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1687][L870] Tall Seagrass: two blocks, under water, replaceable
  // (L1792). APPROX: hardness 0, resistance 0; shears give 2
  // Seagrass, as tall grass gives 2 of its short form. No item.
  BlockRow {
    kind: BlockKind::TallSeagrass,
    name: "tall_seagrass",
    display_name: "Tall Seagrass",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::TALL_PLANT,
    fluid: Some(FluidKind::Water),
    flags: StateFlags::REPLACEABLE,
    item_stack: None,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Seagrass),
      sheared_count: 2,
      otherwise: ItemKind::Block(BlockKind::Seagrass),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1687][L870][L1520] Kelp: the tip, age 0 to 25, under water,
  // grows (L1769); drops itself. APPROX: hardness 0, resistance 0.
  BlockRow {
    kind: BlockKind::Kelp,
    name: "kelp",
    display_name: "Kelp",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::AGE_25,
    fluid: Some(FluidKind::Water),
    flags: StateFlags::RANDOM_TICKS,
    ..BlockRow::PLANT
  },
  // [L870][L1687] Kelp Plant: the stalk below the tip, under water;
  // drops Kelp. APPROX: name, hardness 0, resistance 0. No item.
  BlockRow {
    kind: BlockKind::KelpPlant,
    name: "kelp_plant",
    display_name: "Kelp Plant",
    hardness: 0.0,
    resistance: 0.0,
    fluid: Some(FluidKind::Water),
    flags: StateFlags::NONE,
    item_stack: None,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Kelp),
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1687][L1779][L808] Cocoa: age 0 to 2 on a jungle log, 3 Cocoa
  // Beans when ripe; axe. APPROX: hardness 0 and resistance 0
  // (L1683), pod sizes, one bean before ripe. No item: Cocoa Beans
  // place it.
  BlockRow {
    kind: BlockKind::Cocoa,
    name: "cocoa",
    display_name: "Cocoa",
    hardness: 0.0,
    resistance: 0.0,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Cocoa,
    properties: PropertySpec::COCOA,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 2,
      crop: ItemKind::CocoaBeans,
      ripe_min: 3,
      ripe_max: 3,
      seed: None,
      seed_min: 0,
      seed_max: 0,
      rare: None,
    },
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Sugar Cane: age 0 to 15; random ticks (L1508).
  // Resistance APPROX.
  BlockRow {
    kind: BlockKind::SugarCane,
    name: "sugar_cane",
    display_name: "Sugar Cane",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::AGE_15,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Brown Mushroom: light 1; random spread (L1508).
  // Resistance APPROX.
  BlockRow {
    kind: BlockKind::BrownMushroom,
    name: "brown_mushroom",
    display_name: "Brown Mushroom",
    hardness: 0.0,
    resistance: 0.0,
    light: 1,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Red Mushroom: random spread (L1508). Resistance
  // APPROX.
  BlockRow {
    kind: BlockKind::RedMushroom,
    name: "red_mushroom",
    display_name: "Red Mushroom",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1687][L1779] Brown Mushroom Block 0.2 / 0.2, axe; 0 to 2 Brown
  // Mushrooms. APPROX name (L1687 says "Huge Mushroom blocks").
  BlockRow {
    kind: BlockKind::BrownMushroomBlock,
    name: "brown_mushroom_block",
    display_name: "Brown Mushroom Block",
    hardness: 0.2,
    resistance: 0.2,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::MUSHROOM_BLOCK,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::BrownMushroom),
      min: 0,
      max: 2,
    },
    ..BlockRow::SOLID
  },
  // [L1687][L1779] Red Mushroom Block 0.2 / 0.2, axe; 0 to 2 Red
  // Mushrooms. APPROX name (L1687 says "Huge Mushroom blocks").
  BlockRow {
    kind: BlockKind::RedMushroomBlock,
    name: "red_mushroom_block",
    display_name: "Red Mushroom Block",
    hardness: 0.2,
    resistance: 0.2,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::MUSHROOM_BLOCK,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::RedMushroom),
      min: 0,
      max: 2,
    },
    ..BlockRow::SOLID
  },
  // [L1687][L1779] Mushroom Stem 0.2 / 0.2, axe. APPROX: name, and it
  // drops nothing (L1687 names no mushroom for a stem).
  BlockRow {
    kind: BlockKind::MushroomStem,
    name: "mushroom_stem",
    display_name: "Mushroom Stem",
    hardness: 0.2,
    resistance: 0.2,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::MUSHROOM_BLOCK,
    loot: BlockLoot::Nothing,
    ..BlockRow::SOLID
  },
  // [L1689][L1690] Wheat: age 0 to 7. Seeds below age 7, Wheat at age
  // 7 (L1690). APPROX: count 1 at age 7 plus 0 to 3 seeds, so a field
  // can replant itself (the spec gives no ripe seed count).
  // Resistance APPROX. No item.
  BlockRow {
    kind: BlockKind::Crop(CropKind::Wheat),
    name: "wheat",
    display_name: "Wheat",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Crop,
    properties: PropertySpec::AGE_7,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 7,
      crop: ItemKind::Wheat,
      ripe_min: 1,
      ripe_max: 1,
      seed: Some(ItemKind::Seeds(SeedKind::Wheat)),
      seed_min: 0,
      seed_max: 3,
      rare: None,
    },
    ..BlockRow::PLANT
  },
  // [L1689][L1690] Carrots: age 0 to 7; 1 plus fortune, always (L1690).
  // Resistance APPROX. No item.
  BlockRow {
    kind: BlockKind::Crop(CropKind::Carrots),
    name: "carrots",
    display_name: "Carrots",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Crop,
    properties: PropertySpec::AGE_7,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 7,
      crop: ItemKind::Food(FoodKind::Carrot),
      ripe_min: 1,
      ripe_max: 1,
      seed: None,
      seed_min: 0,
      seed_max: 0,
      rare: None,
    },
    ..BlockRow::PLANT
  },
  // [L1689][L1690] Potatoes: age 0 to 7; 1 plus fortune, always; an extra
  // Poisonous Potato at 2 percent. Resistance APPROX. No item.
  BlockRow {
    kind: BlockKind::Crop(CropKind::Potatoes),
    name: "potatoes",
    display_name: "Potatoes",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Crop,
    properties: PropertySpec::AGE_7,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 7,
      crop: ItemKind::Food(FoodKind::Potato),
      ripe_min: 1,
      ripe_max: 1,
      seed: None,
      seed_min: 0,
      seed_max: 0,
      rare: Some((ItemKind::Food(FoodKind::PoisonousPotato), 0.02)),
    },
    ..BlockRow::PLANT
  },
  // [L1689][L1692] Beetroots: age 0 to 3; Beetroot Seeds drop at age 3.
  // Counts 1 (crop) and 1 (seed) are APPROX. Resistance APPROX. No item.
  BlockRow {
    kind: BlockKind::Crop(CropKind::Beetroots),
    name: "beetroots",
    display_name: "Beetroots",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Crop,
    properties: PropertySpec::AGE_3,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 3,
      crop: ItemKind::Food(FoodKind::Beetroot),
      ripe_min: 1,
      ripe_max: 1,
      seed: Some(ItemKind::Seeds(SeedKind::Beetroot)),
      seed_min: 1,
      seed_max: 1,
      rare: None,
    },
    ..BlockRow::PLANT
  },
  // [L1689][L1692] Pumpkin Stem: age 0 to 7, attached. Seed rolls are
  // APPROX (README). Resistance APPROX. No item.
  BlockRow {
    kind: BlockKind::PumpkinStem,
    name: "pumpkin_stem",
    display_name: "Pumpkin Stem",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Stem,
    properties: PropertySpec::AGE_7,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Stem {
      seed: ItemKind::Seeds(SeedKind::Pumpkin),
    },
    ..BlockRow::PLANT
  },
  // [L1689][L1692] Melon Stem: age 0 to 7, attached. Seed rolls are
  // APPROX (README). Resistance APPROX. No item.
  BlockRow {
    kind: BlockKind::MelonStem,
    name: "melon_stem",
    display_name: "Melon Stem",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Stem,
    properties: PropertySpec::AGE_7,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Stem {
      seed: ItemKind::Seeds(SeedKind::Melon),
    },
    ..BlockRow::PLANT
  },
  // [L1687][L1751][L1779] Pumpkin 1 / 1; drops itself; axe.
  BlockRow {
    kind: BlockKind::Pumpkin,
    name: "pumpkin",
    display_name: "Pumpkin",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1751][L1779] Carved Pumpkin 1 / 1; drops itself; axe.
  BlockRow {
    kind: BlockKind::CarvedPumpkin,
    name: "carved_pumpkin",
    display_name: "Carved Pumpkin",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1751][L1725][L1779] Jack o'Lantern 1 / 1; light 15; axe.
  BlockRow {
    kind: BlockKind::JackOLantern,
    name: "jack_o_lantern",
    display_name: "Jack o'Lantern",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Axe),
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1687][L1779] Melon 1 / 1; drops 3 to 7 Melon Slices; axe.
  BlockRow {
    kind: BlockKind::Melon,
    name: "melon",
    display_name: "Melon",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Axe),
    loot: BlockLoot::Item {
      item: ItemKind::Food(FoodKind::MelonSlice),
      min: 3,
      max: 7,
    },
    ..BlockRow::SOLID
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
