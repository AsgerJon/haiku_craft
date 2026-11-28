//! Spec 4.4.9 (L1698-L1711): expected rows 113.
//!
//! Kinds: `Wool(c)`, `Carpet(c)`, `DyedTerracotta(c)`, `Concrete(c)`,
//! `ConcretePowder(c)`, `Bed(c)`, `GlazedTerracotta(c)` (1.4 / 1.4,
//! `PropertySpec::HORIZONTAL_FACING` (L1707)) for the 16 `DyeColor`s, and
//! plain Terracotta (L1706). Beds use `PropertySpec::BED`,
//! `BlockLoot::BedHead`, `item_stack: Some(1)` (L2367), bounce 0.75 and
//! fall factor 0.5 (L1711).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, DyeColor, Flammability, PropertySpec,
  StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1704, L1706): a pickaxe is needed (no tier is stated),
/// and the block drops itself (L1465).
const PICKAXE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  ..BlockRow::SOLID
};

/// The dyed block family of Spec 4.4.9 (L1698-L1711), one row per block.
pub(crate) const DYED_BLOCKS: &[BlockRow] = &[
  // [L1701][L1487][L1496] White Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::White),
    name: "white_wool",
    display_name: "White Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Orange Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Orange),
    name: "orange_wool",
    display_name: "Orange Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Magenta Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Magenta),
    name: "magenta_wool",
    display_name: "Magenta Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Light Blue Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::LightBlue),
    name: "light_blue_wool",
    display_name: "Light Blue Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Yellow Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Yellow),
    name: "yellow_wool",
    display_name: "Yellow Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Lime Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Lime),
    name: "lime_wool",
    display_name: "Lime Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Pink Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Pink),
    name: "pink_wool",
    display_name: "Pink Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Gray Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Gray),
    name: "gray_wool",
    display_name: "Gray Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Light Gray Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::LightGray),
    name: "light_gray_wool",
    display_name: "Light Gray Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Cyan Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Cyan),
    name: "cyan_wool",
    display_name: "Cyan Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Purple Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Purple),
    name: "purple_wool",
    display_name: "Purple Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Blue Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Blue),
    name: "blue_wool",
    display_name: "Blue Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Brown Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Brown),
    name: "brown_wool",
    display_name: "Brown Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Green Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Green),
    name: "green_wool",
    display_name: "Green Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Red Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Red),
    name: "red_wool",
    display_name: "Red Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1701][L1487][L1496] Black Wool 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Wool(DyeColor::Black),
    name: "black_wool",
    display_name: "Black Wool",
    hardness: 0.8,
    resistance: 0.8,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] White Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::White),
    name: "white_wool_carpet",
    display_name: "White Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Orange Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Orange),
    name: "orange_wool_carpet",
    display_name: "Orange Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Magenta Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Magenta),
    name: "magenta_wool_carpet",
    display_name: "Magenta Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Light Blue Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::LightBlue),
    name: "light_blue_wool_carpet",
    display_name: "Light Blue Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Yellow Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Yellow),
    name: "yellow_wool_carpet",
    display_name: "Yellow Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Lime Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Lime),
    name: "lime_wool_carpet",
    display_name: "Lime Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Pink Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Pink),
    name: "pink_wool_carpet",
    display_name: "Pink Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Gray Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Gray),
    name: "gray_wool_carpet",
    display_name: "Gray Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Light Gray Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::LightGray),
    name: "light_gray_wool_carpet",
    display_name: "Light Gray Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Cyan Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Cyan),
    name: "cyan_wool_carpet",
    display_name: "Cyan Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Purple Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Purple),
    name: "purple_wool_carpet",
    display_name: "Purple Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Blue Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Blue),
    name: "blue_wool_carpet",
    display_name: "Blue Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Brown Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Brown),
    name: "brown_wool_carpet",
    display_name: "Brown Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Green Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Green),
    name: "green_wool_carpet",
    display_name: "Green Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Red Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Red),
    name: "red_wool_carpet",
    display_name: "Red Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1703][L1558][L1488][L1496][L1862] Black Wool Carpet 0.1 / 0.1.
  // APPROX: opacity 0 and no solid flags (thin cover, as PLANT).
  BlockRow {
    kind: BlockKind::Carpet(DyeColor::Black),
    name: "black_wool_carpet",
    display_name: "Black Wool Carpet",
    hardness: 0.1,
    resistance: 0.1,
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability::CARPET),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1704] White Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::White),
    name: "white_concrete",
    display_name: "White Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Orange Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Orange),
    name: "orange_concrete",
    display_name: "Orange Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Magenta Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Magenta),
    name: "magenta_concrete",
    display_name: "Magenta Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Light Blue Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::LightBlue),
    name: "light_blue_concrete",
    display_name: "Light Blue Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Yellow Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Yellow),
    name: "yellow_concrete",
    display_name: "Yellow Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Lime Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Lime),
    name: "lime_concrete",
    display_name: "Lime Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Pink Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Pink),
    name: "pink_concrete",
    display_name: "Pink Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Gray Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Gray),
    name: "gray_concrete",
    display_name: "Gray Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Light Gray Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::LightGray),
    name: "light_gray_concrete",
    display_name: "Light Gray Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Cyan Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Cyan),
    name: "cyan_concrete",
    display_name: "Cyan Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Purple Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Purple),
    name: "purple_concrete",
    display_name: "Purple Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Blue Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Blue),
    name: "blue_concrete",
    display_name: "Blue Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Brown Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Brown),
    name: "brown_concrete",
    display_name: "Brown Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Green Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Green),
    name: "green_concrete",
    display_name: "Green Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Red Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Red),
    name: "red_concrete",
    display_name: "Red Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1704] Black Concrete 1.8 / 1.8.
  BlockRow {
    kind: BlockKind::Concrete(DyeColor::Black),
    name: "black_concrete",
    display_name: "Black Concrete",
    hardness: 1.8,
    resistance: 1.8,
    ..PICKAXE
  },
  // [L1705][L1781][L1504] White Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::White),
    name: "white_concrete_powder",
    display_name: "White Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Orange Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Orange),
    name: "orange_concrete_powder",
    display_name: "Orange Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Magenta Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Magenta),
    name: "magenta_concrete_powder",
    display_name: "Magenta Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Light Blue Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::LightBlue),
    name: "light_blue_concrete_powder",
    display_name: "Light Blue Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Yellow Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Yellow),
    name: "yellow_concrete_powder",
    display_name: "Yellow Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Lime Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Lime),
    name: "lime_concrete_powder",
    display_name: "Lime Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Pink Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Pink),
    name: "pink_concrete_powder",
    display_name: "Pink Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Gray Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Gray),
    name: "gray_concrete_powder",
    display_name: "Gray Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Light Gray Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::LightGray),
    name: "light_gray_concrete_powder",
    display_name: "Light Gray Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Cyan Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Cyan),
    name: "cyan_concrete_powder",
    display_name: "Cyan Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Purple Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Purple),
    name: "purple_concrete_powder",
    display_name: "Purple Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Blue Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Blue),
    name: "blue_concrete_powder",
    display_name: "Blue Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Brown Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Brown),
    name: "brown_concrete_powder",
    display_name: "Brown Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Green Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Green),
    name: "green_concrete_powder",
    display_name: "Green Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Red Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Red),
    name: "red_concrete_powder",
    display_name: "Red Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1705][L1781][L1504] Black Concrete Powder 0.5 / 0.5.
  BlockRow {
    kind: BlockKind::ConcretePowder(DyeColor::Black),
    name: "black_concrete_powder",
    display_name: "Black Concrete Powder",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Shovel),
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..BlockRow::SOLID
  },
  // [L1706] White Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::White),
    name: "white_terracotta",
    display_name: "White Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Orange Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Orange),
    name: "orange_terracotta",
    display_name: "Orange Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Magenta Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Magenta),
    name: "magenta_terracotta",
    display_name: "Magenta Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Light Blue Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::LightBlue),
    name: "light_blue_terracotta",
    display_name: "Light Blue Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Yellow Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Yellow),
    name: "yellow_terracotta",
    display_name: "Yellow Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Lime Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Lime),
    name: "lime_terracotta",
    display_name: "Lime Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Pink Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Pink),
    name: "pink_terracotta",
    display_name: "Pink Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Gray Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Gray),
    name: "gray_terracotta",
    display_name: "Gray Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Light Gray Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::LightGray),
    name: "light_gray_terracotta",
    display_name: "Light Gray Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Cyan Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Cyan),
    name: "cyan_terracotta",
    display_name: "Cyan Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Purple Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Purple),
    name: "purple_terracotta",
    display_name: "Purple Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Blue Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Blue),
    name: "blue_terracotta",
    display_name: "Blue Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Brown Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Brown),
    name: "brown_terracotta",
    display_name: "Brown Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Green Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Green),
    name: "green_terracotta",
    display_name: "Green Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Red Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Red),
    name: "red_terracotta",
    display_name: "Red Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1706] Black Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::DyedTerracotta(DyeColor::Black),
    name: "black_terracotta",
    display_name: "Black Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1707] White Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::White),
    name: "white_glazed_terracotta",
    display_name: "White Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Orange Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Orange),
    name: "orange_glazed_terracotta",
    display_name: "Orange Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Magenta Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Magenta),
    name: "magenta_glazed_terracotta",
    display_name: "Magenta Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Light Blue Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::LightBlue),
    name: "light_blue_glazed_terracotta",
    display_name: "Light Blue Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Yellow Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Yellow),
    name: "yellow_glazed_terracotta",
    display_name: "Yellow Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Lime Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Lime),
    name: "lime_glazed_terracotta",
    display_name: "Lime Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Pink Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Pink),
    name: "pink_glazed_terracotta",
    display_name: "Pink Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Gray Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Gray),
    name: "gray_glazed_terracotta",
    display_name: "Gray Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Light Gray Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::LightGray),
    name: "light_gray_glazed_terracotta",
    display_name: "Light Gray Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Cyan Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Cyan),
    name: "cyan_glazed_terracotta",
    display_name: "Cyan Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Purple Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Purple),
    name: "purple_glazed_terracotta",
    display_name: "Purple Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Blue Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Blue),
    name: "blue_glazed_terracotta",
    display_name: "Blue Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Brown Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Brown),
    name: "brown_glazed_terracotta",
    display_name: "Brown Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Green Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Green),
    name: "green_glazed_terracotta",
    display_name: "Green Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Red Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Red),
    name: "red_glazed_terracotta",
    display_name: "Red Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1707] Black Glazed Terracotta 1.4 / 1.4, pickaxe, facing.
  BlockRow {
    kind: BlockKind::GlazedTerracotta(DyeColor::Black),
    name: "black_glazed_terracotta",
    display_name: "Black Glazed Terracotta",
    hardness: 1.4,
    resistance: 1.4,
    properties: PropertySpec::HORIZONTAL_FACING,
    ..PICKAXE
  },
  // [L1706][L1582] Terracotta 1.25 / 4.2.
  BlockRow {
    kind: BlockKind::Terracotta,
    name: "terracotta",
    display_name: "Terracotta",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1711][L1530][L1564][L2367] White Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::White),
    name: "white_bed",
    display_name: "White Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Orange Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Orange),
    name: "orange_bed",
    display_name: "Orange Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Magenta Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Magenta),
    name: "magenta_bed",
    display_name: "Magenta Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Light Blue Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::LightBlue),
    name: "light_blue_bed",
    display_name: "Light Blue Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Yellow Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Yellow),
    name: "yellow_bed",
    display_name: "Yellow Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Lime Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Lime),
    name: "lime_bed",
    display_name: "Lime Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Pink Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Pink),
    name: "pink_bed",
    display_name: "Pink Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Gray Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Gray),
    name: "gray_bed",
    display_name: "Gray Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Light Gray Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::LightGray),
    name: "light_gray_bed",
    display_name: "Light Gray Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Cyan Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Cyan),
    name: "cyan_bed",
    display_name: "Cyan Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Purple Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Purple),
    name: "purple_bed",
    display_name: "Purple Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Blue Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Blue),
    name: "blue_bed",
    display_name: "Blue Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Brown Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Brown),
    name: "brown_bed",
    display_name: "Brown Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Green Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Green),
    name: "green_bed",
    display_name: "Green Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Red Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Red),
    name: "red_bed",
    display_name: "Red Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1711][L1530][L1564][L2367] Black Bed 0.2 / 0.2; 2 blocks.
  // APPROX: opacity 0, not a full cube (as slabs and stairs).
  BlockRow {
    kind: BlockKind::Bed(DyeColor::Black),
    name: "black_bed",
    display_name: "Black Bed",
    hardness: 0.2,
    resistance: 0.2,
    model: BlockModel::Bed,
    properties: PropertySpec::BED,
    loot: BlockLoot::BedHead,
    opacity: 0,
    bounce: 0.75,
    fall_damage_factor: 0.5,
    item_stack: Some(1),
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
