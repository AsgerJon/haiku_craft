//! Spec 4.4.3, 5.13.2, 5.13.3, 5.13.5 (L1603-L1612)(L2314-L2331): expected
//! rows 28.
//!
//! Kinds: GrassBlock, Mycelium, Podzol, Dirt, CoarseDirt, RootedDirt,
//! DirtPath, Farmland, Mud, PackedMud, MuddyMangroveRoots, Sand, RedSand,
//! Gravel, SuspiciousSand, SuspiciousGravel, Clay, SoulSand, SoulSoil,
//! SnowLayer, SnowBlock, PowderSnow, Ice, PackedIce, BlueIce, FrostedIce,
//! HoneyBlock, SlimeBlock. DirtPath, Farmland,
//! FrostedIce, and PowderSnow have no item (`item_stack: None`; the Powder
//! Snow Bucket places it). Soul Sand and Mud use
//! `CollisionRule::Height(14)`, Honey Block `CollisionRule::Height(15)`,
//! Powder Snow `CollisionRule::Empty` (L1560).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, FortuneRule, ItemKind,
  PropertySpec, RenderLayer, StateFlags, TintKind, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The soil, sand, snow, and ice rows of Spec 4.4.3 and 5.13.2 to
/// 5.13.5 (L1603-L1612)(L2314-L2331), one row per block.
pub(crate) const SOIL_SAND_SNOW_ICE: &[BlockRow] = &[
  // [L1605][L1781][L6050] Grass Block 0.6 / 0.6, shovel, grass tint.
  // The shovel only speeds it; any tool drops it (L1444).
  BlockRow {
    kind: BlockKind::GrassBlock,
    name: "grass_block",
    display_name: "Grass Block",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Shovel),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Dirt),
      min: 1,
      max: 1,
    },
    properties: PropertySpec::SNOWY,
    flags: StateFlags::SOLID.union(StateFlags::RANDOM_TICKS),
    tint: TintKind::Grass,
    ..BlockRow::SOLID
  },
  // [L1606][L1781] Mycelium 0.6 / 0.6, spreads, drops Dirt.
  BlockRow {
    kind: BlockKind::Mycelium,
    name: "mycelium",
    display_name: "Mycelium",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Shovel),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Dirt),
      min: 1,
      max: 1,
    },
    flags: StateFlags::SOLID.union(StateFlags::RANDOM_TICKS),
    ..BlockRow::SOLID
  },
  // [L1606][L1781] Podzol 0.5 / 0.5, shovel, drops itself.
  // The shovel only speeds it; any tool drops it (L1444).
  BlockRow {
    kind: BlockKind::Podzol,
    name: "podzol",
    display_name: "Podzol",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    ..BlockRow::SOLID
  },
  // [L1606][L1781] Dirt 0.5 / 0.5, shovel tag, drops itself.
  BlockRow {
    kind: BlockKind::Dirt,
    name: "dirt",
    display_name: "Dirt",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    ..BlockRow::SOLID
  },
  // [L1606][L1781] Coarse Dirt 0.5 / 0.5, shovel tag, drops itself.
  BlockRow {
    kind: BlockKind::CoarseDirt,
    name: "coarse_dirt",
    display_name: "Coarse Dirt",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    ..BlockRow::SOLID
  },
  // [L1606][L1781] Rooted Dirt 0.5 / 0.5, shovel tag (L1781), drops
  // itself. NOT IMPLEMENTED: the Hanging Roots drop of its tool
  // conversion (L1794).
  BlockRow {
    kind: BlockKind::RootedDirt,
    name: "rooted_dirt",
    display_name: "Rooted Dirt",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    ..BlockRow::SOLID
  },
  // [L1606][L1781][L1560] Dirt Path 0.65 / 0.65, drops Dirt, 15 high.
  BlockRow {
    kind: BlockKind::DirtPath,
    name: "dirt_path",
    display_name: "Dirt Path",
    hardness: 0.65,
    resistance: 0.65,
    mineable: Some(ToolKind::Shovel),
    model: BlockModel::Farmland,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Dirt),
      min: 1,
      max: 1,
    },
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1607][L1781][L1560] Farmland 0.6 / 0.6, drops Dirt, 15 high.
  BlockRow {
    kind: BlockKind::Farmland,
    name: "farmland",
    display_name: "Farmland",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Shovel),
    model: BlockModel::Farmland,
    properties: PropertySpec::FARMLAND,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Dirt),
      min: 1,
      max: 1,
    },
    item_stack: None,
    flags: StateFlags::SOLID.union(StateFlags::RANDOM_TICKS),
    ..BlockRow::SOLID
  },
  // [L1608][L1781][L1560] Mud 0.5 / 0.5, collision 14 high.
  BlockRow {
    kind: BlockKind::Mud,
    name: "mud",
    display_name: "Mud",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    collision: CollisionRule::Height(14),
    ..BlockRow::SOLID
  },
  // [L1608] Packed Mud 1 / 3.
  BlockRow {
    kind: BlockKind::PackedMud,
    name: "packed_mud",
    display_name: "Packed Mud",
    hardness: 1.0,
    resistance: 3.0,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    ..BlockRow::SOLID
  },
  // [L1608][L1781] Muddy Mangrove Roots 0.7 / 0.7, shovel.
  // The shovel only speeds it; any tool drops it (L1444).
  BlockRow {
    kind: BlockKind::MuddyMangroveRoots,
    name: "muddy_mangrove_roots",
    display_name: "Muddy Mangrove Roots",
    hardness: 0.7,
    resistance: 0.7,
    mineable: Some(ToolKind::Shovel),
    ..BlockRow::SOLID
  },
  // [L1609][L1781][L1504] Sand 0.5 / 0.5, shovel, falls.
  // The shovel only speeds it; any tool drops it (L1444).
  BlockRow {
    kind: BlockKind::Sand,
    name: "sand",
    display_name: "Sand",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1609][L1781][L1504] Red Sand 0.5 / 0.5, shovel, falls.
  // The shovel only speeds it; any tool drops it (L1444).
  BlockRow {
    kind: BlockKind::RedSand,
    name: "red_sand",
    display_name: "Red Sand",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1609][L1781][L1504] Gravel 0.6 / 0.6, Flint at 0.1, else Gravel;
  // Flint at 0.14, 0.25, and 1 with Fortune, and Gravel with Silk Touch.
  BlockRow {
    kind: BlockKind::Gravel,
    name: "gravel",
    display_name: "Gravel",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Shovel),
    loot: BlockLoot::Chance {
      item: ItemKind::Flint,
      chance: 0.1,
      otherwise: ItemKind::Block(BlockKind::Gravel),
    },
    fortune: FortuneRule::Chances([0.14, 0.25, 1.0]),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1609][L1781][L1504][L1982] Suspicious Sand 0.25: shovel (L1781),
  // falls, no loot (L1609). Gap: the dusted property (0 to 3, L1520,
  // L1609) is not built, so stage 0 is used for all states, and its
  // file is the look (APPROX, R241). Brushing (L2453) is not built.
  // APPROX resistance 0.25: only the hardness is stated.
  // APPROX requires_tool false: the spec gives no harvest rule, and the
  // block drops nothing, so no tool is gated. APPROX item_stack None: the
  // spec names no item, and the block comes from worldgen (L878, L1322)
  // and brushing. APPROX model Cube, light 0, opacity 15, and flags SOLID
  // (solid, spawnable, redstone conducting): the spec states no shape,
  // light, or flags. Gaps: brushing and its loot, the dusted stages, the
  // sounds (L6295), and the sand tag (L1788, "sand 3") names no members.
  BlockRow {
    kind: BlockKind::SuspiciousSand,
    name: "suspicious_sand",
    display_name: "Suspicious Sand",
    hardness: 0.25,
    resistance: 0.25,
    mineable: Some(ToolKind::Shovel),
    loot: BlockLoot::Nothing,
    item_stack: None,
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1609][L1781][L1504][L1982] Suspicious Gravel 0.25: as Suspicious
  // Sand (R241). Gap: the dusted property (0 to 3, L1520, L1609) is not
  // built, so stage 0 is used for all states, and its file is the look
  // (APPROX). The same APPROX values apply: resistance 0.25, requires_tool
  // false, no item, a Cube with light 0, opacity 15, and SOLID flags.
  // Gaps as for Suspicious Sand.
  BlockRow {
    kind: BlockKind::SuspiciousGravel,
    name: "suspicious_gravel",
    display_name: "Suspicious Gravel",
    hardness: 0.25,
    resistance: 0.25,
    mineable: Some(ToolKind::Shovel),
    loot: BlockLoot::Nothing,
    item_stack: None,
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1609][L1781] Clay 0.6, drops 4 Clay Balls.
  // APPROX: resistance taken as 0.6 (spec gives hardness only).
  BlockRow {
    kind: BlockKind::Clay,
    name: "clay",
    display_name: "Clay",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Shovel),
    loot: BlockLoot::Item {
      item: ItemKind::ClayBall,
      min: 4,
      max: 4,
    },
    ..BlockRow::SOLID
  },
  // [L1610][L1781][L1560] Soul Sand 0.5, speed 0.4, collision 14 high.
  // APPROX: resistance taken as 0.5 (spec gives hardness only).
  BlockRow {
    kind: BlockKind::SoulSand,
    name: "soul_sand",
    display_name: "Soul Sand",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    speed_factor: 0.4,
    collision: CollisionRule::Height(14),
    ..BlockRow::SOLID
  },
  // [L1610][L1781] Soul Soil 0.5, shovel (L1781), a soul speed block
  // (L1610) with no slow factor. APPROX: resistance 0.5 (only the
  // hardness is stated). Soul Fire (L2012) is not built.
  BlockRow {
    kind: BlockKind::SoulSoil,
    name: "soul_soil",
    display_name: "Soul Soil",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    ..BlockRow::SOLID
  },
  // [L1611][L1781][L1792] Snow 0.1 / 0.1, shovel, 1 to 8 layers.
  BlockRow {
    kind: BlockKind::SnowLayer,
    name: "snow",
    display_name: "Snow",
    hardness: 0.1,
    resistance: 0.1,
    mineable: Some(ToolKind::Shovel),
    requires_tool: true,
    model: BlockModel::SnowLayer,
    properties: PropertySpec::SNOW_LAYER,
    loot: BlockLoot::SnowLayers {
      per_layer: ItemKind::Snowball,
    },
    flags: StateFlags::SOLID
      .union(StateFlags::REPLACEABLE)
      .union(StateFlags::RANDOM_TICKS),
    ..BlockRow::SOLID
  },
  // [L1611][L1781] Snow Block 0.2 / 0.2, shovel, drops 4 Snowballs.
  BlockRow {
    kind: BlockKind::SnowBlock,
    name: "snow_block",
    display_name: "Snow Block",
    hardness: 0.2,
    resistance: 0.2,
    mineable: Some(ToolKind::Shovel),
    requires_tool: true,
    loot: BlockLoot::Item {
      item: ItemKind::Snowball,
      min: 4,
      max: 4,
    },
    ..BlockRow::SOLID
  },
  // [L1611][L1560] Powder Snow 0.25, no solid collision, no item.
  // APPROX: resistance taken as 0.25; loot Nothing (no drop given).
  BlockRow {
    kind: BlockKind::PowderSnow,
    name: "powder_snow",
    display_name: "Powder Snow",
    hardness: 0.25,
    resistance: 0.25,
    collision: CollisionRule::Empty,
    loot: BlockLoot::Nothing,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1612][L1782][L1935] Ice 0.5 / 0.5, pickaxe, friction 0.98.
  // Translucent [L6045]. APPROX: opacity 1, our own small value.
  BlockRow {
    kind: BlockKind::Ice,
    name: "ice",
    display_name: "Ice",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier none.
    requires_tool: false,
    friction: 0.98,
    opacity: 1,
    loot: BlockLoot::Nothing,
    render_layer: RenderLayer::Translucent,
    flags: StateFlags::SOLID.union(StateFlags::RANDOM_TICKS),
    ..BlockRow::SOLID
  },
  // [L1612][L1782][L1935] Packed Ice 0.5 / 0.5, pickaxe, friction 0.98.
  // Translucent [L6045]. APPROX: opacity 1, our own small value.
  BlockRow {
    kind: BlockKind::PackedIce,
    name: "packed_ice",
    display_name: "Packed Ice",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier none.
    requires_tool: false,
    friction: 0.98,
    opacity: 1,
    loot: BlockLoot::Nothing,
    render_layer: RenderLayer::Translucent,
    ..BlockRow::SOLID
  },
  // [L1612][L1782][L1935] Blue Ice 2.8 / 2.8, pickaxe, friction 0.989.
  // Translucent [L6045]. APPROX: opacity 1, our own small value.
  BlockRow {
    kind: BlockKind::BlueIce,
    name: "blue_ice",
    display_name: "Blue Ice",
    hardness: 2.8,
    resistance: 2.8,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier none.
    requires_tool: false,
    friction: 0.989,
    opacity: 1,
    loot: BlockLoot::Nothing,
    render_layer: RenderLayer::Translucent,
    ..BlockRow::SOLID
  },
  // [L1612][L1782][L1935] Frosted Ice 0.5 / 0.5, friction 0.98.
  // Translucent [L6045]. APPROX: opacity 1, our own small value.
  BlockRow {
    kind: BlockKind::FrostedIce,
    name: "frosted_ice",
    display_name: "Frosted Ice",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    friction: 0.98,
    opacity: 1,
    loot: BlockLoot::Nothing,
    item_stack: None,
    render_layer: RenderLayer::Translucent,
    ..BlockRow::SOLID
  },
  // [L1610][L1936][L1940] Honey Block: speed 0.4, jump 0.5, landing fall
  // damage 0.2. Collision 15 high (L1560). Stickiness (L2268) is not in
  // the row. APPROX: hardness and resistance 0 (the spec gives neither),
  // and the 1 pixel inset of its hitbox is not modelled.
  BlockRow {
    kind: BlockKind::HoneyBlock,
    name: "honey_block",
    display_name: "Honey Block",
    hardness: 0.0,
    resistance: 0.0,
    speed_factor: 0.4,
    jump_factor: 0.5,
    fall_damage_factor: 0.2,
    collision: CollisionRule::Height(15),
    ..BlockRow::SOLID
  },
  // [L1610][L1935][L1940] Slime Block: friction 0.8, bounce 1, no fall
  // damage. Stickiness (L2268) is not in the row. APPROX: hardness and
  // resistance 0 (the spec gives neither).
  BlockRow {
    kind: BlockKind::SlimeBlock,
    name: "slime_block",
    display_name: "Slime Block",
    hardness: 0.0,
    resistance: 0.0,
    friction: 0.8,
    bounce: 1.0,
    fall_damage_factor: 0.0,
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
