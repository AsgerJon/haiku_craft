//! Spec 4.4.8 (L1694-L1696): expected rows 34.
//!
//! Kinds: Glass, GlassPane, `StainedGlass(c)` and `StainedGlassPane(c)` for
//! the 16 `DyeColor`s. Glass drops nothing without silk touch
//! (`BlockLoot::Nothing`) and is not `SPAWNABLE_ON`; panes use `Pane` and
//! `PropertySpec::CONNECTED`.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, DyeColor, PropertySpec, RenderLayer,
  StateFlags,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Clear glass (L1696): drops nothing without silk touch, does not
/// spawn creatures or conduct redstone, opacity 0 (only Tinted Glass
/// blocks light), cut-out (L6045).
const CLEAR_RULE: BlockRow = BlockRow {
  loot: BlockLoot::Nothing,
  flags: StateFlags::NONE,
  opacity: 0,
  render_layer: RenderLayer::Cutout,
  ..BlockRow::SOLID
};

/// The glass family of Spec 4.4.8, one row per block.
pub(crate) const GLASS: &[BlockRow] = &[
  // [L1696] Glass 0.3 / 0.3; drops nothing without silk touch.
  BlockRow {
    kind: BlockKind::Glass,
    name: "glass",
    display_name: "Glass",
    hardness: 0.3,
    resistance: 0.3,
    ..CLEAR_RULE
  },
  // [L1696] Tinted Glass 0.3, a copy of glass that also blocks light, so
  // its opacity is full (15).
  BlockRow {
    kind: BlockKind::TintedGlass,
    name: "tinted_glass",
    display_name: "Tinted Glass",
    hardness: 0.3,
    resistance: 0.3,
    opacity: 15,
    // The packs have it half clear, which a cutout would drop (R615).
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Glass Pane 0.3 (one value, read as hardness and
  // resistance; the resistance is APPROX). Connects like Iron Bars.
  BlockRow {
    kind: BlockKind::GlassPane,
    name: "glass_pane",
    display_name: "Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    ..CLEAR_RULE
  },
  // [L1696][L6045] White Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::White),
    name: "white_stained_glass",
    display_name: "White Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Orange Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Orange),
    name: "orange_stained_glass",
    display_name: "Orange Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Magenta Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Magenta),
    name: "magenta_stained_glass",
    display_name: "Magenta Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Light Blue Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::LightBlue),
    name: "light_blue_stained_glass",
    display_name: "Light Blue Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Yellow Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Yellow),
    name: "yellow_stained_glass",
    display_name: "Yellow Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Lime Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Lime),
    name: "lime_stained_glass",
    display_name: "Lime Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Pink Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Pink),
    name: "pink_stained_glass",
    display_name: "Pink Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Gray Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Gray),
    name: "gray_stained_glass",
    display_name: "Gray Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Light Gray Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::LightGray),
    name: "light_gray_stained_glass",
    display_name: "Light Gray Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Cyan Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Cyan),
    name: "cyan_stained_glass",
    display_name: "Cyan Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Purple Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Purple),
    name: "purple_stained_glass",
    display_name: "Purple Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Blue Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Blue),
    name: "blue_stained_glass",
    display_name: "Blue Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Brown Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Brown),
    name: "brown_stained_glass",
    display_name: "Brown Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Green Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Green),
    name: "green_stained_glass",
    display_name: "Green Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Red Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Red),
    name: "red_stained_glass",
    display_name: "Red Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Black Stained Glass 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlass(DyeColor::Black),
    name: "black_stained_glass",
    display_name: "Black Stained Glass",
    hardness: 0.3,
    resistance: 0.3,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] White Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::White),
    name: "white_stained_glass_pane",
    display_name: "White Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Orange Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Orange),
    name: "orange_stained_glass_pane",
    display_name: "Orange Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Magenta Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Magenta),
    name: "magenta_stained_glass_pane",
    display_name: "Magenta Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Light Blue Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::LightBlue),
    name: "light_blue_stained_glass_pane",
    display_name: "Light Blue Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Yellow Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Yellow),
    name: "yellow_stained_glass_pane",
    display_name: "Yellow Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Lime Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Lime),
    name: "lime_stained_glass_pane",
    display_name: "Lime Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Pink Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Pink),
    name: "pink_stained_glass_pane",
    display_name: "Pink Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Gray Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Gray),
    name: "gray_stained_glass_pane",
    display_name: "Gray Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Light Gray Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::LightGray),
    name: "light_gray_stained_glass_pane",
    display_name: "Light Gray Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Cyan Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Cyan),
    name: "cyan_stained_glass_pane",
    display_name: "Cyan Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Purple Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Purple),
    name: "purple_stained_glass_pane",
    display_name: "Purple Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Blue Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Blue),
    name: "blue_stained_glass_pane",
    display_name: "Blue Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Brown Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Brown),
    name: "brown_stained_glass_pane",
    display_name: "Brown Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Green Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Green),
    name: "green_stained_glass_pane",
    display_name: "Green Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Red Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Red),
    name: "red_stained_glass_pane",
    display_name: "Red Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
  },
  // [L1696][L6045] Black Stained Glass Pane 0.3 / 0.3; translucent.
  BlockRow {
    kind: BlockKind::StainedGlassPane(DyeColor::Black),
    name: "black_stained_glass_pane",
    display_name: "Black Stained Glass Pane",
    hardness: 0.3,
    resistance: 0.3,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    render_layer: RenderLayer::Translucent,
    ..CLEAR_RULE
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
