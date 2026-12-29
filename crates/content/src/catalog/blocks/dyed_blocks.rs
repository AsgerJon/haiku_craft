//! Spec 4.4.9 (L1698-L1711): expected rows 194.
//!
//! Kinds: `Wool(c)`, `Carpet(c)`, `DyedTerracotta(c)`, `Concrete(c)`,
//! `ConcretePowder(c)`, `Bed(c)`, `GlazedTerracotta(c)` (1.4 / 1.4,
//! `PropertySpec::HORIZONTAL_FACING` (L1707)) for the 16 `DyeColor`s, and
//! plain Terracotta (L1706). Wool slabs and stairs (`WoolSlab(c)`,
//! `WoolStairs(c)`, L1702) and concrete slabs and stairs (`ConcreteSlab(c)`,
//! `ConcreteStairs(c)`, L1704) copy their base block (L1597, L1598); the
//! concrete ones are APPROX in resistance. Beds use `PropertySpec::BED`,
//! `BlockLoot::BedHead`, `item_stack: Some(1)` (L2367), bounce 0.75 and
//! fall factor 0.5 (L1711). Candles (R235) are the plain `Candle` and the
//! 16 `DyedCandle(c)`, at the end of the table, with
//! `PropertySpec::CANDLES`. Candle Cakes (R260) are the plain
//! `CandleCake` and the 16 `DyedCandleCake(c)`, after the candles, with
//! `PropertySpec::LIT`; each drops one candle of its colour.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, DyeColor, Flammability, ItemKind,
  PropertyKey, PropertySpec, RenderLayer, SilkRule, StateFlags, ToolKind,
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

/// Shared rule for the candles (L1709, L1862, L1512, R235): 0.1 / 0.1, the
/// `CANDLES` schema (one to four, lit, and water), and washed away by
/// flowing fluids. Lit, a candle gives 3 light per candle (L1735, R236):
/// `light` is that 3, and the registry multiplies it by the count.
/// APPROX: no tool is named, so requires_tool is false. APPROX: the flags
/// are WASHABLE only, as L1862 names the washing and no other flag. APPROX:
/// no opacity is named, so the candle does not block light; the Cutout
/// layer is APPROX too, as the spec gives none. APPROX (R675): every candle
/// that stands there drops, as with petals and pickles, for the spec names
/// no drop and one of four would lose three.
const CANDLE: BlockRow = BlockRow {
  loot: BlockLoot::Amount {
    key: PropertyKey::Candles,
  },
  hardness: 0.1,
  resistance: 0.1,
  model: BlockModel::Candle,
  properties: PropertySpec::CANDLES,
  opacity: 0,
  light: 3,
  flags: StateFlags::WASHABLE,
  render_layer: RenderLayer::Cutout,
  ..BlockRow::SOLID
};

/// Shared rule for the Candle Cakes (L1709, L1735, L1564, R260): 0.5 / 0.5
/// (L1709), the `LIT` schema, and light 3 while lit (L1735, `light` is not
/// multiplied). The model is the cake with a candle on its top
/// (`BlockModel::CandleCake`). Eating is not built (R239). APPROX: no tool
/// is named, so requires_tool is false. APPROX: the stack of 1 is the
/// Cake's (L2367), as the spec gives no stack for the Candle Cake. APPROX:
/// the Cutout layer, as the candle's picture is cut out, and opacity 0, as
/// the Cake's partial model. The flags are NONE: L1862 names candles for
/// washing but not Candle Cakes. It "drops only the candle" (L1709), so
/// Silk Touch does not lift it whole (R675). Gaps: the push rule (L2266),
/// and the flint and steel lighting, since L2277 names Candles only.
const CANDLE_CAKE: BlockRow = BlockRow {
  silk: SilkRule::NoDifference,
  hardness: 0.5,
  resistance: 0.5,
  model: BlockModel::CandleCake,
  properties: PropertySpec::LIT,
  opacity: 0,
  light: 3,
  flags: StateFlags::NONE,
  render_layer: RenderLayer::Cutout,
  item_stack: Some(1),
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
  // [L1598][L1702] White Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::White),
    name: "white_wool_slab",
    display_name: "White Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] White Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::White),
    name: "white_wool_stairs",
    display_name: "White Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Orange Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Orange),
    name: "orange_wool_slab",
    display_name: "Orange Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Orange Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Orange),
    name: "orange_wool_stairs",
    display_name: "Orange Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Magenta Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Magenta),
    name: "magenta_wool_slab",
    display_name: "Magenta Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Magenta Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Magenta),
    name: "magenta_wool_stairs",
    display_name: "Magenta Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Light Blue Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::LightBlue),
    name: "light_blue_wool_slab",
    display_name: "Light Blue Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Light Blue Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::LightBlue),
    name: "light_blue_wool_stairs",
    display_name: "Light Blue Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Yellow Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Yellow),
    name: "yellow_wool_slab",
    display_name: "Yellow Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Yellow Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Yellow),
    name: "yellow_wool_stairs",
    display_name: "Yellow Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Lime Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Lime),
    name: "lime_wool_slab",
    display_name: "Lime Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Lime Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Lime),
    name: "lime_wool_stairs",
    display_name: "Lime Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Pink Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Pink),
    name: "pink_wool_slab",
    display_name: "Pink Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Pink Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Pink),
    name: "pink_wool_stairs",
    display_name: "Pink Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Gray Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Gray),
    name: "gray_wool_slab",
    display_name: "Gray Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Gray Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Gray),
    name: "gray_wool_stairs",
    display_name: "Gray Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Light Gray Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::LightGray),
    name: "light_gray_wool_slab",
    display_name: "Light Gray Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Light Gray Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::LightGray),
    name: "light_gray_wool_stairs",
    display_name: "Light Gray Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Cyan Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Cyan),
    name: "cyan_wool_slab",
    display_name: "Cyan Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Cyan Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Cyan),
    name: "cyan_wool_stairs",
    display_name: "Cyan Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Purple Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Purple),
    name: "purple_wool_slab",
    display_name: "Purple Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Purple Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Purple),
    name: "purple_wool_stairs",
    display_name: "Purple Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Blue Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Blue),
    name: "blue_wool_slab",
    display_name: "Blue Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Blue Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Blue),
    name: "blue_wool_stairs",
    display_name: "Blue Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Brown Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Brown),
    name: "brown_wool_slab",
    display_name: "Brown Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Brown Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Brown),
    name: "brown_wool_stairs",
    display_name: "Brown Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Green Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Green),
    name: "green_wool_slab",
    display_name: "Green Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Green Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Green),
    name: "green_wool_stairs",
    display_name: "Green Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Red Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Red),
    name: "red_wool_slab",
    display_name: "Red Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Red Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Red),
    name: "red_wool_stairs",
    display_name: "Red Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1598][L1702] Black Wool Slab 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolSlab(DyeColor::Black),
    name: "black_wool_slab",
    display_name: "Black Wool Slab",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    flammability: Some(Flammability::LEAVES),
    ignited_by_lava: true,
    ..BlockRow::SOLID
  },
  // [L1597][L1702] Black Wool Stairs 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::WoolStairs(DyeColor::Black),
    name: "black_wool_stairs",
    display_name: "Black Wool Stairs",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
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
  // [L1598][L1704] White Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::White),
    name: "white_concrete_slab",
    display_name: "White Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] White Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::White),
    name: "white_concrete_stairs",
    display_name: "White Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Orange Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Orange),
    name: "orange_concrete_slab",
    display_name: "Orange Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Orange Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Orange),
    name: "orange_concrete_stairs",
    display_name: "Orange Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Magenta Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Magenta),
    name: "magenta_concrete_slab",
    display_name: "Magenta Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Magenta Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Magenta),
    name: "magenta_concrete_stairs",
    display_name: "Magenta Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Light Blue Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::LightBlue),
    name: "light_blue_concrete_slab",
    display_name: "Light Blue Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Light Blue Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::LightBlue),
    name: "light_blue_concrete_stairs",
    display_name: "Light Blue Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Yellow Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Yellow),
    name: "yellow_concrete_slab",
    display_name: "Yellow Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Yellow Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Yellow),
    name: "yellow_concrete_stairs",
    display_name: "Yellow Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Lime Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Lime),
    name: "lime_concrete_slab",
    display_name: "Lime Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Lime Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Lime),
    name: "lime_concrete_stairs",
    display_name: "Lime Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Pink Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Pink),
    name: "pink_concrete_slab",
    display_name: "Pink Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Pink Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Pink),
    name: "pink_concrete_stairs",
    display_name: "Pink Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Gray Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Gray),
    name: "gray_concrete_slab",
    display_name: "Gray Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Gray Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Gray),
    name: "gray_concrete_stairs",
    display_name: "Gray Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Light Gray Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::LightGray),
    name: "light_gray_concrete_slab",
    display_name: "Light Gray Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Light Gray Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::LightGray),
    name: "light_gray_concrete_stairs",
    display_name: "Light Gray Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Cyan Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Cyan),
    name: "cyan_concrete_slab",
    display_name: "Cyan Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Cyan Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Cyan),
    name: "cyan_concrete_stairs",
    display_name: "Cyan Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Purple Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Purple),
    name: "purple_concrete_slab",
    display_name: "Purple Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Purple Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Purple),
    name: "purple_concrete_stairs",
    display_name: "Purple Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Blue Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Blue),
    name: "blue_concrete_slab",
    display_name: "Blue Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Blue Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Blue),
    name: "blue_concrete_stairs",
    display_name: "Blue Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Brown Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Brown),
    name: "brown_concrete_slab",
    display_name: "Brown Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Brown Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Brown),
    name: "brown_concrete_stairs",
    display_name: "Brown Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Green Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Green),
    name: "green_concrete_slab",
    display_name: "Green Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Green Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Green),
    name: "green_concrete_stairs",
    display_name: "Green Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Red Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Red),
    name: "red_concrete_slab",
    display_name: "Red Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Red Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Red),
    name: "red_concrete_stairs",
    display_name: "Red Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
    ..PICKAXE
  },
  // [L1598][L1704] Black Concrete Slab 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteSlab(DyeColor::Black),
    name: "black_concrete_slab",
    display_name: "Black Concrete Slab",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Slab,
    properties: PropertySpec::SLAB,
    loot: BlockLoot::Slab,
    ..PICKAXE
  },
  // [L1597][L1704] Black Concrete Stairs 1.8 / 1.8.
  // APPROX: resistance 1.8; L1704 gives one value for the family.
  BlockRow {
    kind: BlockKind::ConcreteStairs(DyeColor::Black),
    name: "black_concrete_stairs",
    display_name: "Black Concrete Stairs",
    hardness: 1.8,
    resistance: 1.8,
    model: BlockModel::Stairs,
    properties: PropertySpec::STAIRS,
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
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
    // CSV (textures/minecraft_mining_data.csv): tool axe.
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1709][L2836] Candle: the undyed candle, string over honeycomb (L2836).
  // The APPROX rules of the shared CANDLE apply to every candle row below.
  BlockRow {
    kind: BlockKind::Candle,
    name: "candle",
    display_name: "Candle",
    ..CANDLE
  },
  // [L1709][L2836] White Candle: a Candle dyed white (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::White),
    name: "white_candle",
    display_name: "White Candle",
    ..CANDLE
  },
  // [L1709][L2836] Orange Candle: a Candle dyed orange (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Orange),
    name: "orange_candle",
    display_name: "Orange Candle",
    ..CANDLE
  },
  // [L1709][L2836] Magenta Candle: a Candle dyed magenta (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Magenta),
    name: "magenta_candle",
    display_name: "Magenta Candle",
    ..CANDLE
  },
  // [L1709][L2836] Light Blue Candle: a Candle dyed light blue (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::LightBlue),
    name: "light_blue_candle",
    display_name: "Light Blue Candle",
    ..CANDLE
  },
  // [L1709][L2836] Yellow Candle: a Candle dyed yellow (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Yellow),
    name: "yellow_candle",
    display_name: "Yellow Candle",
    ..CANDLE
  },
  // [L1709][L2836] Lime Candle: a Candle dyed lime (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Lime),
    name: "lime_candle",
    display_name: "Lime Candle",
    ..CANDLE
  },
  // [L1709][L2836] Pink Candle: a Candle dyed pink (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Pink),
    name: "pink_candle",
    display_name: "Pink Candle",
    ..CANDLE
  },
  // [L1709][L2836] Gray Candle: a Candle dyed gray (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Gray),
    name: "gray_candle",
    display_name: "Gray Candle",
    ..CANDLE
  },
  // [L1709][L2836] Light Gray Candle: a Candle dyed light gray (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::LightGray),
    name: "light_gray_candle",
    display_name: "Light Gray Candle",
    ..CANDLE
  },
  // [L1709][L2836] Cyan Candle: a Candle dyed cyan (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Cyan),
    name: "cyan_candle",
    display_name: "Cyan Candle",
    ..CANDLE
  },
  // [L1709][L2836] Purple Candle: a Candle dyed purple (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Purple),
    name: "purple_candle",
    display_name: "Purple Candle",
    ..CANDLE
  },
  // [L1709][L2836] Blue Candle: a Candle dyed blue (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Blue),
    name: "blue_candle",
    display_name: "Blue Candle",
    ..CANDLE
  },
  // [L1709][L2836] Brown Candle: a Candle dyed brown (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Brown),
    name: "brown_candle",
    display_name: "Brown Candle",
    ..CANDLE
  },
  // [L1709][L2836] Green Candle: a Candle dyed green (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Green),
    name: "green_candle",
    display_name: "Green Candle",
    ..CANDLE
  },
  // [L1709][L2836] Red Candle: a Candle dyed red (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Red),
    name: "red_candle",
    display_name: "Red Candle",
    ..CANDLE
  },
  // [L1709][L2836] Black Candle: a Candle dyed black (L2836).
  BlockRow {
    kind: BlockKind::DyedCandle(DyeColor::Black),
    name: "black_candle",
    display_name: "Black Candle",
    ..CANDLE
  },
  // [L1709][L1735][L1564] Candle Cake: a Cake with the plain Candle on top
  // (R260). It drops one Candle, and the cake is lost (L1709).
  BlockRow {
    kind: BlockKind::CandleCake,
    name: "candle_cake",
    display_name: "Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Candle),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] White Candle Cake: a White Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::White),
    name: "white_candle_cake",
    display_name: "White Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::White)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Orange Candle Cake: an Orange Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Orange),
    name: "orange_candle_cake",
    display_name: "Orange Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Orange)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Magenta Candle Cake: a Magenta Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Magenta),
    name: "magenta_candle_cake",
    display_name: "Magenta Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Magenta)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Light Blue Candle Cake: a Light Blue Candle on a
  // Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::LightBlue),
    name: "light_blue_candle_cake",
    display_name: "Light Blue Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::LightBlue)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Yellow Candle Cake: a Yellow Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Yellow),
    name: "yellow_candle_cake",
    display_name: "Yellow Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Yellow)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Lime Candle Cake: a Lime Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Lime),
    name: "lime_candle_cake",
    display_name: "Lime Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Lime)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Pink Candle Cake: a Pink Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Pink),
    name: "pink_candle_cake",
    display_name: "Pink Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Pink)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Gray Candle Cake: a Gray Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Gray),
    name: "gray_candle_cake",
    display_name: "Gray Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Gray)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Light Gray Candle Cake: a Light Gray Candle on a
  // Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::LightGray),
    name: "light_gray_candle_cake",
    display_name: "Light Gray Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::LightGray)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Cyan Candle Cake: a Cyan Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Cyan),
    name: "cyan_candle_cake",
    display_name: "Cyan Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Cyan)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Purple Candle Cake: a Purple Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Purple),
    name: "purple_candle_cake",
    display_name: "Purple Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Purple)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Blue Candle Cake: a Blue Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Blue),
    name: "blue_candle_cake",
    display_name: "Blue Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Blue)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Brown Candle Cake: a Brown Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Brown),
    name: "brown_candle_cake",
    display_name: "Brown Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Brown)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Green Candle Cake: a Green Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Green),
    name: "green_candle_cake",
    display_name: "Green Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Green)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Red Candle Cake: a Red Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Red),
    name: "red_candle_cake",
    display_name: "Red Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Red)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
  },
  // [L1709][L1735][L1564] Black Candle Cake: a Black Candle on a Cake.
  BlockRow {
    kind: BlockKind::DyedCandleCake(DyeColor::Black),
    name: "black_candle_cake",
    display_name: "Black Candle Cake",
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DyedCandle(DyeColor::Black)),
      min: 1,
      max: 1,
    },
    ..CANDLE_CAKE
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
