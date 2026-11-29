//! Spec 4.4.12, 4.4.13 (L1739-L1747): expected rows 6.
//!
//! Kinds: Chest (`Chest`, `PropertySpec::CHEST`), CraftingTable, Furnace,
//! BlastFurnace, Smoker (`PropertySpec::FURNACE`, lit light 13 (L1727)),
//! Stonecutter (a cube with no facing; the spec gives neither).
//! Chests and the furnace family set `HAS_BLOCK_ENTITY`.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{BlockKind, BlockModel, PropertySpec, StateFlags, ToolKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1716)(L1727)(L1742): a furnace-type block needs a
/// pickaxe for its drop (L1716 marks "(pickaxe)" against the "(any
/// tool)" entries), is lit with light 13, and holds a block entity.
const FURNACE_TYPE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  light: 13,
  properties: PropertySpec::FURNACE,
  flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
  ..BlockRow::SOLID
};

/// The containers and crafting stations of Spec 4.4.12 and 4.4.13.
pub(crate) const CONTAINERS_AND_STATIONS: &[BlockRow] = &[
  // [L1741] Chest 2.5 / 2.5, axe speeds; keeps its name (L1742).
  // APPROX: opacity 0 (a non-full model, as the README gives slabs).
  BlockRow {
    kind: BlockKind::Chest,
    name: "chest",
    display_name: "Chest",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Chest,
    properties: PropertySpec::CHEST,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1747] Crafting Table 2.5 / 2.5, axe speeds.
  BlockRow {
    kind: BlockKind::CraftingTable,
    name: "crafting_table",
    display_name: "Crafting Table",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1747][L1716] Furnace 3.5; lit light 13 (L1727).
  // APPROX: resistance 3.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::Furnace,
    name: "furnace",
    display_name: "Furnace",
    hardness: 3.5,
    resistance: 3.5,
    ..FURNACE_TYPE
  },
  // [L1747][L1716] Blast Furnace 3.5; lit light 13 (L1727).
  // APPROX: resistance 3.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::BlastFurnace,
    name: "blast_furnace",
    display_name: "Blast Furnace",
    hardness: 3.5,
    resistance: 3.5,
    ..FURNACE_TYPE
  },
  // [L1747][L1716] Smoker 3.5; lit light 13 (L1727).
  // APPROX: resistance 3.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::Smoker,
    name: "smoker",
    display_name: "Smoker",
    hardness: 3.5,
    resistance: 3.5,
    ..FURNACE_TYPE
  },
  // [L1747] Stonecutter 3.5 (pickaxe); keeps its name.
  // APPROX: resistance 3.5 (only the hardness is stated).
  // APPROX: a full cube with no facing (the spec gives no model or
  // facing; L6054 only says its saw shows in a tinted face).
  BlockRow {
    kind: BlockKind::Stonecutter,
    name: "stonecutter",
    display_name: "Stonecutter",
    hardness: 3.5,
    resistance: 3.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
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
