//! Spec 4.4.7, 4.4.14 (L1681-L1692)(L1751): expected rows 57 (R238 adds
//! the three water-life rows).
//!
//! Kinds: ShortGrass, Fern, TallGrass, LargeFern, DeadBush, Bush,
//! FireflyBush, ShortDryGrass, TallDryGrass, Wildflowers, LeafLitter,
//! `Flower(f)` for the 15 `SmallFlower`s, `TallFlower(f)` for the 4
//! `TallFlower`s, Cactus, CactusFlower, SweetBerryBush, Vine, LilyPad,
//! SeaPickle, TurtleEgg, Frogspawn (R238), Seagrass, TallSeagrass, Kelp,
//! KelpPlant, Cocoa, SugarCane, the six vine kinds of R251 (Cave Vines,
//! Weeping Vines, and Twisting Vines, each with its plant),
//! BrownMushroom, RedMushroom, the three huge mushroom blocks, the five
//! kinds of R252 (Small Dripleaf, Big Dripleaf and its Stem, Chorus Plant,
//! and Chorus Flower), `Crop(c)` for the 5 `CropKind`s, PumpkinStem,
//! MelonStem, Pumpkin, CarvedPumpkin, JackOLantern, Melon. Crops, stems,
//! Sweet Berry Bush, Cocoa, Tall Seagrass, and Kelp Plant have no item
//! (seeds, food, and other items place them).
//! Seagrass and Kelp always hold water (`fluid`, R80).
//! R253 adds the Dried Ghast, a cube with a hydration state 0 to 3.
//! R256 adds the Nether Wart plant, `Crop(CropKind::NetherWart)`, which
//! the Nether Wart item places on Soul Sand.
//! R259 adds the Wither Rose, the fifteenth `SmallFlower`.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, CropKind, Flammability,
  FluidKind, FoodKind, FortuneRule, ItemKind, PropertyKey, PropertySpec,
  SeedKind, SilkRule, SmallFlower, StateFlags, TallFlower, TintKind,
  ToolKind,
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
  // Shears give itself, else 12.5 percent Wheat Seeds, plus the bonus of
  // Fortune (L1687).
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
    fortune: FortuneRule::Adds { most: None },
    ..BURNING_PLANT
  },
  // [L1687][L1683][L6050] Fern 0 hardness; resistance APPROX.
  // Shears give itself, else 12.5 percent Wheat Seeds, plus the bonus of
  // Fortune (L1687).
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
    fortune: FortuneRule::Adds { most: None },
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
  // [L1685][L1492] Pink Petals: a flower bed of 1 to 4 petals, drops one per
  // petal, burns 60 / 100 (L1492). As Wildflowers (R225).
  BlockRow {
    kind: BlockKind::PinkPetals,
    name: "pink_petals",
    display_name: "Pink Petals",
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
  // [L1687][L1492][L2045] Red Shrub: 60 / 100, replaceable, shears drop
  // it, as Bush (L1687). APPROX: resistance 0 and grass tint, as Bush.
  BlockRow {
    kind: BlockKind::RedShrub,
    name: "red_shrub",
    display_name: "Red Shrub",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    tint: TintKind::Grass,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::RedShrub),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::RedShrub),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BURNING_PLANT
  },
  // [L1679][L1683] Azalea: a plant on vegetation ground or clay (L1683).
  // Hardness 0 and resistance 0 are APPROX, as the spec gives none; burns
  // 30 / 60 (L1487, L2040; R572). Its azalea tree is not built.
  BlockRow {
    kind: BlockKind::Azalea,
    name: "azalea",
    display_name: "Azalea",
    hardness: 0.0,
    resistance: 0.0,
    flammability: Some(Flammability::LEAVES),
    ..BlockRow::PLANT
  },
  // [L1679][L1683] Flowering Azalea: as Azalea (R218).
  BlockRow {
    kind: BlockKind::FloweringAzalea,
    name: "flowering_azalea",
    display_name: "Flowering Azalea",
    hardness: 0.0,
    resistance: 0.0,
    flammability: Some(Flammability::LEAVES),
    ..BlockRow::PLANT
  },
  // [L1685][L2045] Open Eyeblossom: a small flower, the night form, burns
  // 60 / 100 (L2045). It has no stew effect (L1685). Opening and closing
  // with the time of day is not built (R225). Hardness 0 is APPROX.
  BlockRow {
    kind: BlockKind::OpenEyeblossom,
    name: "open_eyeblossom",
    display_name: "Open Eyeblossom",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1685][L2045] Closed Eyeblossom: the day form, as the Open form (R225).
  BlockRow {
    kind: BlockKind::ClosedEyeblossom,
    name: "closed_eyeblossom",
    display_name: "Closed Eyeblossom",
    hardness: 0.0,
    resistance: 0.0,
    ..BURNING_PLANT
  },
  // [L1687][L1792][L2040] Hanging Roots: a plant that hangs from the block
  // above (R224), replaceable (L1792), burns 30 / 60 (L2040). Hardness and
  // resistance 0 are APPROX: the spec gives none. Rooted Dirt drops it
  // (L1794).
  BlockRow {
    kind: BlockKind::HangingRoots,
    name: "hanging_roots",
    display_name: "Hanging Roots",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingPlant,
    flammability: Some(Flammability { ignite: 30, burn: 60 }),
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1687][L2045] Spore Blossom: a narrow flower hung from the block above
  // (R224), burns 60 / 100 (L2045). Hardness and resistance 0 are APPROX.
  BlockRow {
    kind: BlockKind::SporeBlossom,
    name: "spore_blossom",
    display_name: "Spore Blossom",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingBlossom,
    flammability: Some(Flammability { ignite: 60, burn: 100 }),
    ..BlockRow::PLANT
  },
  // [L1493][L2048] Pale Hanging Moss: a moss that hangs from the block above
  // (R224), burns 5 / 100 (L2048). Hardness and resistance 0 are APPROX.
  BlockRow {
    kind: BlockKind::PaleHangingMoss,
    name: "pale_hanging_moss",
    display_name: "Pale Hanging Moss",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingPlant,
    flammability: Some(Flammability { ignite: 5, burn: 100 }),
    ..BlockRow::PLANT
  },
  // [L1687][L1759] Crimson Fungus: a plant. Its ground is APPROX (the
  // spec gives no rule). Hardness 0 is APPROX. Not replaceable (L1683).
  BlockRow {
    kind: BlockKind::CrimsonFungus,
    name: "crimson_fungus",
    display_name: "Crimson Fungus",
    hardness: 0.0,
    resistance: 0.0,
    ..BlockRow::PLANT
  },
  // [L1687][L1759] Warped Fungus: as Crimson Fungus (R218).
  BlockRow {
    kind: BlockKind::WarpedFungus,
    name: "warped_fungus",
    display_name: "Warped Fungus",
    hardness: 0.0,
    resistance: 0.0,
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Crimson Roots: replaceable (L1683), hardness 0 APPROX.
  BlockRow {
    kind: BlockKind::CrimsonRoots,
    name: "crimson_roots",
    display_name: "Crimson Roots",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Warped Roots: as Crimson Roots (R218).
  BlockRow {
    kind: BlockKind::WarpedRoots,
    name: "warped_roots",
    display_name: "Warped Roots",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Nether Sprouts, named "Sprouts" by the spec: replaceable
  // (L1683), hardness 0 APPROX.
  BlockRow {
    kind: BlockKind::NetherSprouts,
    name: "nether_sprouts",
    display_name: "Nether Sprouts",
    hardness: 0.0,
    resistance: 0.0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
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
  // [L1685][L1683] Torchflower 0 hardness; resistance APPROX. Its stew
  // effect (L1685) and its seed crop (L1692) are not built (R206).
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::Torchflower),
    name: "torchflower",
    display_name: "Torchflower",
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
  // [L1685][L2045][L1683] Wither Rose 0 hardness; resistance APPROX.
  // Flammable 60 / 100 (L2045). Light 0 (APPROX: no light is named). It
  // drops itself (APPROX: no drop is named). It sits on dirt-type ground,
  // Netherrack, Soul Sand, or Soul Soil (L1685, L1793), per support_ok
  // (R259). A gap, not built: its harm to creatures that touch it (L1685).
  // No growth is named for it, so none is built.
  BlockRow {
    kind: BlockKind::Flower(SmallFlower::WitherRose),
    name: "wither_rose",
    display_name: "Wither Rose",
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
    // CSV (textures/minecraft_mining_data.csv): hardness 0.4.
    hardness: 0.4,
    resistance: 0.0,
    model: BlockModel::Cactus,
    properties: PropertySpec::AGE_15,
    opacity: 0,
    flags: StateFlags::RANDOM_TICKS,
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
  // [L1687][L1491] Glow Lichen: a multi-face light of 7 (L1687) that
  // attaches to a solid face, and burns 15 / 100 (L1491). Only shears give
  // it, as they do the Vine, which L1687 marks in the same way (R675).
  // Hardness and resistance 0.2 are APPROX (R225). Its faces use the vine's
  // shape.
  BlockRow {
    kind: BlockKind::GlowLichen,
    name: "glow_lichen",
    display_name: "Glow Lichen",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Vine,
    properties: PropertySpec::VINE,
    light: 7,
    flammability: Some(Flammability {
      ignite: 15,
      burn: 100,
    }),
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::GlowLichen),
      sheared_count: 1,
      otherwise: ItemKind::Block(BlockKind::GlowLichen),
      chance: 0.0,
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1588][L1792] Resin Clump: a multi-face bit that drops itself (L1588),
  // replaceable (L1792). Resistance 0.2 is APPROX (R225).
  // CSV (textures/minecraft_mining_data.csv): hardness 0.0.
  BlockRow {
    kind: BlockKind::ResinClump,
    name: "resin_clump",
    display_name: "Resin Clump",
    // CSV (textures/minecraft_mining_data.csv): hardness 0.0.
    hardness: 0.0,
    resistance: 0.2,
    model: BlockModel::Vine,
    properties: PropertySpec::VINE,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1752][L1780] Sculk Vein 0.2, hoe. It drops nothing, and itself with
  // Silk Touch, as the Sculk (R675; APPROX for the vein, which the owner's
  // report names without a drop). APPROX: no experience, as neither the
  // report nor the spec gives a figure for it. APPROX: resistance 0.2
  // (only the hardness is stated). It lies on any of the six faces of its
  // cell (R680), and a catalyst lays it (`sculk.rs` of haiku_world, R679).
  // APPROX (R680): it gives way to a block, as the other two that lie on
  // faces do, though the list of L1792 does not name it. A floor on which a
  // catalyst laid it could not be built on otherwise, and sand that falls
  // on it would break.
  BlockRow {
    kind: BlockKind::SculkVein,
    name: "sculk_vein",
    display_name: "Sculk Vein",
    hardness: 0.2,
    resistance: 0.2,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::Multiface,
    properties: PropertySpec::SCULK_VEIN,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    loot: BlockLoot::Nothing,
    ..BlockRow::PLANT
  },
  // [L1669][L1687][L817] Shelf Mushroom: hardness 0, a plant (L1669). It
  // grows on poplar logs (L817, L819). The spec names no face, so the four
  // sides only, not the top, is the R226 choice (APPROX). The top is never
  // set: the Vine arm of `placement` (crates/world/src/block_updates.rs)
  // refuses a placement that would set Up on a ShelfMushroom, and
  // `shelf_mushroom_attached` fails any state with Up set (R236). Not
  // flammable:
  // L1496 says everything not listed does not burn. No tool is given, so
  // hand breaks it. Resistance 0 is APPROX. Drops itself (APPROX: no drop
  // is stated). Its growth is not built.
  BlockRow {
    kind: BlockKind::ShelfMushroom,
    name: "shelf_mushroom",
    display_name: "Shelf Mushroom",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Vine,
    properties: PropertySpec::VINE,
    ..BlockRow::PLANT
  },
  // [L1687][L1491][L1779] Vine: climbable, shears only, burns
  // 15 / 100, axe; replaceable (L1792); grows (L1769). APPROX:
  // resistance 0 (L1683), foliage tint.
  // CSV (textures/minecraft_mining_data.csv): hardness 0.2.
  BlockRow {
    kind: BlockKind::Vine,
    name: "vine",
    display_name: "Vine",
    // CSV (textures/minecraft_mining_data.csv): hardness 0.2.
    hardness: 0.2,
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
  // [L1687][L1726][L1495][L1788] Cave Vines: the hanging head, with age
  // (L1687) and berries as its Lit state. Light 14 while lit, with berries
  // (L1726); light 0 unlit is APPROX (the spec names only the berried
  // light). Burns 15 / 60 (L1495). Climbable (L1788). Not replaceable
  // (L1792 does not list it). Hardness 0 is APPROX (L1683: most plants
  // have hardness 0). Resistance 0 is APPROX (none given). requires_tool
  // false and no mineable tool are APPROX (none named). Model HangingPlant
  // is APPROX (R224: its outline is the top half of the cell). Flags:
  // WASHABLE follows the "vines" of L1862 (APPROX that it covers this
  // kind); no solid, spawnable, or redstone flag is set (APPROX: none
  // named). Property
  // defaults (age 0, unlit) are APPROX (PropertySpec::CAVE_VINES). Drops
  // itself (APPROX: no drop named). Tint none (APPROX). Gaps: growth,
  // berry picking, shears to max age (L2446), and the sound (L6295).
  BlockRow {
    kind: BlockKind::CaveVines,
    name: "cave_vines",
    display_name: "Cave Vines",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingPlant,
    properties: PropertySpec::CAVE_VINES,
    light: 14,
    flammability: Some(Flammability { ignite: 15, burn: 60 }),
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1726][L2043][L1788] Cave Vines Plant: the stalk above the head, with
  // berries (L1726). Light 14 while lit, as the head (L1726). Burns 15 / 60
  // (L2043). Climbable (L1788). Hardness 0 and resistance 0 are APPROX
  // (L1683; resistance none given). Model HangingPlant is APPROX (R224).
  // The Lit default is APPROX (PropertySpec::LIT). No item (APPROX, as
  // Kelp Plant): it drops the Cave Vines head (APPROX). WASHABLE as the
  // head. Gaps: as the head.
  BlockRow {
    kind: BlockKind::CaveVinesPlant,
    name: "cave_vines_plant",
    display_name: "Cave Vines Plant",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingPlant,
    properties: PropertySpec::LIT,
    light: 14,
    flammability: Some(Flammability { ignite: 15, burn: 60 }),
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::CaveVines),
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1759][L1687][L1496][L1788] Weeping Vines: the hanging head, an
  // instant break (L1759), with age up to 25 (L1687). Hardness 0 is
  // stated. Resistance 0 is APPROX (none given). requires_tool false and no
  // mineable tool are APPROX (instant, none named). Not flammable (L1496:
  // everything not listed does not burn). Climbable (L1788). Not
  // replaceable (L1792). Model HangingPlant is APPROX (R224). Age default
  // 0 is APPROX (PropertySpec::AGE_25). WASHABLE follows L1862's "vines"
  // (APPROX, as the Cave Vines). Drops itself (APPROX: no drop named).
  // Tint none (APPROX). Gaps: growth, the shears to max age (L2446), and
  // the sound (L6295).
  BlockRow {
    kind: BlockKind::WeepingVines,
    name: "weeping_vines",
    display_name: "Weeping Vines",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingPlant,
    properties: PropertySpec::AGE_25,
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1788][L1759] Weeping Vines Plant: the stalk above the head (L1788
  // names "their plants"); its name is APPROX. Hardness 0 as the head is
  // APPROX (L1759 names the head only). Resistance 0 is APPROX. Not
  // flammable (L1496). Climbable (L1788). Model HangingPlant is APPROX
  // (R224). WASHABLE as the head. No item (APPROX, as Kelp Plant): it
  // drops Weeping Vines.
  BlockRow {
    kind: BlockKind::WeepingVinesPlant,
    name: "weeping_vines_plant",
    display_name: "Weeping Vines Plant",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::HangingPlant,
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WeepingVines),
      min: 1,
      max: 1,
    },
    ..BlockRow::PLANT
  },
  // [L1759][L1687][L1496][L1788] Twisting Vines: the standing head, an
  // instant break (L1759), with age up to 25 (L1687). Hardness 0 is
  // stated. Resistance 0 is APPROX (none given). requires_tool false and no
  // mineable tool are APPROX (instant, none named). Not flammable (L1496).
  // Climbable (L1788). Not replaceable (L1792). Stands on a solid top or
  // its own kind below (R251, APPROX: no attachment is named). Model
  // Strand is APPROX (R251). Age default 0 is APPROX
  // (PropertySpec::AGE_25). WASHABLE follows L1862's "vines" (APPROX, as
  // the Cave Vines). Drops itself (APPROX: no drop named). Tint none
  // (APPROX). Gaps: growth, the shears to max age (L2446), and the sound,
  // pitch 0.5 (L6295).
  BlockRow {
    kind: BlockKind::TwistingVines,
    name: "twisting_vines",
    display_name: "Twisting Vines",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Strand,
    properties: PropertySpec::AGE_25,
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    ..BlockRow::PLANT
  },
  // [L1788][L1759] Twisting Vines Plant: the stalk below the head (L1788
  // names "their plants"); its name is APPROX. Hardness 0 as the head is
  // APPROX (L1759 names the head only). Resistance 0 is APPROX. Not
  // flammable (L1496). Climbable (L1788). Model Strand is APPROX (R251).
  // WASHABLE as the head. No item (APPROX, as Kelp Plant): it drops
  // Twisting Vines.
  BlockRow {
    kind: BlockKind::TwistingVinesPlant,
    name: "twisting_vines_plant",
    display_name: "Twisting Vines Plant",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Strand,
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::TwistingVines),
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
  // [L1687][L870][L1561][L1734] Sea Pickle: 1 to 4 pickles, light 6, 9,
  // 12, 15 only while it holds water. The widths 4, 10, 12 are L1561.
  // APPROX: hardness 0 and resistance 0 (the plant rule, L1683); no tool
  // (L1683); drops one per pickle (the Amount loot of L1685, the spec
  // gives no pickle drop); washed away (L1862 names seagrass-type plants,
  // and this is a similar flimsy block); no collision and not solid
  // (L1561 gives an outline only); no fire odds (none named); stands on
  // a solid top (no support rule named, see block_updates.rs).
  BlockRow {
    kind: BlockKind::SeaPickle,
    name: "sea_pickle",
    display_name: "Sea Pickle",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::SEA_PICKLE,
    model: BlockModel::SeaPickle,
    loot: BlockLoot::Amount {
      key: PropertyKey::Pickles,
    },
    light: 6,
    ..BlockRow::PLANT
  },
  // [L1687][L1561] Turtle Egg: 0.5 / 0.5 (L1687), 1 to 4 eggs, three
  // hatch stages (hatch 0 to 2, L1520). APPROX: no tool (L1683); drops
  // one per egg (the Amount loot of L1685, the spec gives no egg drop);
  // no light (none is listed in L1725 to L1737); washed away (similar
  // flimsy block, L1862); no collision and not solid (L1561 gives an
  // outline only); stands on a solid top (no support rule given, see
  // block_updates.rs). Hatching is a gap.
  BlockRow {
    kind: BlockKind::TurtleEgg,
    name: "turtle_egg",
    display_name: "Turtle Egg",
    hardness: 0.5,
    resistance: 0.5,
    properties: PropertySpec::TURTLE_EGG,
    model: BlockModel::TurtleEgg,
    loot: BlockLoot::Amount {
      key: PropertyKey::Eggs,
    },
    ..BlockRow::PLANT
  },
  // [L1687][L1683] Frogspawn: a flat patch on water. APPROX: hardness 0
  // and resistance 0 (the plant rule, L1683); drops itself (no drop
  // named); no tool; a flat box 2 high with no collision (no size
  // named); no light; washed away (a similar flimsy block, L1862); placed
  // on a water source (no support rule named, the lily pad pattern of
  // L1683, see block_updates.rs). Hatching into Tadpoles is a gap
  // (L3499).
  BlockRow {
    kind: BlockKind::Frogspawn,
    name: "frogspawn",
    display_name: "Frogspawn",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Frogspawn,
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
  // Beans when ripe; axe. APPROX: resistance 0 (L1683), pod sizes, one
  // bean before ripe. No item: Cocoa Beans place it.
  // CSV (textures/minecraft_mining_data.csv): hardness 0.2.
  BlockRow {
    kind: BlockKind::Cocoa,
    name: "cocoa",
    display_name: "Cocoa",
    // CSV (textures/minecraft_mining_data.csv): hardness 0.2.
    hardness: 0.2,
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
  // [L1687][L1685][L1492][L1565][L1784] Small Dripleaf, two blocks tall
  // (L1687). Burns 60 / 100 (L1492). Its lower half drops, and the tall
  // flower rule is APPROX here (L1685). Hardness 0 is APPROX (the general
  // plant rule, L1683); resistance 0 is APPROX. requires_tool false and no
  // mineable tool are APPROX (none named). Not solid: a plant (L1565,
  // APPROX). Sword efficient by L1784 ("dripleaf blocks"), though L2485
  // lists only the Big Dripleaf at 1.5 (a conflict; L1784 kept, APPROX).
  // Model Cross is APPROX (no size given). Light 0 and no tint are APPROX.
  // WASHABLE is APPROX (the plant template). Default lower half (APPROX,
  // as the tall flowers). Gaps: growth (L1769), the vertical shift of
  // L1565, and the sounds (L6295). The halves share the side tile of the
  // cross (the top and stem pictures are not drawn, a gap).
  BlockRow {
    kind: BlockKind::SmallDripleaf,
    name: "small_dripleaf",
    display_name: "Small Dripleaf",
    hardness: 0.0,
    resistance: 0.0,
    mineable: None,
    properties: PropertySpec::TALL_PLANT,
    loot: BlockLoot::LowerHalf,
    ..BURNING_PLANT
  },
  // [L1687][L1779][L1492][L1784][L2485] Big Dripleaf, the head (L1687).
  // Its tilting platform is a gap (L1687, and the tilt values of L1537):
  // it has no tilt key and no collision. Model Cross is APPROX. Burns
  // 60 / 100 (L1492). Axe (L1779). Sword efficient at 1.5 (L1784, L2485).
  // Resistance 0 is APPROX (L1683). requires_tool false
  // CSV (textures/minecraft_mining_data.csv): hardness 0.1.
  // is APPROX (the axe tag names no required tool). It stands on a stem,
  // on vegetation ground, or on Clay (APPROX: L1793 names the tag with no
  // members; L1683 gives the azalea's Clay rule). Drops itself (APPROX).
  // Not waterlogged (L1512 names no dripleaf). Light 0, no tint, and
  // WASHABLE are APPROX. Gaps: the tilt (L1687), growth (L1769), and the
  // sounds (L6295).
  BlockRow {
    kind: BlockKind::BigDripleaf,
    name: "big_dripleaf",
    display_name: "Big Dripleaf",
    // CSV (textures/minecraft_mining_data.csv): hardness 0.1.
    hardness: 0.1,
    resistance: 0.0,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Cross,
    ..BURNING_PLANT
  },
  // [L1687][L1779][L1492][L1784][L2485] Big Dripleaf Stem, a full-height
  // cross (L1687 names it; the shape is APPROX, the R251 Strand). Burns
  // 60 / 100 (L1492). Axe (L1779). Sword efficient at 1.5 (L1784, L2485).
  // Hardness 0 and resistance 0 are APPROX (L1683). requires_tool false
  // is APPROX. It stands on a stem, on vegetation ground, or on Clay
  // (APPROX, as the head). Drops itself (APPROX). Not waterlogged (L1512).
  // Light 0, no tint, and WASHABLE are APPROX. Gaps: growth (L1769) and
  // the sounds (L6295).
  BlockRow {
    kind: BlockKind::BigDripleafStem,
    name: "big_dripleaf_stem",
    display_name: "Big Dripleaf Stem",
    hardness: 0.0,
    resistance: 0.0,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Strand,
    ..BURNING_PLANT
  },
  // [L1687][L1793][L1779][L1784][L2485][L1862] Chorus Plant: 0.4 / 0.4
  // (L1687). Drops 0 to 1 Chorus Fruit (L1687), with Silk Touch too
  // (APPROX, R675: the same line names Silk Touch where it counts, and not
  // here). Needs End Stone (L1793).
  // Axe (L1779). Sword efficient at 1.5 (L1784, L2485). Washed away by
  // fluids (L1862 names chorus plants). Not flammable: L1496 lists no
  // chorus, so it does not burn. The model ChorusPost is APPROX: a central
  // post only, since the connected arms (L6081) have no connection rule in
  // the spec. requires_tool false is APPROX (the axe tag names none). Light
  // 0, no tint, not waterlogged (L1512), and no collision (L1565, APPROX)
  // are APPROX. Support is End Stone only (L1793); a chorus plant on a
  // chorus plant is a gap. Gaps: the arms, the sound (L6295).
  BlockRow {
    kind: BlockKind::ChorusPlant,
    name: "chorus_plant",
    display_name: "Chorus Plant",
    hardness: 0.4,
    resistance: 0.4,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::ChorusPost,
    loot: BlockLoot::Item {
      item: ItemKind::Food(FoodKind::ChorusFruit),
      min: 0,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    ..BlockRow::PLANT
  },
  // [L1687][L1793][L1779][L1784][L2485] Chorus Flower: 0.4 / 0.4 (L1687).
  // Age 0 to 5 (L1687 gives five stages; the range is APPROX, AGE_5).
  // Needs End Stone (L1687, L1793). Axe (L1779). Sword efficient at 1.5
  // (L1784, L2485). Not flammable (L1496). The model Stem grows with Age
  // so the age shows (APPROX: the spec gives no shape). It drops itself,
  // as a block without a rule of its own does (L1465, R675). Washed away is
  // APPROX (L1862 names chorus plants). requires_tool false, light 0, and
  // no tint are APPROX. Gaps: growth and the End Stone rule (L1687),
  // the sound (L6295), and the dead form (the pack's chorus_flower_dead
  // file is not drawn, as no state is dead).
  BlockRow {
    kind: BlockKind::ChorusFlower,
    name: "chorus_flower",
    display_name: "Chorus Flower",
    hardness: 0.4,
    resistance: 0.4,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Stem,
    properties: PropertySpec::AGE_5,
    ..BlockRow::PLANT
  },
  // [L1689][L1690] Wheat: age 0 to 7. Seeds below age 7, Wheat at age
  // 7 (L1690). APPROX: count 1 at age 7 plus 0 to 3 seeds, so a field
  // can replant itself (the spec gives no ripe seed count). Fortune adds
  // seeds (L1467 names crops; APPROX that it is the seeds).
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
    fortune: FortuneRule::Adds { most: None },
    ..BlockRow::PLANT
  },
  // [L1689][L1690] Carrots: age 0 to 7; 1 plus fortune, always (L1690).
  // APPROX: the bonus of Fortune is for ripe ones only (`Content::loot`).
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
    fortune: FortuneRule::Adds { most: None },
    ..BlockRow::PLANT
  },
  // [L1689][L1690] Potatoes: age 0 to 7; 1 plus fortune, always; an extra
  // Poisonous Potato at 2 percent. APPROX: the bonus as for Carrots.
  // Resistance APPROX. No item.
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
    fortune: FortuneRule::Adds { most: None },
    ..BlockRow::PLANT
  },
  // [L1689][L1692] Beetroots: age 0 to 3; Beetroot Seeds drop at age 3.
  // Counts 1 (crop) and 1 (seed) are APPROX. Fortune adds seeds, as for
  // Wheat (APPROX). Resistance APPROX. No item.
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
    fortune: FortuneRule::Adds { most: None },
    ..BlockRow::PLANT
  },
  // [L1687][L1793] Nether Wart (R256): age 0 to 3, planted on Soul Sand
  // only (L1793), not farmland. Harvest at age 3 drops 2 to 4 Nether Wart
  // (L1687). APPROX: one Nether Wart below age 3 (the crop loot rule with
  // no seed). APPROX: hardness 0 (L1683 gives most plants 0), resistance
  // 0, and the cross model of the other crops (no shape is given). APPROX:
  // light 0, no flammability (L2045 does not list it), no tool for drops,
  // no tint, the spawn and redstone flags at their defaults. Not solid, as
  // plants have no collision (L1683). APPROX: washable, as a flimsy plant
  // (L1862). APPROX: default age 0 (L1687 gives the range only). No block
  // item: the Nether Wart item places it. APPROX: the growth chance and the
  // bone meal of L1690 are reused, though L1690 names crops only. Its two
  // light rules are not: the plant needs no light (R572, `crop` in the
  // random ticks of haiku_world). Gaps: the stage pictures (stage 3 is
  // not in the pack, and no crop draws its pack stages), fortune (L1687
  // names none), the sounds (L6285, L6295), the brewing use (L2963, built
  // in R402 as a brewing reagent),
  // the Nether fortress chest (L1340), villager trades (L3747), and the Red
  // Nether Bricks craft (L2841, needs the Nether Brick item, R206).
  BlockRow {
    kind: BlockKind::Crop(CropKind::NetherWart),
    name: "nether_wart",
    display_name: "Nether Wart",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Crop,
    properties: PropertySpec::AGE_3,
    flags: StateFlags::RANDOM_TICKS.union(StateFlags::WASHABLE),
    item_stack: None,
    loot: BlockLoot::Crop {
      ripe_age: 3,
      crop: ItemKind::NetherWart,
      ripe_min: 2,
      ripe_max: 4,
      seed: None,
      seed_min: 0,
      seed_max: 0,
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
    properties: PropertySpec::HORIZONTAL_FACING,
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
    properties: PropertySpec::HORIZONTAL_FACING,
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Axe),
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1687][L1779] Melon 1 / 1; drops 3 to 7 Melon Slices, plus the bonus
  // of Fortune; axe. APPROX: never more than 9, the slices a Melon is made
  // of (L2843), or placing and breaking one would make slices from nothing.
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
    fortune: FortuneRule::Adds { most: Some(9) },
    ..BlockRow::SOLID
  },
  // [L1687][L1520][L1810] Dried Ghast: hydration 0 to 3 (L1520), given as
  // "dry, hydration 0 to 3, becomes a ghast when fully hydrated" (L1687).
  // Its rules are inferred (L1810), so the default hydration 0 is APPROX
  // (`PropertySpec::DRIED_GHAST`, R253). APPROX: hardness and resistance 0,
  // as the general plant rule for a value the spec does not give (L1683),
  // and no tool, as no list names it (L1779 to L1782). APPROX: a full cube
  // (`BlockModel::Cube`, R253) with the SOLID flags, opacity 15, no light,
  // no flammability, and a drop of itself, as the spec names no drop.
  // Gaps (R253): becoming a ghast when fully hydrated (L1687), the rise of
  // hydration in water (L1810), the Stay Hydrated task (L4456), the
  // tentacle pictures (the pack's `_tentacles` files are not drawn), and the
  // ambient and transition sounds (L6276, L6295).
  BlockRow {
    kind: BlockKind::DriedGhast,
    name: "dried_ghast",
    display_name: "Dried Ghast",
    hardness: 0.0,
    resistance: 0.0,
    properties: PropertySpec::DRIED_GHAST,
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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{Content, PropertyKey};

  /// The row of `kind` in this table.
  fn row(kind: BlockKind) -> &'static BlockRow {
    PLANTS_AND_CROPS
      .iter()
      .find(|r| r.kind == kind)
      .expect("the table has a row for the kind")
  }

  #[test]
  fn r253_a_dried_ghast_is_a_cube_at_hydration_0_with_no_drop_gate() {
    let r = row(BlockKind::DriedGhast);
    assert_eq!((r.hardness, r.resistance), (0.0, 0.0), "APPROX, L1683");
    assert_eq!(r.model, BlockModel::Cube, "APPROX, R253");
    assert_eq!(r.loot, BlockLoot::Itself, "APPROX: no drop is named");
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::DriedGhast);
    assert_eq!(content.blocks.value(state, PropertyKey::Hydration), Some(0));
    let key = PropertyKey::Hydration;
    let hydrated = content.blocks.with_value(state, key, 3);
    assert_eq!(content.blocks.value(hydrated, key), Some(3));
  }

  #[test]
  fn r256_nether_wart_is_an_age_0_to_3_crop_that_drops_2_to_4() {
    let r = row(BlockKind::Crop(CropKind::NetherWart));
    assert_eq!(r.name, "nether_wart");
    assert_eq!(r.properties, PropertySpec::AGE_3, "age 0 to 3 (L1687)");
    assert_eq!(r.item_stack, None, "a crop has no block item (R256)");
    assert_eq!(
      r.loot,
      BlockLoot::Crop {
        ripe_age: 3,
        crop: ItemKind::NetherWart,
        ripe_min: 2,
        ripe_max: 4,
        seed: None,
        seed_min: 0,
        seed_max: 0,
        rare: None,
      },
      "2 to 4 at age 3 (L1687); one below it (APPROX)"
    );
  }

  #[test]
  fn r259_the_wither_rose_is_a_flammable_zero_hardness_cross_flower() {
    let r = row(BlockKind::Flower(SmallFlower::WitherRose));
    assert_eq!(r.name, "wither_rose");
    assert_eq!((r.hardness, r.resistance), (0.0, 0.0), "L1683, APPROX");
    assert_eq!(r.model, BlockModel::Cross, "a flower is a cross (L1683)");
    assert_eq!(r.flammability, Some(Flammability::PLANTS), "L2045");
    assert_eq!(r.loot, BlockLoot::Itself, "APPROX: no drop is named");
    assert_eq!(r.item_stack, Some(64), "the block item (R259)");
    assert_eq!(r.light, 0, "APPROX: no light is named");
  }
}
