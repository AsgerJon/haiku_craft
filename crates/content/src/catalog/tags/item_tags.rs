//! Spec 4.6, 7.1 (L1773-L1805)(L2797): expected rows 12.
//!
//! One row per `ItemTag`.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::tags::item_tag_row::ItemTagRow;
use crate::{
  BlockKind, DyeColor, ItemKind, ItemTag, RockKind, SmallFlower, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Item tag members, one row per tag (Spec 4.6, 7.1, L1773-L1805).
pub(crate) const ITEM_TAGS: &[ItemTagRow] = &[
  // [L2797][L1646] Any plank: planks of the 10 v1 woods.
  ItemTagRow {
    tag: ItemTag::Planks,
    members: &[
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
    ],
  },
  // [L2797][L1646] Any log: log, wood, and stripped forms (v1).
  ItemTagRow {
    tag: ItemTag::Logs,
    members: &[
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
    ],
  },
  // [L2797][L2798] Any wool: 16 colours.
  ItemTagRow {
    tag: ItemTag::Wool,
    members: &[
      ItemKind::Block(BlockKind::Wool(DyeColor::White)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Orange)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Magenta)),
      ItemKind::Block(BlockKind::Wool(DyeColor::LightBlue)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Yellow)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Lime)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Pink)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Gray)),
      ItemKind::Block(BlockKind::Wool(DyeColor::LightGray)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Cyan)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Purple)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Blue)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Brown)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Green)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Red)),
      ItemKind::Block(BlockKind::Wool(DyeColor::Black)),
    ],
  },
  // [L2847][L2911] Coal and Charcoal.
  ItemTagRow {
    tag: ItemTag::Coals,
    members: &[ItemKind::Coal, ItemKind::Charcoal],
  },
  // [L2604] Arrow and Tipped Arrow (R548); Spectral is not in the catalog.
  ItemTagRow {
    tag: ItemTag::Arrows,
    members: &[ItemKind::Arrow, ItemKind::TippedArrow],
  },
  // [L2406] Cobblestone and Cobbled Deepslate (no v1 Blackstone).
  ItemTagRow {
    tag: ItemTag::StoneToolMaterials,
    members: &[
      ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
      ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    ],
  },
  // [L2797][L1609] Any sand: Sand and Red Sand.
  ItemTagRow {
    tag: ItemTag::Sand,
    members: &[
      ItemKind::Block(BlockKind::Sand),
      ItemKind::Block(BlockKind::RedSand),
    ],
  },
  // [L2797][L1646] Any sapling of the 10 v1 woods.
  ItemTagRow {
    tag: ItemTag::Saplings,
    members: &[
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
    ],
  },
  // [L2797][L1685] Any small flower: the 14 v1 kinds listed here (R259
  // adds the Wither Rose).
  ItemTagRow {
    tag: ItemTag::SmallFlowers,
    members: &[
      ItemKind::Block(BlockKind::Flower(SmallFlower::Dandelion)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::Poppy)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::BlueOrchid)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::Allium)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::AzureBluet)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::RedTulip)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::OrangeTulip)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::WhiteTulip)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::PinkTulip)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::OxeyeDaisy)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::Cornflower)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::LilyOfTheValley)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::GoldenDandelion)),
      ItemKind::Block(BlockKind::Flower(SmallFlower::WitherRose)),
    ],
  },
  // [L2797][L1703] Any wool carpet: 16 colours.
  ItemTagRow {
    tag: ItemTag::WoolCarpets,
    members: &[
      ItemKind::Block(BlockKind::Carpet(DyeColor::White)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Orange)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Magenta)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::LightBlue)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Yellow)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Lime)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Pink)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Gray)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::LightGray)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Cyan)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Purple)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Blue)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Brown)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Green)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Red)),
      ItemKind::Block(BlockKind::Carpet(DyeColor::Black)),
    ],
  },
  // [L2797][L1711] Any bed: 16 colours.
  ItemTagRow {
    tag: ItemTag::Beds,
    members: &[
      ItemKind::Block(BlockKind::Bed(DyeColor::White)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Orange)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Magenta)),
      ItemKind::Block(BlockKind::Bed(DyeColor::LightBlue)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Yellow)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Lime)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Pink)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Gray)),
      ItemKind::Block(BlockKind::Bed(DyeColor::LightGray)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Cyan)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Purple)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Blue)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Brown)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Green)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Red)),
      ItemKind::Block(BlockKind::Bed(DyeColor::Black)),
    ],
  },
  // [L2797][L2798] Any dye: 16 colours.
  ItemTagRow {
    tag: ItemTag::Dyes,
    members: &[
      ItemKind::Dye(DyeColor::White),
      ItemKind::Dye(DyeColor::Orange),
      ItemKind::Dye(DyeColor::Magenta),
      ItemKind::Dye(DyeColor::LightBlue),
      ItemKind::Dye(DyeColor::Yellow),
      ItemKind::Dye(DyeColor::Lime),
      ItemKind::Dye(DyeColor::Pink),
      ItemKind::Dye(DyeColor::Gray),
      ItemKind::Dye(DyeColor::LightGray),
      ItemKind::Dye(DyeColor::Cyan),
      ItemKind::Dye(DyeColor::Purple),
      ItemKind::Dye(DyeColor::Blue),
      ItemKind::Dye(DyeColor::Brown),
      ItemKind::Dye(DyeColor::Green),
      ItemKind::Dye(DyeColor::Red),
      ItemKind::Dye(DyeColor::Black),
    ],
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
