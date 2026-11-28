//! Spec 4.4.11 (L1722-L1737): expected rows 12.
//!
//! Kinds: Torch (light 14, `Torch`), WallTorch (light 14, `WallTorch`,
//! `PropertySpec::HORIZONTAL_FACING`, no item), Lantern (light 15,
//! `PropertySpec::LANTERN`, 3.5 / 3.5 (L1716)); SoulTorch, SoulWallTorch,
//! and SoulLantern (light 10 (L1730)); CopperTorch and CopperWallTorch
//! (light 14 (L1726)); `CopperLantern(s)` for the 4 `CopperStage`s (light
//! 15 (L1725)). Jack o'Lantern lives in plants_and_crops.rs, Fire in
//! technical_and_fluids.rs; Soul Fire has no row (R81).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CopperStage, ItemKind, PropertySpec,
  RenderLayer, StateFlags,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The light-emitting blocks of Spec 4.4.11 that have a variant.
pub(crate) const LIGHTING: &[BlockRow] = &[
  // [L1726] Torch: light 14; washed away by fluids (L1862).
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Torch,
    name: "torch",
    display_name: "Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1726] Wall Torch: light 14; the Torch item places it, no item.
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer; it drops
  // the Torch item.
  BlockRow {
    kind: BlockKind::WallTorch,
    name: "wall_torch",
    display_name: "Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::HORIZONTAL_FACING,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Torch),
      min: 1,
      max: 1,
    },
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1716][L1725] Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Lantern,
    name: "lantern",
    display_name: "Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1730] Soul Torch: light 10; washed away by fluids (L1862).
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::SoulTorch,
    name: "soul_torch",
    display_name: "Soul Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    light: 10,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1730] Soul Wall Torch: light 10; the Soul Torch item places
  // item places it. APPROX: hardness 0, resistance 0, opacity 0,
  // Cutout layer; it drops its torch item.
  BlockRow {
    kind: BlockKind::SoulWallTorch,
    name: "soul_wall_torch",
    display_name: "Soul Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::HORIZONTAL_FACING,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::SoulTorch),
      min: 1,
      max: 1,
    },
    light: 10,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1716][L1730] Soul Lantern 3.5 / 3.5, any tool; light 10.
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::SoulLantern,
    name: "soul_lantern",
    display_name: "Soul Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 10,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1718][L1726] Copper Torch: light 14; it does not weather.
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperTorch,
    name: "copper_torch",
    display_name: "Copper Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1718][L1726] Copper Wall Torch: light 14; the Copper Torch
  // item places it. APPROX: hardness 0, resistance 0, opacity 0,
  // Cutout layer; it drops its torch item.
  BlockRow {
    kind: BlockKind::CopperWallTorch,
    name: "copper_wall_torch",
    display_name: "Copper Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::HORIZONTAL_FACING,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::CopperTorch),
      min: 1,
      max: 1,
    },
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Unaffected),
    name: "copper_lantern",
    display_name: "Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Exposed Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX name (stage word added).
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Exposed),
    name: "exposed_copper_lantern",
    display_name: "Exposed Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Weathered Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX name (stage word added).
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Weathered),
    name: "weathered_copper_lantern",
    display_name: "Weathered Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Oxidized Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX name (stage word added).
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Oxidized),
    name: "oxidized_copper_lantern",
    display_name: "Oxidized Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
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
