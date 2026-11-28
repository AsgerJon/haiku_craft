//! Spec 4.4.14 (L1749-L1755): expected rows 5.
//!
//! Kinds: Bookshelf (3 Books (L1751), 30 / 20), HayBale (`Column`,
//! `PropertySpec::AXIS`, 60 / 20, fall factor 0.2), Ladder
//! (`PropertySpec::LADDER`, `CLIMBABLE`), Cobweb (`BlockLoot::ShearsOr`,
//! requires a sword or shears (L1751)), Tnt (15 / 100).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, Flammability, ItemKind,
  PropertySpec, RenderLayer, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The decorative, structural, and miscellaneous blocks of Spec 4.4.14.
pub(crate) const DECORATIVE_AND_MISC: &[BlockRow] = &[
  // [L1751][L1489] Bookshelf 1.5 / 1.5; drops 3 Books; axe speeds.
  BlockRow {
    kind: BlockKind::Bookshelf,
    name: "bookshelf",
    display_name: "Bookshelf",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Axe),
    loot: BlockLoot::Item {
      item: ItemKind::Book,
      min: 3,
      max: 3,
    },
    flammability: Some(Flammability::BOOKSHELF),
    ..BlockRow::SOLID
  },
  // [L1751][L1780][L1940] Hay Bale 0.5; hoe speeds; fall factor 0.2.
  // APPROX: resistance 0.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::HayBale,
    name: "hay_bale",
    display_name: "Hay Bale",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    fall_damage_factor: 0.2,
    flammability: Some(Flammability::CARPET),
    ..BlockRow::SOLID
  },
  // [L1751][L1779][L1788] Ladder 0.4; axe speeds; climbable.
  // APPROX: resistance 0.4, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Ladder,
    name: "ladder",
    display_name: "Ladder",
    hardness: 0.4,
    resistance: 0.4,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Ladder,
    properties: PropertySpec::LADDER,
    flags: StateFlags::CLIMBABLE,
    opacity: 0,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1751][L1862] Cobweb 4 / 4; shears give the Cobweb, a sword gives
  // String; no drop without a sword or shears.
  // APPROX: no collision (entities move through it), opacity 0, Cutout.
  BlockRow {
    kind: BlockKind::Cobweb,
    name: "cobweb",
    display_name: "Cobweb",
    hardness: 4.0,
    resistance: 4.0,
    requires_tool: true,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Cobweb),
      sheared_count: 1,
      otherwise: ItemKind::String,
      chance: 1.0,
      min: 1,
      max: 1,
    },
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1491] TNT, flammability 15 / 100.
  // APPROX: hardness 0 and resistance 0 (the spec gives no numbers).
  BlockRow {
    kind: BlockKind::Tnt,
    name: "tnt",
    display_name: "TNT",
    hardness: 0.0,
    resistance: 0.0,
    flammability: Some(Flammability::TNT),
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
