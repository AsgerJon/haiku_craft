//! Spec 4.6 (L1773-L1805): expected rows 27.
//!
//! One row per tag whose `BlockTag::is_derived` is false; members are the v1
//! part of the spec's list.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::tags::block_tag_row::BlockTagRow;
use crate::{
  BlockKind, BlockTag, CopperStage, CropKind, DyeColor, LeafType, RockKind,
  SmallFlower, TallFlower, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Block tag members, one row per tag (Spec 4.6, L1773-L1805).
pub(crate) const BLOCK_TAGS: &[BlockTagRow] = &[
  // [L1784][L2485] Sword efficient: leaves, vine, pumpkins, melon, and
  // cocoa (v1).
  BlockTagRow {
    tag: BlockTag::SwordEfficient,
    members: &[
      BlockKind::Leaves(LeafType::Oak),
      BlockKind::Leaves(LeafType::Spruce),
      BlockKind::Leaves(LeafType::Birch),
      BlockKind::Leaves(LeafType::Jungle),
      BlockKind::Leaves(LeafType::Acacia),
      BlockKind::Leaves(LeafType::Cherry),
      BlockKind::Leaves(LeafType::DarkOak),
      BlockKind::Leaves(LeafType::PaleOak),
      BlockKind::Leaves(LeafType::Mangrove),
      BlockKind::Leaves(LeafType::RedPoplar),
      BlockKind::Leaves(LeafType::OrangePoplar),
      BlockKind::Leaves(LeafType::YellowPoplar),
      BlockKind::Pumpkin,
      BlockKind::CarvedPumpkin,
      BlockKind::JackOLantern,
      BlockKind::Melon,
      BlockKind::Vine,
      BlockKind::Cocoa,
    ],
  },
  // [L1784][L2446] Shears at 5: wool and carpets (v1 part).
  BlockTagRow {
    tag: BlockTag::ShearsEfficient,
    members: &[
      BlockKind::Wool(DyeColor::White),
      BlockKind::Wool(DyeColor::Orange),
      BlockKind::Wool(DyeColor::Magenta),
      BlockKind::Wool(DyeColor::LightBlue),
      BlockKind::Wool(DyeColor::Yellow),
      BlockKind::Wool(DyeColor::Lime),
      BlockKind::Wool(DyeColor::Pink),
      BlockKind::Wool(DyeColor::Gray),
      BlockKind::Wool(DyeColor::LightGray),
      BlockKind::Wool(DyeColor::Cyan),
      BlockKind::Wool(DyeColor::Purple),
      BlockKind::Wool(DyeColor::Blue),
      BlockKind::Wool(DyeColor::Brown),
      BlockKind::Wool(DyeColor::Green),
      BlockKind::Wool(DyeColor::Red),
      BlockKind::Wool(DyeColor::Black),
      BlockKind::Carpet(DyeColor::White),
      BlockKind::Carpet(DyeColor::Orange),
      BlockKind::Carpet(DyeColor::Magenta),
      BlockKind::Carpet(DyeColor::LightBlue),
      BlockKind::Carpet(DyeColor::Yellow),
      BlockKind::Carpet(DyeColor::Lime),
      BlockKind::Carpet(DyeColor::Pink),
      BlockKind::Carpet(DyeColor::Gray),
      BlockKind::Carpet(DyeColor::LightGray),
      BlockKind::Carpet(DyeColor::Cyan),
      BlockKind::Carpet(DyeColor::Purple),
      BlockKind::Carpet(DyeColor::Blue),
      BlockKind::Carpet(DyeColor::Brown),
      BlockKind::Carpet(DyeColor::Green),
      BlockKind::Carpet(DyeColor::Red),
      BlockKind::Carpet(DyeColor::Black),
    ],
  },
  // [L1646][L1788] Logs 48 in the spec; the 40 v1 forms of 10 woods.
  BlockTagRow {
    tag: BlockTag::Logs,
    members: &[
      BlockKind::Log(WoodType::Oak),
      BlockKind::Log(WoodType::Spruce),
      BlockKind::Log(WoodType::Birch),
      BlockKind::Log(WoodType::Jungle),
      BlockKind::Log(WoodType::Acacia),
      BlockKind::Log(WoodType::Cherry),
      BlockKind::Log(WoodType::DarkOak),
      BlockKind::Log(WoodType::PaleOak),
      BlockKind::Log(WoodType::Mangrove),
      BlockKind::Log(WoodType::Poplar),
      BlockKind::StrippedLog(WoodType::Oak),
      BlockKind::StrippedLog(WoodType::Spruce),
      BlockKind::StrippedLog(WoodType::Birch),
      BlockKind::StrippedLog(WoodType::Jungle),
      BlockKind::StrippedLog(WoodType::Acacia),
      BlockKind::StrippedLog(WoodType::Cherry),
      BlockKind::StrippedLog(WoodType::DarkOak),
      BlockKind::StrippedLog(WoodType::PaleOak),
      BlockKind::StrippedLog(WoodType::Mangrove),
      BlockKind::StrippedLog(WoodType::Poplar),
      BlockKind::Wood(WoodType::Oak),
      BlockKind::Wood(WoodType::Spruce),
      BlockKind::Wood(WoodType::Birch),
      BlockKind::Wood(WoodType::Jungle),
      BlockKind::Wood(WoodType::Acacia),
      BlockKind::Wood(WoodType::Cherry),
      BlockKind::Wood(WoodType::DarkOak),
      BlockKind::Wood(WoodType::PaleOak),
      BlockKind::Wood(WoodType::Mangrove),
      BlockKind::Wood(WoodType::Poplar),
      BlockKind::StrippedWood(WoodType::Oak),
      BlockKind::StrippedWood(WoodType::Spruce),
      BlockKind::StrippedWood(WoodType::Birch),
      BlockKind::StrippedWood(WoodType::Jungle),
      BlockKind::StrippedWood(WoodType::Acacia),
      BlockKind::StrippedWood(WoodType::Cherry),
      BlockKind::StrippedWood(WoodType::DarkOak),
      BlockKind::StrippedWood(WoodType::PaleOak),
      BlockKind::StrippedWood(WoodType::Mangrove),
      BlockKind::StrippedWood(WoodType::Poplar),
    ],
  },
  // [L1675][L1788] Leaves 14 in the spec; the 12 v1 leaf types.
  BlockTagRow {
    tag: BlockTag::Leaves,
    members: &[
      BlockKind::Leaves(LeafType::Oak),
      BlockKind::Leaves(LeafType::Spruce),
      BlockKind::Leaves(LeafType::Birch),
      BlockKind::Leaves(LeafType::Jungle),
      BlockKind::Leaves(LeafType::Acacia),
      BlockKind::Leaves(LeafType::Cherry),
      BlockKind::Leaves(LeafType::DarkOak),
      BlockKind::Leaves(LeafType::PaleOak),
      BlockKind::Leaves(LeafType::Mangrove),
      BlockKind::Leaves(LeafType::RedPoplar),
      BlockKind::Leaves(LeafType::OrangePoplar),
      BlockKind::Leaves(LeafType::YellowPoplar),
    ],
  },
  // [L1646][L1788] Planks 13 in the spec; the 10 v1 woods.
  BlockTagRow {
    tag: BlockTag::Planks,
    members: &[
      BlockKind::Planks(WoodType::Oak),
      BlockKind::Planks(WoodType::Spruce),
      BlockKind::Planks(WoodType::Birch),
      BlockKind::Planks(WoodType::Jungle),
      BlockKind::Planks(WoodType::Acacia),
      BlockKind::Planks(WoodType::Cherry),
      BlockKind::Planks(WoodType::DarkOak),
      BlockKind::Planks(WoodType::PaleOak),
      BlockKind::Planks(WoodType::Mangrove),
      BlockKind::Planks(WoodType::Poplar),
    ],
  },
  // [L1646][L1788] Saplings 12 in the spec; the 10 v1 woods.
  BlockTagRow {
    tag: BlockTag::Saplings,
    members: &[
      BlockKind::Sapling(WoodType::Oak),
      BlockKind::Sapling(WoodType::Spruce),
      BlockKind::Sapling(WoodType::Birch),
      BlockKind::Sapling(WoodType::Jungle),
      BlockKind::Sapling(WoodType::Acacia),
      BlockKind::Sapling(WoodType::Cherry),
      BlockKind::Sapling(WoodType::DarkOak),
      BlockKind::Sapling(WoodType::PaleOak),
      BlockKind::Sapling(WoodType::Mangrove),
      BlockKind::Sapling(WoodType::Poplar),
    ],
  },
  // [L1685][L1788] Small flowers 17 in the spec; the 13 v1 flowers.
  BlockTagRow {
    tag: BlockTag::SmallFlowers,
    members: &[
      BlockKind::Flower(SmallFlower::Dandelion),
      BlockKind::Flower(SmallFlower::Poppy),
      BlockKind::Flower(SmallFlower::BlueOrchid),
      BlockKind::Flower(SmallFlower::Allium),
      BlockKind::Flower(SmallFlower::AzureBluet),
      BlockKind::Flower(SmallFlower::RedTulip),
      BlockKind::Flower(SmallFlower::OrangeTulip),
      BlockKind::Flower(SmallFlower::WhiteTulip),
      BlockKind::Flower(SmallFlower::PinkTulip),
      BlockKind::Flower(SmallFlower::OxeyeDaisy),
      BlockKind::Flower(SmallFlower::Cornflower),
      BlockKind::Flower(SmallFlower::LilyOfTheValley),
      BlockKind::Flower(SmallFlower::GoldenDandelion),
    ],
  },
  // [L1685] Tall flowers: the 4 v1 two-block flowers.
  BlockTagRow {
    tag: BlockTag::TallFlowers,
    members: &[
      BlockKind::TallFlower(TallFlower::Sunflower),
      BlockKind::TallFlower(TallFlower::Lilac),
      BlockKind::TallFlower(TallFlower::RoseBush),
      BlockKind::TallFlower(TallFlower::Peony),
    ],
  },
  // [L1689][L1788] Crops 8 in the spec, stems included; 6 are v1.
  BlockTagRow {
    tag: BlockTag::Crops,
    members: &[
      BlockKind::Crop(CropKind::Wheat),
      BlockKind::Crop(CropKind::Carrots),
      BlockKind::Crop(CropKind::Potatoes),
      BlockKind::Crop(CropKind::Beetroots),
      BlockKind::PumpkinStem,
      BlockKind::MelonStem,
    ],
  },
  // [L1802] Climbables (v1: Ladder, Vine), Sweet Berry Bush, and Cobweb.
  BlockTagRow {
    tag: BlockTag::FallDamageResetting,
    members: &[
      BlockKind::Ladder,
      BlockKind::Vine,
      BlockKind::SweetBerryBush,
      BlockKind::Cobweb,
    ],
  },
  // [L1800] Overworld infiniburn: Magma Block (v1 part).
  BlockTagRow {
    tag: BlockTag::Infiniburn,
    members: &[BlockKind::MagmaBlock],
  },
  // [L1795][L1689] Stems and crops (6 v1) plus fence gates (10 v1).
  BlockTagRow {
    tag: BlockTag::MaintainsFarmland,
    members: &[
      BlockKind::PumpkinStem,
      BlockKind::MelonStem,
      BlockKind::Crop(CropKind::Wheat),
      BlockKind::Crop(CropKind::Carrots),
      BlockKind::Crop(CropKind::Potatoes),
      BlockKind::Crop(CropKind::Beetroots),
      BlockKind::FenceGate(WoodType::Oak),
      BlockKind::FenceGate(WoodType::Spruce),
      BlockKind::FenceGate(WoodType::Birch),
      BlockKind::FenceGate(WoodType::Jungle),
      BlockKind::FenceGate(WoodType::Acacia),
      BlockKind::FenceGate(WoodType::Cherry),
      BlockKind::FenceGate(WoodType::DarkOak),
      BlockKind::FenceGate(WoodType::PaleOak),
      BlockKind::FenceGate(WoodType::Mangrove),
      BlockKind::FenceGate(WoodType::Poplar),
    ],
  },
  // [L1606][L1788] Dirt-type ground: 3 in the spec, the three plain
  // dirts of L1606 (Dirt, Coarse Dirt, Rooted Dirt); Rooted Dirt is
  // DEFER, so the v1 part is two.
  BlockTagRow {
    tag: BlockTag::Dirt,
    members: &[BlockKind::Dirt, BlockKind::CoarseDirt],
  },
  // [L1609][L1788] Sand and Red Sand (v1 part of sand 3).
  BlockTagRow {
    tag: BlockTag::Sand,
    members: &[BlockKind::Sand, BlockKind::RedSand],
  },
  // [L1612][L1788] Ice, Packed Ice, Blue Ice, and Frosted Ice.
  BlockTagRow {
    tag: BlockTag::Ice,
    members: &[
      BlockKind::Ice,
      BlockKind::PackedIce,
      BlockKind::BlueIce,
      BlockKind::FrostedIce,
    ],
  },
  // [L1701][L1788] Wool in 16 colours.
  BlockTagRow {
    tag: BlockTag::Wool,
    members: &[
      BlockKind::Wool(DyeColor::White),
      BlockKind::Wool(DyeColor::Orange),
      BlockKind::Wool(DyeColor::Magenta),
      BlockKind::Wool(DyeColor::LightBlue),
      BlockKind::Wool(DyeColor::Yellow),
      BlockKind::Wool(DyeColor::Lime),
      BlockKind::Wool(DyeColor::Pink),
      BlockKind::Wool(DyeColor::Gray),
      BlockKind::Wool(DyeColor::LightGray),
      BlockKind::Wool(DyeColor::Cyan),
      BlockKind::Wool(DyeColor::Purple),
      BlockKind::Wool(DyeColor::Blue),
      BlockKind::Wool(DyeColor::Brown),
      BlockKind::Wool(DyeColor::Green),
      BlockKind::Wool(DyeColor::Red),
      BlockKind::Wool(DyeColor::Black),
    ],
  },
  // [L1703][L1788] Wool carpets in 16 colours.
  BlockTagRow {
    tag: BlockTag::WoolCarpets,
    members: &[
      BlockKind::Carpet(DyeColor::White),
      BlockKind::Carpet(DyeColor::Orange),
      BlockKind::Carpet(DyeColor::Magenta),
      BlockKind::Carpet(DyeColor::LightBlue),
      BlockKind::Carpet(DyeColor::Yellow),
      BlockKind::Carpet(DyeColor::Lime),
      BlockKind::Carpet(DyeColor::Pink),
      BlockKind::Carpet(DyeColor::Gray),
      BlockKind::Carpet(DyeColor::LightGray),
      BlockKind::Carpet(DyeColor::Cyan),
      BlockKind::Carpet(DyeColor::Purple),
      BlockKind::Carpet(DyeColor::Blue),
      BlockKind::Carpet(DyeColor::Brown),
      BlockKind::Carpet(DyeColor::Green),
      BlockKind::Carpet(DyeColor::Red),
      BlockKind::Carpet(DyeColor::Black),
    ],
  },
  // [L1711][L1788] Beds in 16 colours.
  BlockTagRow {
    tag: BlockTag::Beds,
    members: &[
      BlockKind::Bed(DyeColor::White),
      BlockKind::Bed(DyeColor::Orange),
      BlockKind::Bed(DyeColor::Magenta),
      BlockKind::Bed(DyeColor::LightBlue),
      BlockKind::Bed(DyeColor::Yellow),
      BlockKind::Bed(DyeColor::Lime),
      BlockKind::Bed(DyeColor::Pink),
      BlockKind::Bed(DyeColor::Gray),
      BlockKind::Bed(DyeColor::LightGray),
      BlockKind::Bed(DyeColor::Cyan),
      BlockKind::Bed(DyeColor::Purple),
      BlockKind::Bed(DyeColor::Blue),
      BlockKind::Bed(DyeColor::Brown),
      BlockKind::Bed(DyeColor::Green),
      BlockKind::Bed(DyeColor::Red),
      BlockKind::Bed(DyeColor::Black),
    ],
  },
  // [L1646][L1788] Wooden fences of the 10 v1 woods.
  BlockTagRow {
    tag: BlockTag::Fences,
    members: &[
      BlockKind::Fence(WoodType::Oak),
      BlockKind::Fence(WoodType::Spruce),
      BlockKind::Fence(WoodType::Birch),
      BlockKind::Fence(WoodType::Jungle),
      BlockKind::Fence(WoodType::Acacia),
      BlockKind::Fence(WoodType::Cherry),
      BlockKind::Fence(WoodType::DarkOak),
      BlockKind::Fence(WoodType::PaleOak),
      BlockKind::Fence(WoodType::Mangrove),
      BlockKind::Fence(WoodType::Poplar),
    ],
  },
  // [L1646][L1788] Wooden fence gates of the 10 v1 woods.
  BlockTagRow {
    tag: BlockTag::FenceGates,
    members: &[
      BlockKind::FenceGate(WoodType::Oak),
      BlockKind::FenceGate(WoodType::Spruce),
      BlockKind::FenceGate(WoodType::Birch),
      BlockKind::FenceGate(WoodType::Jungle),
      BlockKind::FenceGate(WoodType::Acacia),
      BlockKind::FenceGate(WoodType::Cherry),
      BlockKind::FenceGate(WoodType::DarkOak),
      BlockKind::FenceGate(WoodType::PaleOak),
      BlockKind::FenceGate(WoodType::Mangrove),
      BlockKind::FenceGate(WoodType::Poplar),
    ],
  },
  // [L1600][L1788] Rock walls: the v1 part of walls 32.
  BlockTagRow {
    tag: BlockTag::Walls,
    members: &[
      BlockKind::RockWall(RockKind::Cobblestone),
      BlockKind::RockWall(RockKind::MossyCobblestone),
      BlockKind::RockWall(RockKind::Bricks),
      BlockKind::RockWall(RockKind::RedSandstone),
      BlockKind::RockWall(RockKind::MossyStoneBricks),
      BlockKind::RockWall(RockKind::Granite),
      BlockKind::RockWall(RockKind::StoneBricks),
      BlockKind::RockWall(RockKind::MudBricks),
      BlockKind::RockWall(RockKind::Andesite),
      BlockKind::RockWall(RockKind::Sandstone),
      BlockKind::RockWall(RockKind::Diorite),
      BlockKind::RockWall(RockKind::CobbledDeepslate),
      BlockKind::RockWall(RockKind::PolishedDeepslate),
      BlockKind::RockWall(RockKind::DeepslateBricks),
      BlockKind::RockWall(RockKind::DeepslateTiles),
      BlockKind::RockWall(RockKind::Tuff),
      BlockKind::RockWall(RockKind::PolishedTuff),
      BlockKind::RockWall(RockKind::TuffBricks),
    ],
  },
  // [L1601][L1646][L1718] Rock, wood, and cut copper slabs (v1).
  BlockTagRow {
    tag: BlockTag::Slabs,
    members: &[
      BlockKind::RockSlab(RockKind::Stone),
      BlockKind::RockSlab(RockKind::Cobblestone),
      BlockKind::RockSlab(RockKind::MossyCobblestone),
      BlockKind::RockSlab(RockKind::StoneBricks),
      BlockKind::RockSlab(RockKind::MossyStoneBricks),
      BlockKind::RockSlab(RockKind::Granite),
      BlockKind::RockSlab(RockKind::PolishedGranite),
      BlockKind::RockSlab(RockKind::Diorite),
      BlockKind::RockSlab(RockKind::PolishedDiorite),
      BlockKind::RockSlab(RockKind::Andesite),
      BlockKind::RockSlab(RockKind::PolishedAndesite),
      BlockKind::RockSlab(RockKind::Sandstone),
      BlockKind::RockSlab(RockKind::SmoothSandstone),
      BlockKind::RockSlab(RockKind::RedSandstone),
      BlockKind::RockSlab(RockKind::SmoothRedSandstone),
      BlockKind::RockSlab(RockKind::Bricks),
      BlockKind::RockSlab(RockKind::MudBricks),
      BlockKind::RockSlab(RockKind::CobbledDeepslate),
      BlockKind::RockSlab(RockKind::PolishedDeepslate),
      BlockKind::RockSlab(RockKind::DeepslateTiles),
      BlockKind::RockSlab(RockKind::DeepslateBricks),
      BlockKind::RockSlab(RockKind::Tuff),
      BlockKind::RockSlab(RockKind::PolishedTuff),
      BlockKind::RockSlab(RockKind::TuffBricks),
      BlockKind::RockSlab(RockKind::SmoothStone),
      BlockKind::RockSlab(RockKind::CutSandstone),
      BlockKind::RockSlab(RockKind::CutRedSandstone),
      BlockKind::WoodSlab(WoodType::Oak),
      BlockKind::WoodSlab(WoodType::Spruce),
      BlockKind::WoodSlab(WoodType::Birch),
      BlockKind::WoodSlab(WoodType::Jungle),
      BlockKind::WoodSlab(WoodType::Acacia),
      BlockKind::WoodSlab(WoodType::Cherry),
      BlockKind::WoodSlab(WoodType::DarkOak),
      BlockKind::WoodSlab(WoodType::PaleOak),
      BlockKind::WoodSlab(WoodType::Mangrove),
      BlockKind::WoodSlab(WoodType::Poplar),
      BlockKind::CutCopperSlab(CopperStage::Unaffected),
      BlockKind::CutCopperSlab(CopperStage::Exposed),
      BlockKind::CutCopperSlab(CopperStage::Weathered),
      BlockKind::CutCopperSlab(CopperStage::Oxidized),
    ],
  },
  // [L1601][L1646][L1718] Rock, wood, and cut copper stairs (v1).
  BlockTagRow {
    tag: BlockTag::Stairs,
    members: &[
      BlockKind::RockStairs(RockKind::Stone),
      BlockKind::RockStairs(RockKind::Cobblestone),
      BlockKind::RockStairs(RockKind::MossyCobblestone),
      BlockKind::RockStairs(RockKind::StoneBricks),
      BlockKind::RockStairs(RockKind::MossyStoneBricks),
      BlockKind::RockStairs(RockKind::Granite),
      BlockKind::RockStairs(RockKind::PolishedGranite),
      BlockKind::RockStairs(RockKind::Diorite),
      BlockKind::RockStairs(RockKind::PolishedDiorite),
      BlockKind::RockStairs(RockKind::Andesite),
      BlockKind::RockStairs(RockKind::PolishedAndesite),
      BlockKind::RockStairs(RockKind::Sandstone),
      BlockKind::RockStairs(RockKind::SmoothSandstone),
      BlockKind::RockStairs(RockKind::RedSandstone),
      BlockKind::RockStairs(RockKind::SmoothRedSandstone),
      BlockKind::RockStairs(RockKind::Bricks),
      BlockKind::RockStairs(RockKind::MudBricks),
      BlockKind::RockStairs(RockKind::CobbledDeepslate),
      BlockKind::RockStairs(RockKind::PolishedDeepslate),
      BlockKind::RockStairs(RockKind::DeepslateTiles),
      BlockKind::RockStairs(RockKind::DeepslateBricks),
      BlockKind::RockStairs(RockKind::Tuff),
      BlockKind::RockStairs(RockKind::PolishedTuff),
      BlockKind::RockStairs(RockKind::TuffBricks),
      BlockKind::WoodStairs(WoodType::Oak),
      BlockKind::WoodStairs(WoodType::Spruce),
      BlockKind::WoodStairs(WoodType::Birch),
      BlockKind::WoodStairs(WoodType::Jungle),
      BlockKind::WoodStairs(WoodType::Acacia),
      BlockKind::WoodStairs(WoodType::Cherry),
      BlockKind::WoodStairs(WoodType::DarkOak),
      BlockKind::WoodStairs(WoodType::PaleOak),
      BlockKind::WoodStairs(WoodType::Mangrove),
      BlockKind::WoodStairs(WoodType::Poplar),
      BlockKind::CutCopperStairs(CopperStage::Unaffected),
      BlockKind::CutCopperStairs(CopperStage::Exposed),
      BlockKind::CutCopperStairs(CopperStage::Weathered),
      BlockKind::CutCopperStairs(CopperStage::Oxidized),
    ],
  },
  // [L714][L3360] Overworld base stone that ore blobs replace.
  BlockTagRow {
    tag: BlockTag::BaseStoneOverworld,
    members: &[
      BlockKind::Rock(RockKind::Stone),
      BlockKind::Rock(RockKind::Granite),
      BlockKind::Rock(RockKind::Diorite),
      BlockKind::Rock(RockKind::Andesite),
      BlockKind::Rock(RockKind::Deepslate),
      BlockKind::Rock(RockKind::Tuff),
    ],
  },
  // [L3347][L1799] Standard animal floor: grass block.
  BlockTagRow {
    tag: BlockTag::AnimalsSpawnableOn,
    members: &[BlockKind::GrassBlock],
  },
  // [L1110] Never overwritten: bottom-layer block and Chest (v1).
  BlockTagRow {
    tag: BlockTag::FeaturesCannotReplace,
    members: &[BlockKind::Bedrock, BlockKind::Chest],
  },
  // [L1611] Snow cannot sit on Ice or Packed Ice (v1 part).
  BlockTagRow {
    tag: BlockTag::SnowLayerCannotSurviveOn,
    members: &[BlockKind::Ice, BlockKind::PackedIce],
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
