//! Spec 4.4.5, 4.1.5 (L1642-L1671)(L1485-L1486): expected rows 91.
//!
//! Kinds: for each of the 10 `WoodType`s, `Log`, `Wood`, `StrippedLog`,
//! `StrippedWood` (`Column`, `PropertySpec::AXIS`, 5 / 5), `Planks`,
//! `WoodStairs`, `WoodSlab`, `Fence`, `FenceGate` (5 / 20); plus
//! MangroveRoots (L1649). Doors, trapdoors, buttons, and pressure plates are
//! SHOULD (architecture 3.12, R76) and have no rows.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, Flammability, PropertySpec, ToolKind,
  WoodType,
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

/// The tree woods and Mangrove Roots of Spec 4.4.5 (L1642-L1671).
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
