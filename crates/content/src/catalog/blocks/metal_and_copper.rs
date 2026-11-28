//! Spec 4.4.10 (L1714-L1720): expected rows 38.
//!
//! Kinds: IronBars (`Pane`, `PropertySpec::CONNECTED`), IronChain (`Chain`,
//! `PropertySpec::CHAIN`), and for the 4 `CopperStage`s: `CopperBlock`,
//! `CutCopper`, `CutCopperStairs`, `CutCopperSlab`, `ChiseledCopper`,
//! `CopperGrate`, and `LightningRod` (3 / 6, stone tier (L1457)(L1718)),
//! `CopperBars` and `CopperChain` (5 / 6, no tool marked). Waxed forms are
//! DEFER (R36).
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
  // [L1716][L1557][L1782] Iron Chain 5 / 6; pickaxe mineable, any tool
  // drops (L1716 marks no tool). APPROX: opacity 0, no flags, Cutout.
  BlockRow {
    kind: BlockKind::IronChain,
    name: "iron_chain",
    display_name: "Iron Chain",
    hardness: 5.0,
    resistance: 6.0,
    requires_tool: false,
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
    properties: PropertySpec::STAIRS,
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
    properties: PropertySpec::STAIRS,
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
    properties: PropertySpec::STAIRS,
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
    properties: PropertySpec::STAIRS,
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
    properties: PropertySpec::SLAB,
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
    properties: PropertySpec::SLAB,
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
    properties: PropertySpec::SLAB,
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
    properties: PropertySpec::SLAB,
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
    ..PICKAXE
  },
  // [L1718][L1557] Copper Bars 5 / 6; drops with any tool.
  BlockRow {
    kind: BlockKind::CopperBars(CopperStage::Unaffected),
    name: "copper_bars",
    display_name: "Copper Bars",
    hardness: 5.0,
    resistance: 6.0,
    requires_tool: false,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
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
    requires_tool: false,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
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
    requires_tool: false,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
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
    requires_tool: false,
    model: BlockModel::Pane,
    properties: PropertySpec::CONNECTED,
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
    requires_tool: false,
    model: BlockModel::Chain,
    properties: PropertySpec::CHAIN,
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
    requires_tool: false,
    model: BlockModel::Chain,
    properties: PropertySpec::CHAIN,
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
    requires_tool: false,
    model: BlockModel::Chain,
    properties: PropertySpec::CHAIN,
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
    requires_tool: false,
    model: BlockModel::Chain,
    properties: PropertySpec::CHAIN,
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
    properties: PropertySpec::ROD,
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
    properties: PropertySpec::ROD,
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
    properties: PropertySpec::ROD,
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
    properties: PropertySpec::ROD,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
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
