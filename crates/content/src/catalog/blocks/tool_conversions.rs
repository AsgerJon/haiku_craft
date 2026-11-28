//! Spec 6.2.5, 4.6.3 (L2439-L2442)(L1794)(L1719): expected rows 59.
//!
//! Axe: each log to its stripped log and each wood to its stripped wood
//! (20), and each weathering copper block one stage back (30) (L1719):
//! block, cut copper, stairs, slab, chiseled copper, grate, bars, chain,
//! lightning rod, and lantern. Hoe: Grass Block, Dirt Path, Dirt to
//! Farmland, Coarse Dirt to Dirt (4). Shovel: Grass Block, Dirt, Podzol,
//! Coarse Dirt, Mycelium to Dirt Path (5).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::tool_conversion_row::ToolConversionRow;
use crate::{BlockKind, CopperStage, ToolKind, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tool conversions of Spec 6.2.5 and 4.6.3, one row per tool and block.
pub(crate) const TOOL_CONVERSIONS: &[ToolConversionRow] = &[
  // [L2440] Axe: Oak Log to Stripped Oak Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Oak),
    to: BlockKind::StrippedLog(WoodType::Oak),
  },
  // [L2440] Axe: Oak Wood to Stripped Oak Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Oak),
    to: BlockKind::StrippedWood(WoodType::Oak),
  },
  // [L2440] Axe: Spruce Log to Stripped Spruce Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Spruce),
    to: BlockKind::StrippedLog(WoodType::Spruce),
  },
  // [L2440] Axe: Spruce Wood to Stripped Spruce Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Spruce),
    to: BlockKind::StrippedWood(WoodType::Spruce),
  },
  // [L2440] Axe: Birch Log to Stripped Birch Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Birch),
    to: BlockKind::StrippedLog(WoodType::Birch),
  },
  // [L2440] Axe: Birch Wood to Stripped Birch Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Birch),
    to: BlockKind::StrippedWood(WoodType::Birch),
  },
  // [L2440] Axe: Jungle Log to Stripped Jungle Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Jungle),
    to: BlockKind::StrippedLog(WoodType::Jungle),
  },
  // [L2440] Axe: Jungle Wood to Stripped Jungle Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Jungle),
    to: BlockKind::StrippedWood(WoodType::Jungle),
  },
  // [L2440] Axe: Acacia Log to Stripped Acacia Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Acacia),
    to: BlockKind::StrippedLog(WoodType::Acacia),
  },
  // [L2440] Axe: Acacia Wood to Stripped Acacia Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Acacia),
    to: BlockKind::StrippedWood(WoodType::Acacia),
  },
  // [L2440] Axe: Cherry Log to Stripped Cherry Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Cherry),
    to: BlockKind::StrippedLog(WoodType::Cherry),
  },
  // [L2440] Axe: Cherry Wood to Stripped Cherry Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Cherry),
    to: BlockKind::StrippedWood(WoodType::Cherry),
  },
  // [L2440] Axe: Dark Oak Log to Stripped Dark Oak Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::DarkOak),
    to: BlockKind::StrippedLog(WoodType::DarkOak),
  },
  // [L2440] Axe: Dark Oak Wood to Stripped Dark Oak Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::DarkOak),
    to: BlockKind::StrippedWood(WoodType::DarkOak),
  },
  // [L2440] Axe: Pale Oak Log to Stripped Pale Oak Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::PaleOak),
    to: BlockKind::StrippedLog(WoodType::PaleOak),
  },
  // [L2440] Axe: Pale Oak Wood to Stripped Pale Oak Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::PaleOak),
    to: BlockKind::StrippedWood(WoodType::PaleOak),
  },
  // [L2440] Axe: Mangrove Log to Stripped Mangrove Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Mangrove),
    to: BlockKind::StrippedLog(WoodType::Mangrove),
  },
  // [L2440] Axe: Mangrove Wood to Stripped Mangrove Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Mangrove),
    to: BlockKind::StrippedWood(WoodType::Mangrove),
  },
  // [L2440] Axe: Poplar Log to Stripped Poplar Log.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Log(WoodType::Poplar),
    to: BlockKind::StrippedLog(WoodType::Poplar),
  },
  // [L2440] Axe: Poplar Wood to Stripped Poplar Wood.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::Wood(WoodType::Poplar),
    to: BlockKind::StrippedWood(WoodType::Poplar),
  },
  // [L1719][L2440] Axe scrapes Exposed Block of Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperBlock(CopperStage::Exposed),
    to: BlockKind::CopperBlock(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Block of Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperBlock(CopperStage::Weathered),
    to: BlockKind::CopperBlock(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Block of Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperBlock(CopperStage::Oxidized),
    to: BlockKind::CopperBlock(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Cut Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopper(CopperStage::Exposed),
    to: BlockKind::CutCopper(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Cut Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopper(CopperStage::Weathered),
    to: BlockKind::CutCopper(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Cut Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopper(CopperStage::Oxidized),
    to: BlockKind::CutCopper(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Cut Copper Stairs one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopperStairs(CopperStage::Exposed),
    to: BlockKind::CutCopperStairs(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Cut Copper Stairs one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopperStairs(CopperStage::Weathered),
    to: BlockKind::CutCopperStairs(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Cut Copper Stairs one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopperStairs(CopperStage::Oxidized),
    to: BlockKind::CutCopperStairs(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Cut Copper Slab one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopperSlab(CopperStage::Exposed),
    to: BlockKind::CutCopperSlab(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Cut Copper Slab one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopperSlab(CopperStage::Weathered),
    to: BlockKind::CutCopperSlab(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Cut Copper Slab one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CutCopperSlab(CopperStage::Oxidized),
    to: BlockKind::CutCopperSlab(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Chiseled Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::ChiseledCopper(CopperStage::Exposed),
    to: BlockKind::ChiseledCopper(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Chiseled Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::ChiseledCopper(CopperStage::Weathered),
    to: BlockKind::ChiseledCopper(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Chiseled Copper one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::ChiseledCopper(CopperStage::Oxidized),
    to: BlockKind::ChiseledCopper(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Copper Grate one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperGrate(CopperStage::Exposed),
    to: BlockKind::CopperGrate(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Copper Grate one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperGrate(CopperStage::Weathered),
    to: BlockKind::CopperGrate(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Copper Grate one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperGrate(CopperStage::Oxidized),
    to: BlockKind::CopperGrate(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Copper Bars one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperBars(CopperStage::Exposed),
    to: BlockKind::CopperBars(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Copper Bars one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperBars(CopperStage::Weathered),
    to: BlockKind::CopperBars(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Copper Bars one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperBars(CopperStage::Oxidized),
    to: BlockKind::CopperBars(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Copper Chain one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperChain(CopperStage::Exposed),
    to: BlockKind::CopperChain(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Copper Chain one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperChain(CopperStage::Weathered),
    to: BlockKind::CopperChain(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Copper Chain one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperChain(CopperStage::Oxidized),
    to: BlockKind::CopperChain(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Lightning Rod one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::LightningRod(CopperStage::Exposed),
    to: BlockKind::LightningRod(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Lightning Rod one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::LightningRod(CopperStage::Weathered),
    to: BlockKind::LightningRod(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Lightning Rod one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::LightningRod(CopperStage::Oxidized),
    to: BlockKind::LightningRod(CopperStage::Weathered),
  },
  // [L1719][L2440] Axe scrapes Exposed Copper Lantern one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperLantern(CopperStage::Exposed),
    to: BlockKind::CopperLantern(CopperStage::Unaffected),
  },
  // [L1719][L2440] Axe scrapes Weathered Copper Lantern one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperLantern(CopperStage::Weathered),
    to: BlockKind::CopperLantern(CopperStage::Exposed),
  },
  // [L1719][L2440] Axe scrapes Oxidized Copper Lantern one stage.
  ToolConversionRow {
    tool: ToolKind::Axe,
    from: BlockKind::CopperLantern(CopperStage::Oxidized),
    to: BlockKind::CopperLantern(CopperStage::Weathered),
  },
  // [L2441][L1794] Hoe tills Grass Block to Farmland.
  ToolConversionRow {
    tool: ToolKind::Hoe,
    from: BlockKind::GrassBlock,
    to: BlockKind::Farmland,
  },
  // [L2441][L1794] Hoe tills Dirt Path to Farmland.
  ToolConversionRow {
    tool: ToolKind::Hoe,
    from: BlockKind::DirtPath,
    to: BlockKind::Farmland,
  },
  // [L2441][L1794] Hoe tills Dirt to Farmland.
  ToolConversionRow {
    tool: ToolKind::Hoe,
    from: BlockKind::Dirt,
    to: BlockKind::Farmland,
  },
  // [L1794] Hoe turns Coarse Dirt to Dirt.
  ToolConversionRow {
    tool: ToolKind::Hoe,
    from: BlockKind::CoarseDirt,
    to: BlockKind::Dirt,
  },
  // [L2442][L1794] Shovel makes Grass Block into Dirt Path.
  ToolConversionRow {
    tool: ToolKind::Shovel,
    from: BlockKind::GrassBlock,
    to: BlockKind::DirtPath,
  },
  // [L2442][L1794] Shovel makes Dirt into Dirt Path.
  ToolConversionRow {
    tool: ToolKind::Shovel,
    from: BlockKind::Dirt,
    to: BlockKind::DirtPath,
  },
  // [L2442][L1794] Shovel makes Podzol into Dirt Path.
  ToolConversionRow {
    tool: ToolKind::Shovel,
    from: BlockKind::Podzol,
    to: BlockKind::DirtPath,
  },
  // [L2442][L1794] Shovel makes Coarse Dirt into Dirt Path.
  ToolConversionRow {
    tool: ToolKind::Shovel,
    from: BlockKind::CoarseDirt,
    to: BlockKind::DirtPath,
  },
  // [L2442][L1794] Shovel makes Mycelium into Dirt Path.
  ToolConversionRow {
    tool: ToolKind::Shovel,
    from: BlockKind::Mycelium,
    to: BlockKind::DirtPath,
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
