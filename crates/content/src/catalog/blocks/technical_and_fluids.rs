//! Spec 4.4.16, 5.2.1, 5.5.1 (L1761-L1763)(L1853-L1863)(L2009-L2017):
//! expected rows 5.
//!
//! Kinds: Air (first row, no properties, `Invisible`, no item), Water and
//! Lava (`Fluid` model, `PropertySpec::FLUID`, resistance 100 (L1861), no
//! item), Fire (`Fire` model, `PropertySpec::AGE_15`, no item), Bedrock
//! (-1 / 3,600,000, not `SPAWNABLE_ON` (L1763)). Soul Fire (L2012) has no
//! row: only DEFER content places it (R81). Air must stay the first row
//! of this table, and this table the first one `Content::build`
//! registers.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, FluidKind, PropertySpec, RenderLayer,
  StateFlags, TintKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The technical, unbreakable, and fluid blocks of Spec 4.4.16, 5.2, 5.5.
pub(crate) const TECHNICAL_AND_FLUIDS: &[BlockRow] = &[
  // [L1763][L1792] Air: invisible, replaceable, no drop, no item.
  // APPROX: hardness 0, resistance 0, opacity 0 (not stated).
  BlockRow {
    kind: BlockKind::Air,
    name: "air",
    display_name: "Air",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Invisible,
    loot: BlockLoot::Nothing,
    opacity: 0,
    flags: StateFlags::REPLACEABLE,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1855][L1860][L1861] Water, source and flowing; resistance 100.
  // APPROX: hardness 100, opacity 1. Biome-tinted (L620).
  BlockRow {
    kind: BlockKind::Water,
    name: "water",
    display_name: "Water",
    hardness: 100.0,
    resistance: 100.0,
    model: BlockModel::Fluid,
    properties: PropertySpec::FLUID,
    loot: BlockLoot::Nothing,
    opacity: 1,
    flags: StateFlags::REPLACEABLE,
    fluid: Some(FluidKind::Water),
    render_layer: RenderLayer::Translucent,
    tint: TintKind::Water,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1855][L1860][L1861][L1725] Lava, source and flowing; light 15.
  // APPROX: hardness 100, opacity 1, Solid layer (not translucent).
  BlockRow {
    kind: BlockKind::Lava,
    name: "lava",
    display_name: "Lava",
    hardness: 100.0,
    resistance: 100.0,
    model: BlockModel::Fluid,
    properties: PropertySpec::FLUID,
    loot: BlockLoot::Nothing,
    light: 15,
    opacity: 1,
    flags: StateFlags::REPLACEABLE,
    fluid: Some(FluidKind::Lava),
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L2011][L2013][L2017][L1725][L1862] Fire: age 0 to 15, light 15.
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Fire,
    name: "fire",
    display_name: "Fire",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Fire,
    properties: PropertySpec::AGE_15,
    loot: BlockLoot::Nothing,
    light: 15,
    opacity: 0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1763] The unbreakable bottom-layer block: hardness -1, resistance
  // 3600000; mobs cannot spawn on it, so SPAWNABLE_ON is not set.
  // APPROX: display name (the spec never names it); SOLID drop and item.
  BlockRow {
    kind: BlockKind::Bedrock,
    name: "bedrock",
    display_name: "Bedrock",
    hardness: -1.0,
    resistance: 3600000.0,
    flags: StateFlags::REDSTONE_CONDUCTOR,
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
