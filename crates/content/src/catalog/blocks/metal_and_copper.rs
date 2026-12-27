//! Spec 4.4.10 (L1714-L1720): expected rows 40.
//!
//! Kinds: IronBars (`Pane`, `PropertySpec::CONNECTED`), IronChain (`Chain`,
//! `PropertySpec::CHAIN`), and for the 4 `CopperStage`s: `CopperBlock`,
//! `CutCopper`, `CutCopperStairs`, `CutCopperSlab`, `ChiseledCopper`,
//! `CopperGrate`, and `LightningRod` (3 / 6, stone tier (L1457)(L1718)),
//! `CopperBars` and `CopperChain` (5 / 6, no tool marked). R240 adds the
//! `CopperBulb` for the 4 `CopperStage`s (3 / 6, stone tier, lit light 15,
//! 12, 8, 4 by stage). Waxed forms are the `Waxed` flag (R421; the default
//! 0 is APPROX, as the spec gives none). R243 adds the Anvil,
//! the Chipped Anvil, and the Damaged Anvil (5 / 1200, pickaxe, falling,
//! `BlockModel::Anvil` with a horizontal facing). R246 adds the Bell (5 / 5
//! with any tool, an APPROX box, no facing, and no recipe), and R576 its
//! `Powered` flag. R258 adds the
//! Beacon and the Conduit (3 / 3, light 15, APPROX pickaxe, full cube, and
//! translucent with opacity 0). R373 adds the Iron Trapdoor (5 / 5, pickaxe,
//! opened by power only, no recipe). R420 adds the four Copper Doors (3 / 6,
//! any tool) and the four Copper Trapdoors (3 / 6, stone-tier pickaxe), one
//! per stage, opened by a use and by power, with one ingot recipe each for
//! the unaffected stage (building_recipes.rs). R423 adds the four Waxed
//! Copper Doors and the four Waxed Copper Trapdoors, one per stage, with
//! the copper door and trapdoor rows' values (APPROX, L2849).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CopperStage, HarvestTier, PropertySpec,
  RenderLayer, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1572): a pickaxe is needed, any tier unless the row
/// sets one (L1716)(L1718).
const PICKAXE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  ..BlockRow::SOLID
};

/// Copper Door template (R420): hardness and resistance 3 and 6 (L1718).
/// A pickaxe is needed, and the harvest tier is stone, as the CSV
/// (textures/minecraft_mining_data.csv) gives min_tier stone. It is a
/// pickaxe block (L2432) with the door schema and model (L1525, L1554).
/// APPROX opacity 0: a door panel is not an opaque cube, as the Iron Door
/// (R372). APPROX default states: the lower half, the left hinge, shut, and
/// unpowered, as the spec gives no default (R372). It has no `Waxed` flag:
/// its waxed form is a kind of its own (`WaxedCopperDoor`, R423).
const COPPER_DOOR: BlockRow = BlockRow {
  hardness: 3.0,
  resistance: 6.0,
  // CSV (textures/minecraft_mining_data.csv): min_tier stone.
  requires_tool: true,
  harvest_tier: HarvestTier::Stone,
  model: BlockModel::Door,
  properties: PropertySpec::DOOR,
  opacity: 0,
  ..PICKAXE
};

/// Copper Trapdoor template (R420): hardness and resistance 3 and 6
/// (L1718), with a stone-tier pickaxe (L1718, L1457). It has the trapdoor
/// schema and model (L1554, L1657). APPROX opacity 0: a trapdoor panel is
/// not an opaque cube, as the Iron Trapdoor (R373). APPROX default states:
/// the bottom half, shut, unpowered, and dry, as the spec gives no default
/// (R373). It has no `Waxed` flag: its waxed form is a kind of its own
/// (`WaxedCopperTrapdoor`, R423).
const COPPER_TRAPDOOR: BlockRow = BlockRow {
  hardness: 3.0,
  resistance: 6.0,
  harvest_tier: HarvestTier::Stone,
  model: BlockModel::Trapdoor,
  properties: PropertySpec::TRAPDOOR,
  opacity: 0,
  ..PICKAXE
};

/// The iron and copper family of Spec 4.4.10, one row per block.
pub(crate) const METAL_AND_COPPER: &[BlockRow] = &[
  // [L1716][L1572] Iron Bars 5 / 6, pickaxe. APPROX: opacity 0, no
  // flags (not opaque, L3329), cut-out layer (as glass panes, L6045).
  BlockRow {
    kind: BlockKind::IronBars,
    name: "iron_bars",
    display_name: "Iron Bars",
    hardness: 5.0,
    resistance: 6.0,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1716][L1557][L1782] Iron Chain 5 / 6; pickaxe mineable. The mining
  // data (row Chain: min_tier any, 25 s by hand) says a pickaxe is
  // needed, and it wins over L1716, which marks no tool (R512). APPROX:
  // opacity 0, no flags, Cutout.
  BlockRow {
    kind: BlockKind::IronChain,
    name: "iron_chain",
    display_name: "Iron Chain",
    hardness: 5.0,
    resistance: 6.0,
    model: BlockModel::Chain,
    properties: PropertySpec::CHAIN,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1720] Block of Copper 3 / 6, stone tier, drops itself.
  BlockRow {
    kind: BlockKind::CopperBlock(CopperStage::Unaffected),
    name: "block_of_copper",
    display_name: "Block of Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Exposed Block of Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperBlock(CopperStage::Exposed),
    name: "exposed_block_of_copper",
    display_name: "Exposed Block of Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Weathered Block of Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperBlock(CopperStage::Weathered),
    name: "weathered_block_of_copper",
    display_name: "Weathered Block of Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Oxidized Block of Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperBlock(CopperStage::Oxidized),
    name: "oxidized_block_of_copper",
    display_name: "Oxidized Block of Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Cut Copper 3 / 6, stone tier, drops itself.
  BlockRow {
    kind: BlockKind::CutCopper(CopperStage::Unaffected),
    name: "cut_copper",
    display_name: "Cut Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Exposed Cut Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopper(CopperStage::Exposed),
    name: "exposed_cut_copper",
    display_name: "Exposed Cut Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Weathered Cut Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopper(CopperStage::Weathered),
    name: "weathered_cut_copper",
    display_name: "Weathered Cut Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720] Oxidized Cut Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopper(CopperStage::Oxidized),
    name: "oxidized_cut_copper",
    display_name: "Oxidized Cut Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1597][L1720] Cut Copper Stairs 3 / 6, stone tier.
  BlockRow {
    kind: BlockKind::CutCopperStairs(CopperStage::Unaffected),
    name: "cut_copper_stairs",
    display_name: "Cut Copper Stairs",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::COPPER_STAIRS,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1597][L1720] Exposed Cut Copper Stairs 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopperStairs(CopperStage::Exposed),
    name: "exposed_cut_copper_stairs",
    display_name: "Exposed Cut Copper Stairs",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::COPPER_STAIRS,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1597][L1720] Weathered Cut Copper Stairs 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopperStairs(CopperStage::Weathered),
    name: "weathered_cut_copper_stairs",
    display_name: "Weathered Cut Copper Stairs",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::COPPER_STAIRS,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1597][L1720] Oxidized Cut Copper Stairs 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopperStairs(CopperStage::Oxidized),
    name: "oxidized_cut_copper_stairs",
    display_name: "Oxidized Cut Copper Stairs",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Stairs,
    properties: PropertySpec::COPPER_STAIRS,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1601][L1720] Cut Copper Slab 3 / 6, stone tier.
  BlockRow {
    kind: BlockKind::CutCopperSlab(CopperStage::Unaffected),
    name: "cut_copper_slab",
    display_name: "Cut Copper Slab",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::COPPER_SLAB,
    loot: BlockLoot::Slab,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1601][L1720] Exposed Cut Copper Slab 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopperSlab(CopperStage::Exposed),
    name: "exposed_cut_copper_slab",
    display_name: "Exposed Cut Copper Slab",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::COPPER_SLAB,
    loot: BlockLoot::Slab,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1601][L1720] Weathered Cut Copper Slab 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopperSlab(CopperStage::Weathered),
    name: "weathered_cut_copper_slab",
    display_name: "Weathered Cut Copper Slab",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::COPPER_SLAB,
    loot: BlockLoot::Slab,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1601][L1720] Oxidized Cut Copper Slab 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CutCopperSlab(CopperStage::Oxidized),
    name: "oxidized_cut_copper_slab",
    display_name: "Oxidized Cut Copper Slab",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Slab,
    properties: PropertySpec::COPPER_SLAB,
    loot: BlockLoot::Slab,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1718][L1720][L1457] Chiseled Copper 3 / 6, stone tier.
  BlockRow {
    kind: BlockKind::ChiseledCopper(CopperStage::Unaffected),
    name: "chiseled_copper",
    display_name: "Chiseled Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720][L1457] Exposed Chiseled Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::ChiseledCopper(CopperStage::Exposed),
    name: "exposed_chiseled_copper",
    display_name: "Exposed Chiseled Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720][L1457] Weathered Chiseled Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::ChiseledCopper(CopperStage::Weathered),
    name: "weathered_chiseled_copper",
    display_name: "Weathered Chiseled Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1720][L1457] Oxidized Chiseled Copper 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::ChiseledCopper(CopperStage::Oxidized),
    name: "oxidized_chiseled_copper",
    display_name: "Oxidized Chiseled Copper",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1457] Copper Grate 3 / 6, stone tier; see-through.
  BlockRow {
    kind: BlockKind::CopperGrate(CopperStage::Unaffected),
    name: "copper_grate",
    display_name: "Copper Grate",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1457] Exposed Copper Grate 3 / 6, stone tier; see-through.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperGrate(CopperStage::Exposed),
    name: "exposed_copper_grate",
    display_name: "Exposed Copper Grate",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1457] Weathered Copper Grate 3 / 6, stone tier; see-through.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperGrate(CopperStage::Weathered),
    name: "weathered_copper_grate",
    display_name: "Weathered Copper Grate",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1457] Oxidized Copper Grate 3 / 6, stone tier; see-through.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperGrate(CopperStage::Oxidized),
    name: "oxidized_copper_grate",
    display_name: "Oxidized Copper Grate",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    properties: PropertySpec::COPPER_WAXED,
    ..PICKAXE
  },
  // [L1718][L1557] Copper Bars 5 / 6; drops with any tool.
  BlockRow {
    kind: BlockKind::CopperBars(CopperStage::Unaffected),
    name: "copper_bars",
    display_name: "Copper Bars",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Pane,
    properties: PropertySpec::COPPER_CONNECTED,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Exposed Copper Bars 5 / 6; drops with any tool.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperBars(CopperStage::Exposed),
    name: "exposed_copper_bars",
    display_name: "Exposed Copper Bars",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Pane,
    properties: PropertySpec::COPPER_CONNECTED,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Weathered Copper Bars 5 / 6; drops with any tool.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperBars(CopperStage::Weathered),
    name: "weathered_copper_bars",
    display_name: "Weathered Copper Bars",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Pane,
    properties: PropertySpec::COPPER_CONNECTED,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Oxidized Copper Bars 5 / 6; drops with any tool.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperBars(CopperStage::Oxidized),
    name: "oxidized_copper_bars",
    display_name: "Oxidized Copper Bars",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Pane,
    properties: PropertySpec::COPPER_CONNECTED,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Copper Chain 5 / 6; drops with any tool.
  BlockRow {
    kind: BlockKind::CopperChain(CopperStage::Unaffected),
    name: "copper_chain",
    display_name: "Copper Chain",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Chain,
    properties: PropertySpec::COPPER_CHAIN,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Exposed Copper Chain 5 / 6; drops with any tool.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperChain(CopperStage::Exposed),
    name: "exposed_copper_chain",
    display_name: "Exposed Copper Chain",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Chain,
    properties: PropertySpec::COPPER_CHAIN,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Weathered Copper Chain 5 / 6; drops with any tool.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperChain(CopperStage::Weathered),
    name: "weathered_copper_chain",
    display_name: "Weathered Copper Chain",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Chain,
    properties: PropertySpec::COPPER_CHAIN,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1557] Oxidized Copper Chain 5 / 6; drops with any tool.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::CopperChain(CopperStage::Oxidized),
    name: "oxidized_copper_chain",
    display_name: "Oxidized Copper Chain",
    hardness: 5.0,
    resistance: 6.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Chain,
    properties: PropertySpec::COPPER_CHAIN,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1457][L261] Lightning Rod 3 / 6, stone tier.
  BlockRow {
    kind: BlockKind::LightningRod(CopperStage::Unaffected),
    name: "lightning_rod",
    display_name: "Lightning Rod",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    model: BlockModel::Rod,
    properties: PropertySpec::COPPER_ROD,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1457][L261] Exposed Lightning Rod 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::LightningRod(CopperStage::Exposed),
    name: "exposed_lightning_rod",
    display_name: "Exposed Lightning Rod",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    model: BlockModel::Rod,
    properties: PropertySpec::COPPER_ROD,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1457][L261] Weathered Lightning Rod 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::LightningRod(CopperStage::Weathered),
    name: "weathered_lightning_rod",
    display_name: "Weathered Lightning Rod",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    model: BlockModel::Rod,
    properties: PropertySpec::COPPER_ROD,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1457][L261] Oxidized Lightning Rod 3 / 6, stone tier.
  // APPROX name (stage word added).
  BlockRow {
    kind: BlockKind::LightningRod(CopperStage::Oxidized),
    name: "oxidized_lightning_rod",
    display_name: "Oxidized Lightning Rod",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    model: BlockModel::Rod,
    properties: PropertySpec::COPPER_ROD,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1718][L1457][L1725] Copper Bulb 3 / 6, stone tier (L1457). Lit light
  // 15 while unweathered (L1725). Its lit and powered states are
  // `PropertySpec::COPPER_BULB` (L1725, L2169), both defaulting to false
  // (APPROX: the spec gives no default for either). Lit toggling on a
  // rising signal (R305, `consumers.rs`) and the powered state are built;
  // its lit picture is drawn, and its powered picture is not (a gap). The
  // comparator reads 15 from it when lit (R305). Weathering is built
  // (random_ticks). APPROX: a plain opaque cube with no
  // drop rule, so it drops itself. Waxing is the Waxed flag (R421). The
  // recipe is one row per stage (R422, building_recipes.rs).
  BlockRow {
    kind: BlockKind::CopperBulb(CopperStage::Unaffected),
    name: "copper_bulb",
    display_name: "Copper Bulb",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_BULB,
    light: 15,
    ..PICKAXE
  },
  // [L1718][L1457][L1728] Exposed Copper Bulb 3 / 6, stone tier. Lit light
  // 12 (L1728). APPROX name (stage word added). Other APPROX values as the
  // Copper Bulb (R240). The lit and powered defaults are false (APPROX).
  BlockRow {
    kind: BlockKind::CopperBulb(CopperStage::Exposed),
    name: "exposed_copper_bulb",
    display_name: "Exposed Copper Bulb",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_BULB,
    light: 12,
    ..PICKAXE
  },
  // [L1718][L1457][L1732] Weathered Copper Bulb 3 / 6, stone tier. Lit light
  // 8 (L1732). APPROX name (stage word added). Other APPROX values as the
  // Copper Bulb (R240). The lit and powered defaults are false (APPROX).
  BlockRow {
    kind: BlockKind::CopperBulb(CopperStage::Weathered),
    name: "weathered_copper_bulb",
    display_name: "Weathered Copper Bulb",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_BULB,
    light: 8,
    ..PICKAXE
  },
  // [L1718][L1457][L1735] Oxidized Copper Bulb 3 / 6, stone tier. Lit light
  // 4 (L1735). APPROX name (stage word added). Other APPROX values as the
  // Copper Bulb (R240). The lit and powered defaults are false (APPROX).
  BlockRow {
    kind: BlockKind::CopperBulb(CopperStage::Oxidized),
    name: "oxidized_copper_bulb",
    display_name: "Oxidized Copper Bulb",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    properties: PropertySpec::COPPER_BULB,
    light: 4,
    ..PICKAXE
  },
  // [L1716][L1504][L2432] Anvil 5 / 1200, pickaxe (L2432, L1782). Falls
  // when unsupported (L1504, L1982) through the FALLS flag. APPROX:
  // requires_tool true, as L1716 marks no tool but L2432 and L1782 list
  // anvils under the pickaxe. No tier (L2424). APPROX: one drop (the plain
  // drop rule, L1465, gives the block itself). APPROX: the SOLID flags, so
  // spawnable and redstone conducting, as the spec names neither. APPROX:
  // opacity 0 and light 0 (no light is listed, L1725), no flammability
  // (none named, L2050), no waterlogged state (L1512 lists no anvil).
  // APPROX: the shape is a base, a column, and a top, turned by the
  // horizontal facing (`BlockModel::Anvil`, R243; L1564 gives only a slim
  // shape). The facing is north by default (APPROX; L1524 names the
  // horizontal form only). GAP: the immovable flag (L1476, L2265) has no
  // StateFlags bit. GAP: the use damage (L3059) and the anvil menu (L2987),
  // so an anvil never degrades. GAP: the landing damage and the landing
  // degrade (L1997, L1999), since the falling entity is spawned with no
  // hurt. GAP: the anvil sound (L6295). R243.
  BlockRow {
    kind: BlockKind::Anvil,
    name: "anvil",
    display_name: "Anvil",
    hardness: 5.0,
    resistance: 1200.0,
    model: BlockModel::Anvil,
    properties: PropertySpec::HORIZONTAL_FACING,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..PICKAXE
  },
  // [L1716][L1504][L1982] Chipped Anvil 5 / 1200, as the Anvil (the spec
  // gives one line for the three). APPROX: the Anvil's values and shape,
  // and its own top file (R243). GAP: its damage progression (L3059,
  // L1999) and its menu are not built. It has no recipe (L2853 names the
  // Anvil only).
  BlockRow {
    kind: BlockKind::ChippedAnvil,
    name: "chipped_anvil",
    display_name: "Chipped Anvil",
    hardness: 5.0,
    resistance: 1200.0,
    model: BlockModel::Anvil,
    properties: PropertySpec::HORIZONTAL_FACING,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..PICKAXE
  },
  // [L1716][L1504][L1982] Damaged Anvil 5 / 1200, as the Anvil (the spec
  // gives one line for the three). APPROX: the Anvil's values and shape,
  // and its own top file (R243). GAP: breaking it on a further damage
  // (L3059, L1999) and the menu are not built. It has no recipe (L2853).
  BlockRow {
    kind: BlockKind::DamagedAnvil,
    name: "damaged_anvil",
    display_name: "Damaged Anvil",
    hardness: 5.0,
    resistance: 1200.0,
    model: BlockModel::Anvil,
    properties: PropertySpec::HORIZONTAL_FACING,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    ..PICKAXE
  },
  // [L1716][L1814] Bell 5 / 5 (L1716). L1814 reads the bell as having no
  // tool gate, but the CSV (textures/minecraft_mining_data.csv) gives tool
  // pickaxe, min_tier any, and hand 25.0 (5 x 5): requires_tool is true.
  // APPROX: the box shape (`BlockModel::Bell`,
  // R246), as the spec gives no bell shape. APPROX: opacity 0, as a non-full
  // model. APPROX: light 0 (none listed, L1725 to L1737), no flammability
  // (L2050), and the SOLID flags, as the spec names neither. APPROX: no
  // harvest tier, as L1457 to L1461 name no tier for it. APPROX: no facing,
  // as the spec names none, and the stack size is the default. APPROX: a
  // drop of itself by the plain rule (L1465). Its three textures are the
  // pack's bell files (R246). It has no recipe: L2853 names no bell. GAP
  // (R246): the attachment (floor, ceiling, single wall, double wall;
  // L1536), so it is one centred box; the push reaction (L2266); the bell
  // body picture and its special model (L6110, L6177). R576: it rings when
  // powered or hit (L2173, world/src/bell.rs), and `Powered` keeps the
  // power seen at its last update. GAP (R576): the Glowing effect of a
  // ring (L4961) and the resonating sound (L6276), since there are no
  // raids.
  BlockRow {
    kind: BlockKind::Bell,
    name: "bell",
    display_name: "Bell",
    hardness: 5.0,
    resistance: 5.0,
    model: BlockModel::Bell,
    properties: PropertySpec::BELL,
    opacity: 0,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1716][L1725] Beacon 3 / 3 (L1716), light 15 (L1725). APPROX: the
  // pickaxe, any tier, since L1716 marks no tool and no tier, and the
  // shared rule (L1572) says a pickaxe. APPROX: a full cube
  // (`BlockModel::Cube`), as the spec gives no shape. APPROX: translucent
  // (`Translucent`) with opacity 0, so its light is not blocked; L6045
  // names the translucent layer for stained glass and ice, not the beacon.
  // APPROX: the SOLID flags (solid, spawnable, and redstone conducting),
  // as the spec names neither. APPROX: no flammability (L2050), and a
  // plain drop of itself (L1572). The stack is 64 by the default rule
  // (L2364). Its recipe is in building_recipes.rs (R258). GAP: the
  // pyramid check and base (L1797), the beam (L6177), the menu and power
  // choice (L1767, L5532), the status effects (L4957), and the sounds
  // (L6345).
  BlockRow {
    kind: BlockKind::Beacon,
    name: "beacon",
    display_name: "Beacon",
    hardness: 3.0,
    resistance: 3.0,
    model: BlockModel::Cube,
    opacity: 0,
    light: 15,
    render_layer: RenderLayer::Translucent,
    // CSV (textures/minecraft_mining_data.csv): min_tier none.
    requires_tool: false,
    ..PICKAXE
  },
  // [L1716][L1725] Conduit 3 / 3 (L1716), light 15 (L1725). The same
  // APPROX values and rules as the Beacon: the pickaxe, a full cube, and
  // translucent with opacity 0, the SOLID flags, no flammability, and a
  // plain drop of itself. Its recipe is in building_recipes.rs (R258).
  // GAP: the frame check and activation (L1725 gives only the light), the
  // Conduit Power effect (L4958), the attack on a target (L6279), the eye
  // and wind pictures (L6177, so the pack's conduit.png is on every face,
  // as the pack has no other conduit file), and the sounds (L6345).
  BlockRow {
    kind: BlockKind::Conduit,
    name: "conduit",
    display_name: "Conduit",
    hardness: 3.0,
    resistance: 3.0,
    model: BlockModel::Cube,
    opacity: 0,
    light: 15,
    render_layer: RenderLayer::Translucent,
    // CSV (textures/minecraft_mining_data.csv): min_tier none.
    requires_tool: false,
    ..PICKAXE
  },
  // [L1716][L1655][L1782] Iron Door 5 / 5. Pickaxe mineable (L2432), and
  // any tool drops it (L1716 marks no tool). Opened only by power, never by
  // a use (L1655; R372). APPROX: opacity 0, as a door panel is not an
  // opaque cube. Its picture is built in (R372 gap). No recipe: L2834 names
  // no iron door (gap, R372).
  BlockRow {
    kind: BlockKind::IronDoor,
    name: "iron_door",
    display_name: "Iron Door",
    hardness: 5.0,
    resistance: 5.0,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    model: BlockModel::Door,
    properties: PropertySpec::DOOR,
    opacity: 0,
    ..PICKAXE
  },
  // [L1716][L1657][L2432] Iron Trapdoor 5 / 5. A pickaxe is needed (L1716),
  // and it is mineable by pickaxe (L2432). Opened only by power, never by a
  // use (L1657; R373). APPROX: opacity 0, as a trapdoor panel is not an
  // opaque cube. Its picture is the pack's `iron_trapdoor.png`, bound by
  // name. No recipe: L2834 names no iron trapdoor (gap, R373).
  BlockRow {
    kind: BlockKind::IronTrapdoor,
    name: "iron_trapdoor",
    display_name: "Iron Trapdoor",
    hardness: 5.0,
    resistance: 5.0,
    model: BlockModel::Trapdoor,
    properties: PropertySpec::TRAPDOOR,
    opacity: 0,
    ..PICKAXE
  },
  // [L1718][L1655][L2162] Copper Door 3 / 6, stone tier (CSV, R420).
  // Opened by a use and by power, not by a wind burst (L1655, L2162; R420).
  // Weathers through four stages (L1718). Its picture is built in (gap,
  // R420: the pack's door files are per half). APPROX name for the stages
  // after the first (stage word added).
  BlockRow {
    kind: BlockKind::CopperDoor(CopperStage::Unaffected),
    name: "copper_door",
    display_name: "Copper Door",
    ..COPPER_DOOR
  },
  // [L1718][L1655] Exposed Copper Door 3 / 6, stone tier (R420).
  // APPROX name.
  BlockRow {
    kind: BlockKind::CopperDoor(CopperStage::Exposed),
    name: "exposed_copper_door",
    display_name: "Exposed Copper Door",
    ..COPPER_DOOR
  },
  // [L1718][L1655] Weathered Copper Door 3 / 6, stone tier (R420).
  // APPROX name.
  BlockRow {
    kind: BlockKind::CopperDoor(CopperStage::Weathered),
    name: "weathered_copper_door",
    display_name: "Weathered Copper Door",
    ..COPPER_DOOR
  },
  // [L1718][L1655] Oxidized Copper Door 3 / 6, stone tier (R420).
  // APPROX name.
  BlockRow {
    kind: BlockKind::CopperDoor(CopperStage::Oxidized),
    name: "oxidized_copper_door",
    display_name: "Oxidized Copper Door",
    ..COPPER_DOOR
  },
  // [L1718][L1657][L2162] Copper Trapdoor 3 / 6, a stone-tier pickaxe
  // (L1718, L1457). Opened by a use and by power, not by a wind burst
  // (L1657, L2162; R420). Weathers through four stages (L1718). Its picture
  // is the pack's `copper_trapdoor.png`, bound by name. APPROX name for the
  // stages after the first (stage word added).
  BlockRow {
    kind: BlockKind::CopperTrapdoor(CopperStage::Unaffected),
    name: "copper_trapdoor",
    display_name: "Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L1718][L1657] Exposed Copper Trapdoor 3 / 6, stone tier (R420).
  // APPROX name. Its picture is the pack's `exposed_copper_trapdoor.png`.
  BlockRow {
    kind: BlockKind::CopperTrapdoor(CopperStage::Exposed),
    name: "exposed_copper_trapdoor",
    display_name: "Exposed Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L1718][L1657] Weathered Copper Trapdoor 3 / 6, stone tier (R420).
  // APPROX name. Its picture is the pack's `weathered_copper_trapdoor.png`.
  BlockRow {
    kind: BlockKind::CopperTrapdoor(CopperStage::Weathered),
    name: "weathered_copper_trapdoor",
    display_name: "Weathered Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L1718][L1657] Oxidized Copper Trapdoor 3 / 6, stone tier (R420).
  // APPROX name. Its picture is the pack's `oxidized_copper_trapdoor.png`.
  BlockRow {
    kind: BlockKind::CopperTrapdoor(CopperStage::Oxidized),
    name: "oxidized_copper_trapdoor",
    display_name: "Oxidized Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L2849][L1718] Waxed Copper Door 3 / 6, stone tier (R423). The waxed
  // form of the unaffected door: it never weathers (L1718). APPROX: the
  // family gives one hardness for every stage and for the waxed forms
  // (L1718 names none for them), and the stage word in each name (as L1132
  // gives "Waxed Exposed Copper Bulb"). Its picture is the unwaxed door's
  // (texture_pack).
  BlockRow {
    kind: BlockKind::WaxedCopperDoor(CopperStage::Unaffected),
    name: "waxed_copper_door",
    display_name: "Waxed Copper Door",
    ..COPPER_DOOR
  },
  // [L2849][L1718] Waxed Exposed Copper Door 3 / 6, stone tier (R423).
  // APPROX.
  BlockRow {
    kind: BlockKind::WaxedCopperDoor(CopperStage::Exposed),
    name: "waxed_exposed_copper_door",
    display_name: "Waxed Exposed Copper Door",
    ..COPPER_DOOR
  },
  // [L2849][L1718] Waxed Weathered Copper Door 3 / 6, stone tier (R423).
  // APPROX.
  BlockRow {
    kind: BlockKind::WaxedCopperDoor(CopperStage::Weathered),
    name: "waxed_weathered_copper_door",
    display_name: "Waxed Weathered Copper Door",
    ..COPPER_DOOR
  },
  // [L2849][L1718] Waxed Oxidized Copper Door 3 / 6, stone tier (R423).
  // APPROX.
  BlockRow {
    kind: BlockKind::WaxedCopperDoor(CopperStage::Oxidized),
    name: "waxed_oxidized_copper_door",
    display_name: "Waxed Oxidized Copper Door",
    ..COPPER_DOOR
  },
  // [L2849][L1718] Waxed Copper Trapdoor 3 / 6, stone-tier pickaxe (R423).
  // The waxed form of the unaffected trapdoor: it never weathers (L1718).
  // APPROX as the waxed door: one hardness for the family, and the stage
  // word in the name. Its picture is the unwaxed trapdoor's (texture_pack).
  BlockRow {
    kind: BlockKind::WaxedCopperTrapdoor(CopperStage::Unaffected),
    name: "waxed_copper_trapdoor",
    display_name: "Waxed Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L2849][L1718] Waxed Exposed Copper Trapdoor 3 / 6, stone tier (R423).
  // APPROX.
  BlockRow {
    kind: BlockKind::WaxedCopperTrapdoor(CopperStage::Exposed),
    name: "waxed_exposed_copper_trapdoor",
    display_name: "Waxed Exposed Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L2849][L1718] Waxed Weathered Copper Trapdoor 3 / 6, stone tier (R423).
  // APPROX.
  BlockRow {
    kind: BlockKind::WaxedCopperTrapdoor(CopperStage::Weathered),
    name: "waxed_weathered_copper_trapdoor",
    display_name: "Waxed Weathered Copper Trapdoor",
    ..COPPER_TRAPDOOR
  },
  // [L2849][L1718] Waxed Oxidized Copper Trapdoor 3 / 6, stone tier (R423).
  // APPROX.
  BlockRow {
    kind: BlockKind::WaxedCopperTrapdoor(CopperStage::Oxidized),
    name: "waxed_oxidized_copper_trapdoor",
    display_name: "Waxed Oxidized Copper Trapdoor",
    ..COPPER_TRAPDOOR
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
  use crate::{
    BlockKind, Content, CopperStage, HarvestTier, PropertyKey, RenderLayer,
    StateFlags, ToolKind,
  };

  #[test]
  fn r240_copper_bulb_gives_its_stage_light_only_while_lit() {
    let content = Content::get();
    let cases = [
      (CopperStage::Unaffected, 15),
      (CopperStage::Exposed, 12),
      (CopperStage::Weathered, 8),
      (CopperStage::Oxidized, 4),
    ];
    for (stage, light) in cases {
      let kind = BlockKind::CopperBulb(stage);
      let off = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(off, PropertyKey::Lit), Some(0));
      assert_eq!(content.blocks.info(off).emission, 0, "{stage:?} unlit");
      let on = content.blocks.with_value(off, PropertyKey::Lit, 1);
      assert_eq!(content.blocks.info(on).emission, light, "{stage:?} lit");
    }
  }

  #[test]
  fn r240_copper_bulb_is_a_stone_tier_pickaxe_cube_with_a_powered_flag() {
    let content = Content::get();
    let kind = BlockKind::CopperBulb(CopperStage::Exposed);
    let id = content.blocks.id(kind);
    let def = content.blocks.def(id);
    assert_eq!((def.hardness, def.resistance), (3.0, 6.0));
    assert_eq!(def.harvest_tier, HarvestTier::Stone);
    assert!(def.requires_tool, "a pickaxe is needed (L1457)");
    let off = content.blocks.default_state(kind);
    assert_eq!(content.blocks.value(off, PropertyKey::Powered), Some(0));
    let on = content.blocks.with_value(off, PropertyKey::Powered, 1);
    assert_eq!(content.blocks.info(on).emission, 0, "powered is not lit");
  }

  #[test]
  fn r421_every_copper_kind_carries_an_unset_wax_flag() {
    let content = Content::get();
    for stage in CopperStage::ALL {
      let kinds = [
        BlockKind::CopperBlock(stage),
        BlockKind::CutCopper(stage),
        BlockKind::CutCopperStairs(stage),
        BlockKind::CutCopperSlab(stage),
        BlockKind::ChiseledCopper(stage),
        BlockKind::CopperGrate(stage),
        BlockKind::CopperBars(stage),
        BlockKind::CopperChain(stage),
        BlockKind::LightningRod(stage),
        BlockKind::CopperBulb(stage),
        BlockKind::CopperLantern(stage),
        BlockKind::CopperChest(stage),
      ];
      for kind in kinds {
        let off = content.blocks.default_state(kind);
        let flag = PropertyKey::Waxed;
        assert_eq!(content.blocks.value(off, flag), Some(0), "{kind:?}");
        let on = content.blocks.with_value(off, flag, 1);
        assert_eq!(content.blocks.value(on, flag), Some(1), "{kind:?}");
        assert_eq!(content.blocks.kind_of(on), kind, "waxing keeps it");
      }
    }
  }

  #[test]
  fn r243_the_anvils_are_5_to_1200_pickaxe_blocks_that_fall() {
    let content = Content::get();
    let kinds = [
      BlockKind::Anvil,
      BlockKind::ChippedAnvil,
      BlockKind::DamagedAnvil,
    ];
    for kind in kinds {
      let def = content.blocks.def(content.blocks.id(kind));
      assert_eq!((def.hardness, def.resistance), (5.0, 1200.0), "{kind:?}");
      assert_eq!(def.mineable, Some(ToolKind::Pickaxe), "{kind:?}");
      assert!(def.requires_tool, "{kind:?}: APPROX, a pickaxe is needed");
      assert_eq!(def.harvest_tier, HarvestTier::None, "{kind:?} (L2424)");
      let state = content.blocks.default_state(kind);
      let info = content.blocks.info(state);
      assert!(info.flags.contains(StateFlags::FALLS), "{kind:?} (L1504)");
      assert_eq!(info.emission, 0, "{kind:?}: APPROX, no light listed");
    }
  }

  #[test]
  fn r243_an_anvil_faces_horizontally_and_is_not_a_full_cube() {
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Anvil);
    let facing = PropertyKey::HorizontalFacing;
    assert_eq!(content.blocks.value(state, facing), Some(0), "north");
    let info = content.blocks.info(state);
    assert!(!info.flags.contains(StateFlags::FULL_CUBE), "a slim shape");
    assert_eq!(info.opacity, 0, "APPROX: a non-full model");
  }

  #[test]
  fn r246_a_bell_is_5_and_5_with_any_tool_and_no_facing() {
    let content = Content::get();
    let def = content.blocks.def(content.blocks.id(BlockKind::Bell));
    assert_eq!((def.hardness, def.resistance), (5.0, 5.0), "L1716");
    assert_eq!(def.mineable, Some(ToolKind::Pickaxe), "CSV: tool pickaxe");
    assert!(def.requires_tool, "CSV: min_tier any, hand 25.0");
    let state = content.blocks.default_state(BlockKind::Bell);
    assert_eq!(
      content.blocks.value(state, PropertyKey::HorizontalFacing),
      None
    );
    assert_eq!(content.blocks.value(state, PropertyKey::HopperFacing), None);
  }

  #[test]
  fn r576_a_bell_of_an_older_save_reads_as_one_without_power() {
    let content = Content::get();
    let blocks = &content.blocks;
    let still = blocks.default_state(BlockKind::Bell);
    assert_eq!(blocks.value(still, PropertyKey::Powered), Some(0));
    // Before R576 a bell had no property, so a save names it by its name
    // alone.
    let read = blocks.parse_state("bell").expect("the bell is known");
    assert_eq!(read, still);
  }

  #[test]
  fn r258_a_beacon_and_a_conduit_are_3_and_3_pickaxe_blocks_at_light_15() {
    let content = Content::get();
    for kind in [BlockKind::Beacon, BlockKind::Conduit] {
      let def = content.blocks.def(content.blocks.id(kind));
      let values = (def.hardness, def.resistance);
      assert_eq!(values, (3.0, 3.0), "{kind:?} L1716");
      assert_eq!(def.mineable, Some(ToolKind::Pickaxe), "{kind:?}: APPROX");
      assert!(!def.requires_tool, "{kind:?}: CSV min_tier none, hand 4.5");
      assert_eq!(def.harvest_tier, HarvestTier::None, "{kind:?}: CSV");
      let state = content.blocks.default_state(kind);
      assert_eq!(content.blocks.info(state).emission, 15, "{kind:?} L1725");
    }
  }

  #[test]
  fn r258_a_beacon_and_a_conduit_are_translucent_full_cubes() {
    let content = Content::get();
    for kind in [BlockKind::Beacon, BlockKind::Conduit] {
      let state = content.blocks.default_state(kind);
      let info = content.blocks.info(state);
      assert_eq!(info.render_layer, RenderLayer::Translucent, "{kind:?}");
      assert!(info.flags.contains(StateFlags::FULL_CUBE), "{kind:?}");
      assert_eq!(info.opacity, 0, "{kind:?}: APPROX, light passes");
    }
  }

  #[test]
  fn r420_each_copper_door_is_3_and_6_with_stone_tier_and_door_schema() {
    let content = Content::get();
    for stage in CopperStage::ALL {
      let kind = BlockKind::CopperDoor(stage);
      let def = content.blocks.def(content.blocks.id(kind));
      assert_eq!((def.hardness, def.resistance), (3.0, 6.0), "{stage:?}");
      assert_eq!(def.mineable, Some(ToolKind::Pickaxe), "{stage:?} L2432");
      assert!(def.requires_tool, "{stage:?}: CSV min_tier stone");
      assert_eq!(def.harvest_tier, HarvestTier::Stone, "{stage:?} CSV");
      // Facing (4), half, hinge, open, and powered (R372): 64 states.
      assert_eq!(def.state_count, 64, "{stage:?}: 64 states (R372)");
      let off = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(off, PropertyKey::Open), Some(0));
      assert_eq!(content.blocks.value(off, PropertyKey::Powered), Some(0));
      let half = PropertyKey::DoubleBlockHalf;
      assert_eq!(content.blocks.value(off, half), Some(0), "lower half");
      assert_eq!(content.blocks.value(off, PropertyKey::Hinge), Some(0));
      let waxed = content.blocks.value(off, PropertyKey::Waxed);
      assert_eq!(waxed, None, "no wax flag: the waxed form is its own kind");
    }
  }

  #[test]
  fn r420_each_copper_trapdoor_is_3_and_6_with_a_stone_tier_pickaxe() {
    let content = Content::get();
    for stage in CopperStage::ALL {
      let kind = BlockKind::CopperTrapdoor(stage);
      let def = content.blocks.def(content.blocks.id(kind));
      assert_eq!((def.hardness, def.resistance), (3.0, 6.0), "{stage:?}");
      assert_eq!(def.mineable, Some(ToolKind::Pickaxe), "{stage:?} L2432");
      assert!(def.requires_tool, "{stage:?}: a pickaxe is needed (L1718)");
      assert_eq!(def.harvest_tier, HarvestTier::Stone, "{stage:?} L1457");
      // Facing (4), half, open, powered, and waterlogged (R373): 64 states.
      assert_eq!(def.state_count, 64, "{stage:?}: 64 states (R373)");
      let off = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(off, PropertyKey::Open), Some(0));
      assert_eq!(content.blocks.value(off, PropertyKey::Powered), Some(0));
      assert_eq!(content.blocks.value(off, PropertyKey::Half), Some(0));
      let water = content.blocks.value(off, PropertyKey::Waterlogged);
      assert_eq!(water, Some(0), "dry by default");
      let waxed = content.blocks.value(off, PropertyKey::Waxed);
      assert_eq!(waxed, None, "no wax flag: the waxed form is its own kind");
    }
  }

  #[test]
  fn r423_each_waxed_copper_door_matches_the_unwaxed_door() {
    let content = Content::get();
    for stage in CopperStage::ALL {
      let waxed = BlockKind::WaxedCopperDoor(stage);
      let plain = content.blocks.def(content.blocks.id(
        BlockKind::CopperDoor(stage),
      ));
      let def = content.blocks.def(content.blocks.id(waxed));
      assert_eq!((def.hardness, def.resistance), (3.0, 6.0), "{stage:?}");
      assert!(def.requires_tool, "{stage:?}: CSV min_tier stone");
      assert_eq!(def.state_count, plain.state_count, "{stage:?}: 64 states");
      let off = content.blocks.default_state(waxed);
      assert_eq!(content.blocks.value(off, PropertyKey::Waxed), None);
      assert_eq!(content.blocks.value(off, PropertyKey::Open), Some(0));
    }
  }

  #[test]
  fn r423_each_waxed_copper_trapdoor_matches_the_unwaxed_trapdoor() {
    let content = Content::get();
    for stage in CopperStage::ALL {
      let waxed = BlockKind::WaxedCopperTrapdoor(stage);
      let def = content.blocks.def(content.blocks.id(waxed));
      assert_eq!((def.hardness, def.resistance), (3.0, 6.0), "{stage:?}");
      assert_eq!(def.mineable, Some(ToolKind::Pickaxe), "{stage:?} L2432");
      assert!(def.requires_tool, "{stage:?}: a pickaxe is needed (L1718)");
      assert_eq!(def.harvest_tier, HarvestTier::Stone, "{stage:?} L1457");
      assert_eq!(def.state_count, 64, "{stage:?}: 64 states (R373)");
      let off = content.blocks.default_state(waxed);
      assert_eq!(content.blocks.value(off, PropertyKey::Waxed), None);
      assert_eq!(content.blocks.value(off, PropertyKey::Half), Some(0));
    }
  }
}
