//! Spec 4.4.5, 4.1.5 (L1642-L1671)(L1485-L1486): expected rows 119.
//!
//! Kinds: for each of the 10 tree `WoodType`s, `Log`, `Wood`,
//! `StrippedLog`, `StrippedWood` (`Column`, `PropertySpec::AXIS`, 5 / 5),
//! `Planks`, `WoodStairs`, `WoodSlab`, `Fence`, `FenceGate` (5 / 20); plus
//! MangroveRoots (L1649). Crimson and Warped (L1759) take the same nine
//! shapes, not flammable (L1651). Bamboo (L1644) takes every shape but
//! `Wood` and `StrippedWood`, plus the direct kinds `BambooMosaic`,
//! `BambooMosaicStairs`, and `BambooMosaicSlab` (L1650). The thirteen
//! wooden doors have rows at the end of `WOOD_FAMILIES` (R372, L1655), and
//! so do the thirteen wooden trapdoors (R373, L1657). The wooden buttons
//! have rows from R301 (`WOODEN_BUTTON`), and the wooden
//! pressure plates from R302 (`WOODEN_PRESSURE_PLATE`).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, Flammability,
  PropertySpec, RenderLayer, StateFlags, ToolKind, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1779)(L1496): a wooden block is mined with an axe, is
/// ignited by lava, and drops itself. Non-cube rows keep the SOLID flags
/// (APPROX: the spec does not state them for stairs, slabs, or fences).
const WOODEN: BlockRow = BlockRow {
  mineable: Some(ToolKind::Axe),
  ignited_by_lava: true,
  ..BlockRow::SOLID
};

/// Crimson and Warped wood (L1759): the WOODEN rule, but not ignited by
/// lava. APPROX: L1496 says they do not burn and names them in no lava
/// list. Not flammable (L1651, L2052), so the rows leave it unset.
const FUNGUS_WOOD: BlockRow = BlockRow {
  ignited_by_lava: false,
  ..WOODEN
};

/// Wooden Button template (R301): a button of a tree wood. Hardness and
/// resistance 0.5 (L1650, L1663). An axe block (L2433) that drops itself
/// (L1465). Ignited by lava like its wood (APPROX: L1496 names wooden items
/// and similar blocks). Not flammable (L2050: unlisted). Its shape is the
/// button box (L1564), with no collision (APPROX). Washed away by fluids
/// (L1862 names buttons). APPROX: the Cutout layer. Its picture is none in
/// the pack, so it takes a built-in tile (R301).
const WOODEN_BUTTON: BlockRow = BlockRow {
  hardness: 0.5,
  resistance: 0.5,
  model: BlockModel::Button,
  properties: PropertySpec::SWITCH,
  collision: CollisionRule::Empty,
  opacity: 0,
  flags: StateFlags::WASHABLE,
  render_layer: RenderLayer::Cutout,
  ..WOODEN
};

/// Fungus wood button template (R301): as `WOODEN_BUTTON`, but not ignited
/// by lava, as the Crimson and Warped fences (L1496, R301).
const FUNGUS_BUTTON: BlockRow = BlockRow {
  ignited_by_lava: false,
  ..WOODEN_BUTTON
};

/// Wooden Pressure Plate template (R302): a plate of a tree wood. Hardness
/// and resistance 0.5 (L1650, L1665). An axe block (L2433) that drops
/// itself (L1665). Ignited by lava like its wood, as the wooden button
/// (APPROX: L1496 names wooden items and similar blocks). Not flammable
/// (L2050: unlisted), and burns 300 ticks as fuel (L2915, in the fuels
/// table). Its shape is the plate box (L1562), with no collision (L1565).
/// Washed away by fluids as a flimsy block (L1862, L2266). The Cutout
/// layer (APPROX). Its picture is none in the pack, so it takes a built-in
/// tile (R302).
const WOODEN_PRESSURE_PLATE: BlockRow = BlockRow {
  hardness: 0.5,
  resistance: 0.5,
  model: BlockModel::PressurePlate,
  properties: PropertySpec::PRESSURE_PLATE,
  collision: CollisionRule::Empty,
  opacity: 0,
  flags: StateFlags::WASHABLE,
  render_layer: RenderLayer::Cutout,
  ..WOODEN
};

/// Fungus wood pressure plate template (R302): as `WOODEN_PRESSURE_PLATE`,
/// but not ignited by lava, as the Crimson and Warped buttons (R302).
const FUNGUS_PRESSURE_PLATE: BlockRow = BlockRow {
  ignited_by_lava: false,
  ..WOODEN_PRESSURE_PLATE
};

/// Wooden Door template (R372, L1655): a door of a tree wood, two blocks
/// tall as one kind with the `DOOR` schema (L1525, L1528). Hardness and
/// resistance 3 (L1650). An axe block (L2433) that drops itself from its
/// lower half (L1655, L1465). Ignited by lava like its wood (L1496), and
/// flammable like its planks (L1485). Its panel is the door model (L1554).
/// APPROX opacity 0: a door panel is not an opaque cube. Its picture is
/// built in (R372 gap: the pack's halves need a per-half picture).
const WOODEN_DOOR: BlockRow = BlockRow {
  hardness: 3.0,
  resistance: 3.0,
  model: BlockModel::Door,
  properties: PropertySpec::DOOR,
  opacity: 0,
  ..WOODEN
};

/// Fungus wood door template (R372): as `WOODEN_DOOR`, but not ignited by
/// lava, as the Crimson and Warped fences (L1496, R372).
const FUNGUS_DOOR: BlockRow = BlockRow {
  ignited_by_lava: false,
  ..WOODEN_DOOR
};

/// Wooden Trapdoor template (R373, L1657): a trapdoor of a tree wood, one
/// cell with the `TRAPDOOR` schema (L1657). Hardness and resistance 3
/// (L1650). An axe block (L1779, L2433) that drops itself (L1465). Ignited
/// by lava like its wood (L1496, APPROX: the spec names doors and similar
/// wooden items, not trapdoors by name). Flammable like its planks, as a
/// derived wood block (L1651; APPROX: the pair is the plank pair). Its panel
/// is the trapdoor model (L1554). APPROX opacity 0: a trapdoor panel is not
/// an opaque cube. Its picture is the pack's `<wood>_trapdoor.png`, bound by
/// name.
const WOODEN_TRAPDOOR: BlockRow = BlockRow {
  hardness: 3.0,
  resistance: 3.0,
  model: BlockModel::Trapdoor,
  properties: PropertySpec::TRAPDOOR,
  opacity: 0,
  ..WOODEN
};

/// Fungus wood trapdoor template (R373): as `WOODEN_TRAPDOOR`, but not
/// ignited by lava and not flammable, as the Crimson and Warped doors
/// (L1651, R373).
const FUNGUS_TRAPDOOR: BlockRow = BlockRow {
  ignited_by_lava: false,
  ..WOODEN_TRAPDOOR
};

/// The wood families and Mangrove Roots of Spec 4.4.5 (L1642-L1671).
pub(crate) const WOOD_FAMILIES: &[BlockRow] = &[
  // [L1646][L1649][L1486] Oak Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Oak),
    name: "oak_log",
    display_name: "Oak Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Oak Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Oak),
    name: "oak_wood",
    display_name: "Oak Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Oak Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Oak),
    name: "stripped_oak_log",
    display_name: "Stripped Oak Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Oak Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Oak),
    name: "stripped_oak_wood",
    display_name: "Stripped Oak Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Oak Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Oak),
    name: "oak_planks",
    display_name: "Oak Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Oak Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Oak),
    name: "oak_stairs",
    display_name: "Oak Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Oak Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Oak),
    name: "oak_slab",
    display_name: "Oak Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Oak Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Oak),
    name: "oak_fence",
    display_name: "Oak Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Oak Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Oak),
    name: "oak_fence_gate",
    display_name: "Oak Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Oak Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Oak),
    name: "oak_button",
    display_name: "Oak Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Oak Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Oak),
    name: "oak_pressure_plate",
    display_name: "Oak Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Spruce Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Spruce),
    name: "spruce_log",
    display_name: "Spruce Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Spruce Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Spruce),
    name: "spruce_wood",
    display_name: "Spruce Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Spruce Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Spruce),
    name: "stripped_spruce_log",
    display_name: "Stripped Spruce Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Spruce Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Spruce),
    name: "stripped_spruce_wood",
    display_name: "Stripped Spruce Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Spruce Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Spruce),
    name: "spruce_planks",
    display_name: "Spruce Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Spruce Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Spruce),
    name: "spruce_stairs",
    display_name: "Spruce Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Spruce Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Spruce),
    name: "spruce_slab",
    display_name: "Spruce Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Spruce Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Spruce),
    name: "spruce_fence",
    display_name: "Spruce Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Spruce Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Spruce),
    name: "spruce_fence_gate",
    display_name: "Spruce Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Spruce Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Spruce),
    name: "spruce_button",
    display_name: "Spruce Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Spruce Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Spruce),
    name: "spruce_pressure_plate",
    display_name: "Spruce Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Birch Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Birch),
    name: "birch_log",
    display_name: "Birch Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Birch Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Birch),
    name: "birch_wood",
    display_name: "Birch Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Birch Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Birch),
    name: "stripped_birch_log",
    display_name: "Stripped Birch Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Birch Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Birch),
    name: "stripped_birch_wood",
    display_name: "Stripped Birch Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Birch Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Birch),
    name: "birch_planks",
    display_name: "Birch Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Birch Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Birch),
    name: "birch_stairs",
    display_name: "Birch Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Birch Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Birch),
    name: "birch_slab",
    display_name: "Birch Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Birch Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Birch),
    name: "birch_fence",
    display_name: "Birch Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Birch Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Birch),
    name: "birch_fence_gate",
    display_name: "Birch Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Birch Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Birch),
    name: "birch_button",
    display_name: "Birch Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Birch Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Birch),
    name: "birch_pressure_plate",
    display_name: "Birch Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Jungle Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Jungle),
    name: "jungle_log",
    display_name: "Jungle Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Jungle Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Jungle),
    name: "jungle_wood",
    display_name: "Jungle Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Jungle Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Jungle),
    name: "stripped_jungle_log",
    display_name: "Stripped Jungle Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Jungle Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Jungle),
    name: "stripped_jungle_wood",
    display_name: "Stripped Jungle Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Jungle Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Jungle),
    name: "jungle_planks",
    display_name: "Jungle Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Jungle Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Jungle),
    name: "jungle_stairs",
    display_name: "Jungle Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Jungle Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Jungle),
    name: "jungle_slab",
    display_name: "Jungle Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Jungle Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Jungle),
    name: "jungle_fence",
    display_name: "Jungle Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Jungle Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Jungle),
    name: "jungle_fence_gate",
    display_name: "Jungle Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Jungle Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Jungle),
    name: "jungle_button",
    display_name: "Jungle Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Jungle Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Jungle),
    name: "jungle_pressure_plate",
    display_name: "Jungle Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Acacia Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Acacia),
    name: "acacia_log",
    display_name: "Acacia Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Acacia Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Acacia),
    name: "acacia_wood",
    display_name: "Acacia Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Acacia Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Acacia),
    name: "stripped_acacia_log",
    display_name: "Stripped Acacia Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Acacia Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Acacia),
    name: "stripped_acacia_wood",
    display_name: "Stripped Acacia Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Acacia Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Acacia),
    name: "acacia_planks",
    display_name: "Acacia Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Acacia Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Acacia),
    name: "acacia_stairs",
    display_name: "Acacia Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Acacia Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Acacia),
    name: "acacia_slab",
    display_name: "Acacia Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Acacia Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Acacia),
    name: "acacia_fence",
    display_name: "Acacia Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Acacia Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Acacia),
    name: "acacia_fence_gate",
    display_name: "Acacia Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Acacia Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Acacia),
    name: "acacia_button",
    display_name: "Acacia Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Acacia Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Acacia),
    name: "acacia_pressure_plate",
    display_name: "Acacia Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Cherry Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Cherry),
    name: "cherry_log",
    display_name: "Cherry Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Cherry Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Cherry),
    name: "cherry_wood",
    display_name: "Cherry Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Cherry Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Cherry),
    name: "stripped_cherry_log",
    display_name: "Stripped Cherry Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Cherry Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Cherry),
    name: "stripped_cherry_wood",
    display_name: "Stripped Cherry Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Cherry Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Cherry),
    name: "cherry_planks",
    display_name: "Cherry Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Cherry Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Cherry),
    name: "cherry_stairs",
    display_name: "Cherry Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Cherry Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Cherry),
    name: "cherry_slab",
    display_name: "Cherry Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Cherry Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Cherry),
    name: "cherry_fence",
    display_name: "Cherry Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Cherry Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Cherry),
    name: "cherry_fence_gate",
    display_name: "Cherry Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Cherry Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Cherry),
    name: "cherry_button",
    display_name: "Cherry Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Cherry Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Cherry),
    name: "cherry_pressure_plate",
    display_name: "Cherry Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Dark Oak Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::DarkOak),
    name: "dark_oak_log",
    display_name: "Dark Oak Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Dark Oak Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::DarkOak),
    name: "dark_oak_wood",
    display_name: "Dark Oak Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Dark Oak Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::DarkOak),
    name: "stripped_dark_oak_log",
    display_name: "Stripped Dark Oak Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Dark Oak Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::DarkOak),
    name: "stripped_dark_oak_wood",
    display_name: "Stripped Dark Oak Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Dark Oak Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::DarkOak),
    name: "dark_oak_planks",
    display_name: "Dark Oak Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Dark Oak Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::DarkOak),
    name: "dark_oak_stairs",
    display_name: "Dark Oak Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Dark Oak Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::DarkOak),
    name: "dark_oak_slab",
    display_name: "Dark Oak Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Dark Oak Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::DarkOak),
    name: "dark_oak_fence",
    display_name: "Dark Oak Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Dark Oak Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::DarkOak),
    name: "dark_oak_fence_gate",
    display_name: "Dark Oak Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Dark Oak Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::DarkOak),
    name: "dark_oak_button",
    display_name: "Dark Oak Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Dark Oak Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::DarkOak),
    name: "dark_oak_pressure_plate",
    display_name: "Dark Oak Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Pale Oak Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::PaleOak),
    name: "pale_oak_log",
    display_name: "Pale Oak Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Pale Oak Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::PaleOak),
    name: "pale_oak_wood",
    display_name: "Pale Oak Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Pale Oak Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::PaleOak),
    name: "stripped_pale_oak_log",
    display_name: "Stripped Pale Oak Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Pale Oak Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::PaleOak),
    name: "stripped_pale_oak_wood",
    display_name: "Stripped Pale Oak Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Pale Oak Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::PaleOak),
    name: "pale_oak_planks",
    display_name: "Pale Oak Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Pale Oak Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::PaleOak),
    name: "pale_oak_stairs",
    display_name: "Pale Oak Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Pale Oak Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::PaleOak),
    name: "pale_oak_slab",
    display_name: "Pale Oak Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Pale Oak Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::PaleOak),
    name: "pale_oak_fence",
    display_name: "Pale Oak Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Pale Oak Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::PaleOak),
    name: "pale_oak_fence_gate",
    display_name: "Pale Oak Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Pale Oak Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::PaleOak),
    name: "pale_oak_button",
    display_name: "Pale Oak Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Pale Oak Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::PaleOak),
    name: "pale_oak_pressure_plate",
    display_name: "Pale Oak Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Mangrove Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Mangrove),
    name: "mangrove_log",
    display_name: "Mangrove Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Mangrove Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Mangrove),
    name: "mangrove_wood",
    display_name: "Mangrove Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Mangrove Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Mangrove),
    name: "stripped_mangrove_log",
    display_name: "Stripped Mangrove Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Mangrove Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Mangrove),
    name: "stripped_mangrove_wood",
    display_name: "Stripped Mangrove Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Mangrove Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Mangrove),
    name: "mangrove_planks",
    display_name: "Mangrove Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Mangrove Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Mangrove),
    name: "mangrove_stairs",
    display_name: "Mangrove Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Mangrove Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Mangrove),
    name: "mangrove_slab",
    display_name: "Mangrove Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Mangrove Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Mangrove),
    name: "mangrove_fence",
    display_name: "Mangrove Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Mangrove Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Mangrove),
    name: "mangrove_fence_gate",
    display_name: "Mangrove Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Mangrove Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Mangrove),
    name: "mangrove_button",
    display_name: "Mangrove Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Mangrove Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Mangrove),
    name: "mangrove_pressure_plate",
    display_name: "Mangrove Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1646][L1649][L1486] Poplar Log 2 / 2, axis state.
  BlockRow {
    kind: BlockKind::Log(WoodType::Poplar),
    name: "poplar_log",
    display_name: "Poplar Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1646][L1649][L1486] Poplar Wood 2 / 2, all bark.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Poplar),
    name: "poplar_wood",
    display_name: "Poplar Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Poplar Log 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Poplar),
    name: "stripped_poplar_log",
    display_name: "Stripped Poplar Log",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1523][L1649][L1486][L1651] Stripped Poplar Wood 2 / 2.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Poplar),
    name: "stripped_poplar_wood",
    display_name: "Stripped Poplar Wood",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1485] Poplar Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Poplar),
    name: "poplar_planks",
    display_name: "Poplar Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1597][L1650][L1485] Poplar Stairs 2 / 3.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Poplar),
    name: "poplar_stairs",
    display_name: "Poplar Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1598][L1650][L1485] Poplar Slab 2 / 3.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Poplar),
    name: "poplar_slab",
    display_name: "Poplar Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Poplar Fence 2 / 3.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Poplar),
    name: "poplar_fence",
    display_name: "Poplar Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Poplar Fence Gate 2 / 3.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Poplar),
    name: "poplar_fence_gate",
    display_name: "Poplar Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Poplar Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Poplar),
    name: "poplar_button",
    display_name: "Poplar Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Poplar Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Poplar),
    name: "poplar_pressure_plate",
    display_name: "Poplar Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1649][L1523][L1779][L1486][L2039] Block of Bamboo 2 / 2, axis.
  BlockRow {
    kind: BlockKind::Log(WoodType::Bamboo),
    name: "bamboo_block",
    display_name: "Block of Bamboo",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1649][L1523][L1779][L1486][L2039] Stripped Bamboo Block 2 / 2.
  // APPROX hardness: L1649 names Block of Bamboo, not the stripped form.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Bamboo),
    name: "stripped_bamboo_block",
    display_name: "Stripped Bamboo Block",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    flammability: Some(Flammability::LOGS),
    ..WOODEN
  },
  // [L1650][L1644][L1779][L1485] Bamboo Planks 2 / 3.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Bamboo),
    name: "bamboo_planks",
    display_name: "Bamboo Planks",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1597][L1601][L1485] Bamboo Stairs 2 / 3.
  // APPROX display name: inferred from the plank-like woods (L1601).
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Bamboo),
    name: "bamboo_stairs",
    display_name: "Bamboo Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1598][L1601][L1485] Bamboo Slab 2 / 3.
  // APPROX display name: inferred from the plank-like woods (L1601).
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Bamboo),
    name: "bamboo_slab",
    display_name: "Bamboo Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1661][L1485] Bamboo Fence 2 / 3.
  // APPROX display name.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Bamboo),
    name: "bamboo_fence",
    display_name: "Bamboo Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1659][L1485] Bamboo Fence Gate 2 / 3.
  // APPROX display name.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Bamboo),
    name: "bamboo_fence_gate",
    display_name: "Bamboo Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1663][L2136] Bamboo Button (R301): see WOODEN_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Bamboo),
    name: "bamboo_button",
    display_name: "Bamboo Button",
    ..WOODEN_BUTTON
  },
  // [L2138] Bamboo Pressure Plate (R302): see WOODEN_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Bamboo),
    name: "bamboo_pressure_plate",
    display_name: "Bamboo Pressure Plate",
    ..WOODEN_PRESSURE_PLATE
  },
  // [L1650][L1779][L1485] Bamboo Mosaic 2 / 3, flammable 5 / 20.
  // APPROX model cube: L1650 names no shape.
  BlockRow {
    kind: BlockKind::BambooMosaic,
    name: "bamboo_mosaic",
    display_name: "Bamboo Mosaic",
    hardness: 2.0,
    resistance: 3.0,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1601][L1485] Bamboo Mosaic Stairs 2 / 3, flammable 5 / 20.
  // APPROX display name.
  BlockRow {
    kind: BlockKind::BambooMosaicStairs,
    name: "bamboo_mosaic_stairs",
    display_name: "Bamboo Mosaic Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1598][L1601][L1485] Bamboo Mosaic Slab 2 / 3, flammable 5 / 20.
  // APPROX display name.
  BlockRow {
    kind: BlockKind::BambooMosaicSlab,
    name: "bamboo_mosaic_slab",
    display_name: "Bamboo Mosaic Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1759][L1523][L1779][L1651] Crimson Stem 2 / 2, not flammable.
  BlockRow {
    kind: BlockKind::Log(WoodType::Crimson),
    name: "crimson_stem",
    display_name: "Crimson Stem",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1759][L1523][L1651] Crimson Hyphae 2 / 2, not flammable.
  // APPROX axe: L1779 names stems, not hyphae.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Crimson),
    name: "crimson_hyphae",
    display_name: "Crimson Hyphae",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1759][L1523][L1651] Stripped Crimson Stem, not flammable.
  // APPROX 2 / 2 hardness and display name: L1759 names stems only.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Crimson),
    name: "stripped_crimson_stem",
    display_name: "Stripped Crimson Stem",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1759][L1523][L1651] Stripped Crimson Hyphae, not flammable.
  // APPROX 2 / 2 hardness and display name: L1759 names hyphae only.
  // APPROX axe: L1779 names stems, not hyphae.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Crimson),
    name: "stripped_crimson_hyphae",
    display_name: "Stripped Crimson Hyphae",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1650][L1779][L1651] Crimson Planks 2 / 3, not flammable.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Crimson),
    name: "crimson_planks",
    display_name: "Crimson Planks",
    hardness: 2.0,
    resistance: 3.0,
    ..FUNGUS_WOOD
  },
  // [L1650][L1597][L1651] Crimson Stairs 2 / 3, not flammable.
  // APPROX display name.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Crimson),
    name: "crimson_stairs",
    display_name: "Crimson Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..FUNGUS_WOOD
  },
  // [L1650][L1598][L1651] Crimson Slab 2 / 3, not flammable.
  // APPROX display name.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Crimson),
    name: "crimson_slab",
    display_name: "Crimson Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..FUNGUS_WOOD
  },
  // [L1650][L1661][L1651] Crimson Fence 2 / 3, not flammable.
  // APPROX display name.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Crimson),
    name: "crimson_fence",
    display_name: "Crimson Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    ..FUNGUS_WOOD
  },
  // [L1650][L1659][L1651] Crimson Fence Gate 2 / 3, not flammable.
  // APPROX display name.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Crimson),
    name: "crimson_fence_gate",
    display_name: "Crimson Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    ..FUNGUS_WOOD
  },
  // [L1650][L1663][L2136] Crimson Button (R301): see FUNGUS_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Crimson),
    name: "crimson_button",
    display_name: "Crimson Button",
    ..FUNGUS_BUTTON
  },
  // [L2138] Crimson Pressure Plate (R302): see FUNGUS_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Crimson),
    name: "crimson_pressure_plate",
    display_name: "Crimson Pressure Plate",
    ..FUNGUS_PRESSURE_PLATE
  },
  // [L1759][L1523][L1779][L1651] Warped Stem 2 / 2, not flammable.
  BlockRow {
    kind: BlockKind::Log(WoodType::Warped),
    name: "warped_stem",
    display_name: "Warped Stem",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1759][L1523][L1651] Warped Hyphae 2 / 2, not flammable.
  // APPROX axe: L1779 names stems, not hyphae.
  BlockRow {
    kind: BlockKind::Wood(WoodType::Warped),
    name: "warped_hyphae",
    display_name: "Warped Hyphae",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1759][L1523][L1651] Stripped Warped Stem, not flammable.
  // APPROX 2 / 2 hardness and display name: L1759 names stems only.
  BlockRow {
    kind: BlockKind::StrippedLog(WoodType::Warped),
    name: "stripped_warped_stem",
    display_name: "Stripped Warped Stem",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1759][L1523][L1651] Stripped Warped Hyphae, not flammable.
  // APPROX 2 / 2 hardness and display name: L1759 names hyphae only.
  // APPROX axe: L1779 names stems, not hyphae.
  BlockRow {
    kind: BlockKind::StrippedWood(WoodType::Warped),
    name: "stripped_warped_hyphae",
    display_name: "Stripped Warped Hyphae",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..FUNGUS_WOOD
  },
  // [L1650][L1779][L1651] Warped Planks 2 / 3, not flammable.
  BlockRow {
    kind: BlockKind::Planks(WoodType::Warped),
    name: "warped_planks",
    display_name: "Warped Planks",
    hardness: 2.0,
    resistance: 3.0,
    ..FUNGUS_WOOD
  },
  // [L1650][L1597][L1651] Warped Stairs 2 / 3, not flammable.
  // APPROX display name.
  BlockRow {
    kind: BlockKind::WoodStairs(WoodType::Warped),
    name: "warped_stairs",
    display_name: "Warped Stairs",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..FUNGUS_WOOD
  },
  // [L1650][L1598][L1651] Warped Slab 2 / 3, not flammable.
  // APPROX display name.
  BlockRow {
    kind: BlockKind::WoodSlab(WoodType::Warped),
    name: "warped_slab",
    display_name: "Warped Slab",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..FUNGUS_WOOD
  },
  // [L1650][L1661][L1651] Warped Fence 2 / 3, not flammable.
  // APPROX display name.
  // APPROX opacity 0: a fence is not an opaque cube.
  BlockRow {
    kind: BlockKind::Fence(WoodType::Warped),
    name: "warped_fence",
    display_name: "Warped Fence",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::Fence,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    ..FUNGUS_WOOD
  },
  // [L1650][L1659][L1651] Warped Fence Gate 2 / 3, not flammable.
  // APPROX display name.
  // APPROX opacity 0: a gate is not an opaque cube.
  BlockRow {
    kind: BlockKind::FenceGate(WoodType::Warped),
    name: "warped_fence_gate",
    display_name: "Warped Fence Gate",
    hardness: 2.0,
    resistance: 3.0,
    model: BlockModel::FenceGate,
    properties: PropertySpec::FENCE_GATE,
    opacity: 0,
    ..FUNGUS_WOOD
  },
  // [L1650][L1663][L2136] Warped Button (R301): see FUNGUS_BUTTON.
  BlockRow {
    kind: BlockKind::WoodButton(WoodType::Warped),
    name: "warped_button",
    display_name: "Warped Button",
    ..FUNGUS_BUTTON
  },
  // [L2138] Warped Pressure Plate (R302): see FUNGUS_PRESSURE_PLATE.
  BlockRow {
    kind: BlockKind::WoodPressurePlate(WoodType::Warped),
    name: "warped_pressure_plate",
    display_name: "Warped Pressure Plate",
    ..FUNGUS_PRESSURE_PLATE
  },
  // [L1649][L1485] Mangrove Roots 0.7 / 0.7.
  // APPROX ignited_by_lava: L1496 says "and similar", roots not named.
  BlockRow {
    kind: BlockKind::MangroveRoots,
    name: "mangrove_roots",
    display_name: "Mangrove Roots",
    hardness: 0.7,
    resistance: 0.7,
    flammability: Some(Flammability::PLANKS),
    ..WOODEN
  },
  // [L1650][L1655][L1484] Oak Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Oak),
    name: "oak_door",
    display_name: "Oak Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Spruce Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Spruce),
    name: "spruce_door",
    display_name: "Spruce Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Birch Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Birch),
    name: "birch_door",
    display_name: "Birch Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Jungle Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Jungle),
    name: "jungle_door",
    display_name: "Jungle Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Acacia Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Acacia),
    name: "acacia_door",
    display_name: "Acacia Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Cherry Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Cherry),
    name: "cherry_door",
    display_name: "Cherry Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Dark Oak Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::DarkOak),
    name: "dark_oak_door",
    display_name: "Dark Oak Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Pale Oak Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::PaleOak),
    name: "pale_oak_door",
    display_name: "Pale Oak Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Mangrove Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Mangrove),
    name: "mangrove_door",
    display_name: "Mangrove Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Poplar Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Poplar),
    name: "poplar_door",
    display_name: "Poplar Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1484] Bamboo Door 3 / 3 (R372).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Bamboo),
    name: "bamboo_door",
    display_name: "Bamboo Door",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_DOOR
  },
  // [L1650][L1655][L1651] Crimson Door 3 / 3 (R372), not flammable (L1651).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Crimson),
    name: "crimson_door",
    display_name: "Crimson Door",
    ..FUNGUS_DOOR
  },
  // [L1650][L1655][L1651] Warped Door 3 / 3 (R372), not flammable (L1651).
  // Opened by a use, power, and wind (L1655); halves are states (L1525).
  BlockRow {
    kind: BlockKind::WoodDoor(WoodType::Warped),
    name: "warped_door",
    display_name: "Warped Door",
    ..FUNGUS_DOOR
  },
  // [L1650][L1657][L1651] Oak Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Oak),
    name: "oak_trapdoor",
    display_name: "Oak Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Spruce Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Spruce),
    name: "spruce_trapdoor",
    display_name: "Spruce Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Birch Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Birch),
    name: "birch_trapdoor",
    display_name: "Birch Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Jungle Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Jungle),
    name: "jungle_trapdoor",
    display_name: "Jungle Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Acacia Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Acacia),
    name: "acacia_trapdoor",
    display_name: "Acacia Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Cherry Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Cherry),
    name: "cherry_trapdoor",
    display_name: "Cherry Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Dark Oak Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::DarkOak),
    name: "dark_oak_trapdoor",
    display_name: "Dark Oak Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Pale Oak Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::PaleOak),
    name: "pale_oak_trapdoor",
    display_name: "Pale Oak Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Mangrove Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Mangrove),
    name: "mangrove_trapdoor",
    display_name: "Mangrove Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Poplar Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Poplar),
    name: "poplar_trapdoor",
    display_name: "Poplar Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Bamboo Trapdoor 3 / 3 (R373).
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Bamboo),
    name: "bamboo_trapdoor",
    display_name: "Bamboo Trapdoor",
    flammability: Some(Flammability::PLANKS),
    ..WOODEN_TRAPDOOR
  },
  // [L1650][L1657][L1651] Crimson Trapdoor 3 / 3 (R373), not flammable.
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Crimson),
    name: "crimson_trapdoor",
    display_name: "Crimson Trapdoor",
    ..FUNGUS_TRAPDOOR
  },
  // [L1650][L1657][L1651] Warped Trapdoor 3 / 3 (R373), not flammable.
  // Opened by a use, power, and wind (L1657, L2085, L2162).
  BlockRow {
    kind: BlockKind::WoodTrapdoor(WoodType::Warped),
    name: "warped_trapdoor",
    display_name: "Warped Trapdoor",
    ..FUNGUS_TRAPDOOR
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
  use crate::{BlockKind, BlockModel, PropertySpec, WoodType};

  use super::WOOD_FAMILIES;

  #[test]
  fn r372_every_wood_has_one_door_row_with_the_door_model() {
    for wood in WoodType::ALL {
      let kind = BlockKind::WoodDoor(wood);
      let rows: Vec<_> =
        WOOD_FAMILIES.iter().filter(|r| r.kind == kind).collect();
      assert_eq!(rows.len(), 1, "{kind:?} has one row");
      let row = rows[0];
      assert_eq!(row.model, BlockModel::Door, "L1655");
      assert_eq!(row.properties, PropertySpec::DOOR, "L1525, L1528");
      assert_eq!((row.hardness, row.resistance), (3.0, 3.0), "L1650");
    }
  }

  #[test]
  fn r372_the_fungus_doors_do_not_burn_or_catch_lava() {
    for wood in [WoodType::Crimson, WoodType::Warped] {
      let row = WOOD_FAMILIES
        .iter()
        .find(|r| r.kind == BlockKind::WoodDoor(wood))
        .expect("a row");
      assert!(row.flammability.is_none(), "L1651");
      assert!(!row.ignited_by_lava, "L1496 names no fungus door");
    }
  }

  #[test]
  fn r373_every_wood_has_one_trapdoor_row_with_the_trapdoor_model() {
    for wood in WoodType::ALL {
      let kind = BlockKind::WoodTrapdoor(wood);
      let rows: Vec<_> =
        WOOD_FAMILIES.iter().filter(|r| r.kind == kind).collect();
      assert_eq!(rows.len(), 1, "{kind:?} has one row");
      let row = rows[0];
      assert_eq!(row.model, BlockModel::Trapdoor, "L1554, L1657");
      assert_eq!(row.properties, PropertySpec::TRAPDOOR, "L1657");
      assert_eq!((row.hardness, row.resistance), (3.0, 3.0), "L1650");
    }
  }

  #[test]
  fn r373_the_fungus_trapdoors_do_not_burn_or_catch_lava() {
    for wood in [WoodType::Crimson, WoodType::Warped] {
      let row = WOOD_FAMILIES
        .iter()
        .find(|r| r.kind == BlockKind::WoodTrapdoor(wood))
        .expect("a row");
      assert!(row.flammability.is_none(), "L1651");
      assert!(!row.ignited_by_lava, "L1496 names no fungus trapdoor");
    }
  }

  #[test]
  fn r373_the_tree_trapdoors_burn_as_their_planks_do() {
    let fungus = [WoodType::Crimson, WoodType::Warped];
    for wood in WoodType::ALL.into_iter().filter(|w| !fungus.contains(w)) {
      let row = WOOD_FAMILIES
        .iter()
        .find(|r| r.kind == BlockKind::WoodTrapdoor(wood))
        .expect("a row");
      assert!(row.flammability.is_some(), "{wood:?}, L1651");
    }
  }
}
