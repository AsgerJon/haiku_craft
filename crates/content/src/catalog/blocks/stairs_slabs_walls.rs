//! Spec 4.4.2 (L1595-L1601): expected rows 120.
//!
//! Kinds: `RockStairs(k)` for the 42 `RockKind::WITH_STAIRS`, `RockSlab(k)`
//! for the 45 `RockKind::WITH_SLAB`, `RockWall(k)` for the 32
//! `RockKind::WITH_WALL`, and PetrifiedOakSlab (2 / 6, pickaxe (L1599)).
//! Each copies its base row in stone_and_rock.rs (L1597-L1600) except the
//! slab overrides of (L1599). Schemas
//! `PropertySpec::STAIRS`, `SLAB`, `WALL`; slabs use `BlockLoot::Slab`. Wood
//! and copper stairs and slabs live in wood_families.rs and
//! metal_and_copper.rs.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, PropertySpec, RockKind, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1572)(L1597): like the base block, these need a pickaxe.
const PICKAXE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  ..BlockRow::SOLID
};

/// The stairs, slabs, and walls of Spec 4.4.2, one row per block.
pub(crate) const STAIRS_SLABS_WALLS: &[BlockRow] = &[
  // [L1597][L1575] Stone Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Stone),
    name: "stone_stairs",
    display_name: "Stone Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1576] Cobblestone Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Cobblestone),
    name: "cobblestone_stairs",
    display_name: "Cobblestone Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1576] Mossy Cobblestone Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::MossyCobblestone),
    name: "mossy_cobblestone_stairs",
    display_name: "Mossy Cobblestone Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Stone Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::StoneBricks),
    name: "stone_brick_stairs",
    display_name: "Stone Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Mossy Stone Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::MossyStoneBricks),
    name: "mossy_stone_brick_stairs",
    display_name: "Mossy Stone Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Granite Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Granite),
    name: "granite_stairs",
    display_name: "Granite Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Polished Granite Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedGranite),
    name: "polished_granite_stairs",
    display_name: "Polished Granite Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Diorite Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Diorite),
    name: "diorite_stairs",
    display_name: "Diorite Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Polished Diorite Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedDiorite),
    name: "polished_diorite_stairs",
    display_name: "Polished Diorite Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Andesite Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Andesite),
    name: "andesite_stairs",
    display_name: "Andesite Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1575] Polished Andesite Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedAndesite),
    name: "polished_andesite_stairs",
    display_name: "Polished Andesite Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1584] Sandstone Stairs: base 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Sandstone),
    name: "sandstone_stairs",
    display_name: "Sandstone Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1576] Smooth Sandstone Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::SmoothSandstone),
    name: "smooth_sandstone_stairs",
    display_name: "Smooth Sandstone Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1576] Smooth Quartz Stairs: base 2 / 6 (R219).
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::SmoothQuartz),
    name: "smooth_quartz_stairs",
    display_name: "Smooth Quartz Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1584] Red Sandstone Stairs: base 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::RedSandstone),
    name: "red_sandstone_stairs",
    display_name: "Red Sandstone Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1576] Smooth Red Sandstone Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::SmoothRedSandstone),
    name: "smooth_red_sandstone_stairs",
    display_name: "Smooth Red Sandstone Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1585] Brick Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Bricks),
    name: "brick_stairs",
    display_name: "Brick Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1585] Mud Brick Stairs: base 1.5 / 3.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::MudBricks),
    name: "mud_brick_stairs",
    display_name: "Mud Brick Stairs",
    hardness: 1.5,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1578] Cobbled Deepslate Stairs: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::CobbledDeepslate),
    name: "cobbled_deepslate_stairs",
    display_name: "Cobbled Deepslate Stairs",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1578] Polished Deepslate Stairs: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedDeepslate),
    name: "polished_deepslate_stairs",
    display_name: "Polished Deepslate Stairs",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1578] Deepslate Tile Stairs: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::DeepslateTiles),
    name: "deepslate_tile_stairs",
    display_name: "Deepslate Tile Stairs",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1578] Deepslate Brick Stairs: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::DeepslateBricks),
    name: "deepslate_brick_stairs",
    display_name: "Deepslate Brick Stairs",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1580] Tuff Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Tuff),
    name: "tuff_stairs",
    display_name: "Tuff Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1580] Polished Tuff Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedTuff),
    name: "polished_tuff_stairs",
    display_name: "Polished Tuff Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1597][L1580] Tuff Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::TuffBricks),
    name: "tuff_brick_stairs",
    display_name: "Tuff Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1581] Blackstone Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Blackstone),
    name: "blackstone_stairs",
    display_name: "Blackstone Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1581] Polished Blackstone Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedBlackstone),
    name: "polished_blackstone_stairs",
    display_name: "Polished Blackstone Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1581] Polished Blackstone Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedBlackstoneBricks),
    name: "polished_blackstone_brick_stairs",
    display_name: "Polished Blackstone Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1583] End Stone Brick Stairs: base 3 / 9.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::EndStoneBricks),
    name: "end_stone_brick_stairs",
    display_name: "End Stone Brick Stairs",
    hardness: 3.0,
    resistance: 9.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1583] Purpur Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PurpurBlock),
    name: "purpur_stairs",
    display_name: "Purpur Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1584] Quartz Stairs: base 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::QuartzBlock),
    name: "quartz_stairs",
    display_name: "Quartz Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1585] Prismarine Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Prismarine),
    name: "prismarine_stairs",
    display_name: "Prismarine Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1585] Prismarine Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PrismarineBricks),
    name: "prismarine_brick_stairs",
    display_name: "Prismarine Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1585] Dark Prismarine Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::DarkPrismarine),
    name: "dark_prismarine_stairs",
    display_name: "Dark Prismarine Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1585] Nether Brick Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::NetherBricks),
    name: "nether_brick_stairs",
    display_name: "Nether Brick Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1585] Red Nether Brick Stairs: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::RedNetherBricks),
    name: "red_nether_brick_stairs",
    display_name: "Red Nether Brick Stairs",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1585] Resin Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::ResinBricks),
    name: "resin_brick_stairs",
    display_name: "Resin Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1587] Sulfur Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Sulfur),
    name: "sulfur_stairs",
    display_name: "Sulfur Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1587] Polished Sulfur Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedSulfur),
    name: "polished_sulfur_stairs",
    display_name: "Polished Sulfur Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1587] Sulfur Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::SulfurBricks),
    name: "sulfur_brick_stairs",
    display_name: "Sulfur Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1587] Cinnabar Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::Cinnabar),
    name: "cinnabar_stairs",
    display_name: "Cinnabar Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1587] Polished Cinnabar Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::PolishedCinnabar),
    name: "polished_cinnabar_stairs",
    display_name: "Polished Cinnabar Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1601][L1587] Cinnabar Brick Stairs: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockStairs(RockKind::CinnabarBricks),
    name: "cinnabar_brick_stairs",
    display_name: "Cinnabar Brick Stairs",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1599][L1575] Stone Slab: hardness 2 override (L1599);
  // resistance 6 from the base Stone 1.5 / 6 (L1575).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Stone),
    name: "stone_slab",
    display_name: "Stone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1576] Cobblestone Slab: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Cobblestone),
    name: "cobblestone_slab",
    display_name: "Cobblestone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1576] Mossy Cobblestone Slab: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::MossyCobblestone),
    name: "mossy_cobblestone_slab",
    display_name: "Mossy Cobblestone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1599][L1575] Stone Brick Slab: hardness 2 override
  // (L1599); resistance 6 from the base Stone Bricks 1.5 / 6 (L1575).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::StoneBricks),
    name: "stone_brick_slab",
    display_name: "Stone Brick Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Mossy Stone Brick Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::MossyStoneBricks),
    name: "mossy_stone_brick_slab",
    display_name: "Mossy Stone Brick Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Granite Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Granite),
    name: "granite_slab",
    display_name: "Granite Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Polished Granite Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedGranite),
    name: "polished_granite_slab",
    display_name: "Polished Granite Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Diorite Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Diorite),
    name: "diorite_slab",
    display_name: "Diorite Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Polished Diorite Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedDiorite),
    name: "polished_diorite_slab",
    display_name: "Polished Diorite Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Andesite Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Andesite),
    name: "andesite_slab",
    display_name: "Andesite Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1575] Polished Andesite Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedAndesite),
    name: "polished_andesite_slab",
    display_name: "Polished Andesite Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1599][L1584] Sandstone Slab: 2 / 6 override (L1599) of
  // the base Sandstone 0.8 / 0.8 (L1584).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Sandstone),
    name: "sandstone_slab",
    display_name: "Sandstone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1576] Smooth Sandstone Slab: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::SmoothSandstone),
    name: "smooth_sandstone_slab",
    display_name: "Smooth Sandstone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1576] Smooth Quartz Slab: base 2 / 6 (R219).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::SmoothQuartz),
    name: "smooth_quartz_slab",
    display_name: "Smooth Quartz Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1599][L1584] Red Sandstone Slab: hardness 2 override
  // (L1599); resistance 0.8 from the base Red Sandstone (L1584).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::RedSandstone),
    name: "red_sandstone_slab",
    display_name: "Red Sandstone Slab",
    hardness: 2.0,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1576] Smooth Red Sandstone Slab: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::SmoothRedSandstone),
    name: "smooth_red_sandstone_slab",
    display_name: "Smooth Red Sandstone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1585] Brick Slab: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Bricks),
    name: "brick_slab",
    display_name: "Brick Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1585] Mud Brick Slab: base 1.5 / 3.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::MudBricks),
    name: "mud_brick_slab",
    display_name: "Mud Brick Slab",
    hardness: 1.5,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1578] Cobbled Deepslate Slab: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::CobbledDeepslate),
    name: "cobbled_deepslate_slab",
    display_name: "Cobbled Deepslate Slab",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1578] Polished Deepslate Slab: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedDeepslate),
    name: "polished_deepslate_slab",
    display_name: "Polished Deepslate Slab",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1578] Deepslate Tile Slab: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::DeepslateTiles),
    name: "deepslate_tile_slab",
    display_name: "Deepslate Tile Slab",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1578] Deepslate Brick Slab: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::DeepslateBricks),
    name: "deepslate_brick_slab",
    display_name: "Deepslate Brick Slab",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1580] Tuff Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Tuff),
    name: "tuff_slab",
    display_name: "Tuff Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1580] Polished Tuff Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedTuff),
    name: "polished_tuff_slab",
    display_name: "Polished Tuff Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1580] Tuff Brick Slab: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::TuffBricks),
    name: "tuff_brick_slab",
    display_name: "Tuff Brick Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1599][L1576] Smooth Stone Slab: hardness 2 override
  // (L1599); resistance 6 from the base Smooth Stone 2 / 6 (L1576).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::SmoothStone),
    name: "smooth_stone_slab",
    display_name: "Smooth Stone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1599][L1584] Cut Sandstone Slab: 2 / 6 override (L1599)
  // of the base Cut Sandstone 0.8 / 0.8 (L1584).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::CutSandstone),
    name: "cut_sandstone_slab",
    display_name: "Cut Sandstone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1598][L1599][L1584] Cut Red Sandstone Slab: hardness 2 override
  // (L1599); resistance 0.8 from the base Cut Red Sandstone (L1584).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::CutRedSandstone),
    name: "cut_red_sandstone_slab",
    display_name: "Cut Red Sandstone Slab",
    hardness: 2.0,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1599][L1581] Blackstone Slab: hardness 2 override (L1599);
  // resistance 6 from the base Blackstone 1.5 / 6 (L1581).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Blackstone),
    name: "blackstone_slab",
    display_name: "Blackstone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1581] Polished Blackstone Slab: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedBlackstone),
    name: "polished_blackstone_slab",
    display_name: "Polished Blackstone Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1599][L1581] Polished Blackstone Brick Slab: hardness 2 override
  // (L1599); resistance 6 from the base Polished Blackstone Bricks
  // 1.5 / 6 (L1581).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedBlackstoneBricks),
    name: "polished_blackstone_brick_slab",
    display_name: "Polished Blackstone Brick Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1583] End Stone Brick Slab: base 3 / 9.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::EndStoneBricks),
    name: "end_stone_brick_slab",
    display_name: "End Stone Brick Slab",
    hardness: 3.0,
    resistance: 9.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1599][L1583] Purpur Slab: hardness 2 override (L1599); resistance
  // 6 from the base Purpur Block 1.5 / 6 (L1583).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PurpurBlock),
    name: "purpur_slab",
    display_name: "Purpur Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1599][L1584] Quartz Slab: hardness 2 override (L1599); resistance
  // 0.8 from the base Quartz Block (L1584).
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::QuartzBlock),
    name: "quartz_slab",
    display_name: "Quartz Slab",
    hardness: 2.0,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1585] Prismarine Slab: base 1.5 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Prismarine),
    name: "prismarine_slab",
    display_name: "Prismarine Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1585] Prismarine Brick Slab: base 1.5 / 6. APPROX: the
  // slab copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PrismarineBricks),
    name: "prismarine_brick_slab",
    display_name: "Prismarine Brick Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1585] Dark Prismarine Slab: base 1.5 / 6. APPROX: the
  // slab copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::DarkPrismarine),
    name: "dark_prismarine_slab",
    display_name: "Dark Prismarine Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1585] Nether Brick Slab: base 2 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::NetherBricks),
    name: "nether_brick_slab",
    display_name: "Nether Brick Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1585] Red Nether Brick Slab: base 2 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::RedNetherBricks),
    name: "red_nether_brick_slab",
    display_name: "Red Nether Brick Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1585] Resin Brick Slab: base 1.5 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::ResinBricks),
    name: "resin_brick_slab",
    display_name: "Resin Brick Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1587] Sulfur Slab: base 1.5 / 6. APPROX: the slab copies
  // the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Sulfur),
    name: "sulfur_slab",
    display_name: "Sulfur Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1587] Polished Sulfur Slab: base 1.5 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedSulfur),
    name: "polished_sulfur_slab",
    display_name: "Polished Sulfur Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1587] Sulfur Brick Slab: base 1.5 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::SulfurBricks),
    name: "sulfur_brick_slab",
    display_name: "Sulfur Brick Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1587] Cinnabar Slab: base 1.5 / 6. APPROX: the slab copies
  // the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::Cinnabar),
    name: "cinnabar_slab",
    display_name: "Cinnabar Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1587] Polished Cinnabar Slab: base 1.5 / 6. APPROX: the
  // slab copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::PolishedCinnabar),
    name: "polished_cinnabar_slab",
    display_name: "Polished Cinnabar Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1601][L1587] Cinnabar Brick Slab: base 1.5 / 6. APPROX: the slab
  // copies the base; L1599 lists only the overrides.
  BlockRow {
    kind: BlockKind::RockSlab(RockKind::CinnabarBricks),
    name: "cinnabar_brick_slab",
    display_name: "Cinnabar Brick Slab",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1600][L1576] Cobblestone Wall: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Cobblestone),
    name: "cobblestone_wall",
    display_name: "Cobblestone Wall",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1576] Mossy Cobblestone Wall: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::MossyCobblestone),
    name: "mossy_cobblestone_wall",
    display_name: "Mossy Cobblestone Wall",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1585] Brick Wall: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Bricks),
    name: "brick_wall",
    display_name: "Brick Wall",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1584] Red Sandstone Wall: base 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::RedSandstone),
    name: "red_sandstone_wall",
    display_name: "Red Sandstone Wall",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1575] Mossy Stone Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::MossyStoneBricks),
    name: "mossy_stone_brick_wall",
    display_name: "Mossy Stone Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1575] Granite Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Granite),
    name: "granite_wall",
    display_name: "Granite Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1575] Stone Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::StoneBricks),
    name: "stone_brick_wall",
    display_name: "Stone Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1585] Mud Brick Wall: base 1.5 / 3.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::MudBricks),
    name: "mud_brick_wall",
    display_name: "Mud Brick Wall",
    hardness: 1.5,
    resistance: 3.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1575] Andesite Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Andesite),
    name: "andesite_wall",
    display_name: "Andesite Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1584] Sandstone Wall: base 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Sandstone),
    name: "sandstone_wall",
    display_name: "Sandstone Wall",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1575] Diorite Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Diorite),
    name: "diorite_wall",
    display_name: "Diorite Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1578] Cobbled Deepslate Wall: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::CobbledDeepslate),
    name: "cobbled_deepslate_wall",
    display_name: "Cobbled Deepslate Wall",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1578] Polished Deepslate Wall: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::PolishedDeepslate),
    name: "polished_deepslate_wall",
    display_name: "Polished Deepslate Wall",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1578] Deepslate Brick Wall: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::DeepslateBricks),
    name: "deepslate_brick_wall",
    display_name: "Deepslate Brick Wall",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1578] Deepslate Tile Wall: base 3.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::DeepslateTiles),
    name: "deepslate_tile_wall",
    display_name: "Deepslate Tile Wall",
    hardness: 3.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1580] Tuff Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Tuff),
    name: "tuff_wall",
    display_name: "Tuff Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1580] Polished Tuff Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::PolishedTuff),
    name: "polished_tuff_wall",
    display_name: "Polished Tuff Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1580] Tuff Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::TuffBricks),
    name: "tuff_brick_wall",
    display_name: "Tuff Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1581] Blackstone Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Blackstone),
    name: "blackstone_wall",
    display_name: "Blackstone Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1581] Polished Blackstone Wall: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::PolishedBlackstone),
    name: "polished_blackstone_wall",
    display_name: "Polished Blackstone Wall",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1581] Polished Blackstone Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::PolishedBlackstoneBricks),
    name: "polished_blackstone_brick_wall",
    display_name: "Polished Blackstone Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1583] End Stone Brick Wall: base 3 / 9.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::EndStoneBricks),
    name: "end_stone_brick_wall",
    display_name: "End Stone Brick Wall",
    hardness: 3.0,
    resistance: 9.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1585] Prismarine Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Prismarine),
    name: "prismarine_wall",
    display_name: "Prismarine Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1585] Nether Brick Wall: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::NetherBricks),
    name: "nether_brick_wall",
    display_name: "Nether Brick Wall",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1585] Red Nether Brick Wall: base 2 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::RedNetherBricks),
    name: "red_nether_brick_wall",
    display_name: "Red Nether Brick Wall",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1585] Resin Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::ResinBricks),
    name: "resin_brick_wall",
    display_name: "Resin Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1587] Sulfur Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Sulfur),
    name: "sulfur_wall",
    display_name: "Sulfur Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1587] Polished Sulfur Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::PolishedSulfur),
    name: "polished_sulfur_wall",
    display_name: "Polished Sulfur Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1587] Sulfur Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::SulfurBricks),
    name: "sulfur_brick_wall",
    display_name: "Sulfur Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1587] Cinnabar Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::Cinnabar),
    name: "cinnabar_wall",
    display_name: "Cinnabar Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1587] Polished Cinnabar Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::PolishedCinnabar),
    name: "polished_cinnabar_wall",
    display_name: "Polished Cinnabar Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1600][L1587] Cinnabar Brick Wall: base 1.5 / 6.
  BlockRow {
    kind: BlockKind::RockWall(RockKind::CinnabarBricks),
    name: "cinnabar_brick_wall",
    display_name: "Cinnabar Brick Wall",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Wall,
    properties: PropertySpec::WALL,
    ..PICKAXE
  },
  // [L1599][L1598] Petrified Oak Slab: 2 / 6 with a pickaxe, drops
  // itself (a double slab drops 2).
  BlockRow {
    kind: BlockKind::PetrifiedOakSlab,
    name: "petrified_oak_slab",
    display_name: "Petrified Oak Slab",
    hardness: 2.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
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
