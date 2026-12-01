//! Spec 7.3 (L2876-L2888): stonecutter conversions, one row per
//! (input, output) pair whose input and output are both catalog
//! members. Each row is one use: the input is consumed and `count`
//! of the result is given ("x2" in the spec is count 2).
//!
//! Expected rows: 204 from R190, plus 78 from R206 for the rock families
//! that became blocks (282 in all). The lines state 324 pairs in all; the
//! spec total of 351 (L2889) does not match them (see the APPROX list).
//! The skipped list below is the R190 list; the R206 rows and their own
//! skipped inputs (quartz blocks with no Quartz item, nether bricks with
//! no Nether Brick item) are noted in the recipe rows themselves.
//! R255 adds the Nether Quartz item. The R190 skips of the quartz pairs
//! below were lifted by R206 and R219, which added their rows; R255 adds
//! no stonecutter row, and the Quartz Block recipe (L2841) is a crafting
//! row in building_recipes.rs.
//!
//! Skipped pairs (120), each with its reason:
//! - L2880 Quartz Block (5): Chiseled Quartz Block, Quartz Bricks, Quartz
//!   Pillar, Quartz Slab x2, Quartz Stairs. Reason (R190 only, lifted by
//!   R255): input absent: quartz is
//!   Nether (R79).
//! - L2880 Smooth Quartz (2): Slab x2, Stairs. Reason: input absent: quartz
//!   is Nether (R79).
//! - L2881 Red Nether Bricks (3): Slab x2, Stairs, Wall. Reason: input
//!   absent: Nether material (R75, R80).
//! - L2881 Nether Bricks (4): Slab x2, Stairs, Wall, Chiseled Nether Bricks.
//!   Reason: input absent: Nether material (R75, R80).
//! - L2881 End Stone Bricks (3): Slab x2, Stairs, Wall. Reason: input
//!   absent: End material (R75, R80).
//! - L2881 Prismarine (3): Slab x2, Stairs, Wall. Reason: input absent:
//!   Prismarine family (R79).
//! - L2881 Prismarine Bricks (2): Slab x2, Stairs. Reason: input absent:
//!   Prismarine family (R79).
//! - L2881 Dark Prismarine (2): Slab x2, Stairs. Reason: input absent:
//!   Prismarine family (R79).
//! - L2881 Resin Bricks (4): Slab x2, Stairs, Wall, Chiseled Resin Bricks.
//!   Reason: input absent: resin rows of 4.4.1 (R75).
//! - L2881 End Stone (4): End Stone Bricks, Slab x2, Stairs, Wall. Reason:
//!   input absent: End material (R75, R80).
//! - L2881 Purpur Block (3): Purpur Pillar, Slab x2, Stairs. Reason: input
//!   absent: End material (R75, R80).
//! - L2883 Blackstone (12): Polished Blackstone, Polished Blackstone Bricks,
//!   Chiseled Polished Blackstone, and the slab x2, stairs, and wall of
//!   Blackstone, Polished Blackstone, and Polished Blackstone Bricks.
//!   Reason: input absent: Nether material (R75, R80).
//! - L2883 Polished Blackstone (2): Polished Blackstone Bricks, Chiseled
//!   Polished Blackstone. Reason: input absent: Nether material (R75, R80).
//! - L2885 Cinnabar (19): the Tuff pattern: polished, bricks, chiseled, and
//!   the forms of each. Reason: input absent: cinnabar and sulfur rows of
//!   4.4.1 (R75).
//! - L2885 Sulfur (19): the Tuff pattern: polished, bricks, chiseled, and
//!   the forms of each. Reason: input absent: cinnabar and sulfur rows of
//!   4.4.1 (R75).
//! - L2886 Basalt (1): Polished Basalt. Reason: input absent: Basalt family
//!   (R79).
//! - L2888 Waxed Copper Block (4 stages) (20): Cut Copper x4, Chiseled
//!   Copper x4, Copper Grate x4, Cut Copper Slab x8, Cut Copper Stairs x4
//!   for each stage. Reason: waxed copper is DEFER (R36, R76).
//! - L2888 Waxed Cut Copper (4 stages) (12): Chiseled Copper x1, Cut Copper
//!   Slab x2, Cut Copper Stairs x1 for each stage. Reason: waxed copper is
//!   DEFER (R36, R76).
//!
//! APPROX (our reading of the lines): the Polished Tuff and Tuff
//! Bricks entries (L2884) give their own slab, stairs, and wall,
//! since the spec says they "cut only to their later forms"; the
//! Cut Copper line (L2888) applies to each unwaxed stage, stage to
//! stage, as the Copper Block line does; Cobbled Deepslate keeps its
//! own slab, stairs, and wall (L2882, "all of those except Cobbled
//! Deepslate itself").
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::stonecutting_row::StonecuttingRow;
use crate::{BlockKind, CopperStage, DyeColor, ItemKind, RockKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Stonecutter rows of Spec 7.3 (L2876-L2888).
pub(crate) const STONECUTTING_RECIPES: &[StonecuttingRow] = &[
  // [L2876] Stone to Stone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Stone)),
    count: 2,
  },
  // [L2876] Stone to Stone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Stone)),
    count: 1,
  },
  // [L2876] Stone to Stone Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
    count: 1,
  },
  // [L2876] Stone to Chiseled Stone Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledStoneBricks)),
    count: 1,
  },
  // [L2876] Stone to Stone Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::StoneBricks)),
    count: 2,
  },
  // [L2876] Stone to Stone Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::StoneBricks)),
    count: 1,
  },
  // [L2876] Stone to Stone Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::StoneBricks)),
    count: 1,
  },
  // [L2876] Stone to Cobblestone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
    count: 1,
  },
  // [L2876] Stone to Cobblestone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Cobblestone)),
    count: 2,
  },
  // [L2876] Stone to Cobblestone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Cobblestone)),
    count: 1,
  },
  // [L2876] Stone to Cobblestone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Cobblestone)),
    count: 1,
  },
  // [L2877] Stone Bricks to Chiseled Stone Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledStoneBricks)),
    count: 1,
  },
  // [L2877] Stone Bricks to Stone Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::StoneBricks)),
    count: 2,
  },
  // [L2877] Stone Bricks to Stone Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::StoneBricks)),
    count: 1,
  },
  // [L2877] Stone Bricks to Stone Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::StoneBricks)),
    count: 1,
  },
  // [L2877] Cobblestone to Cobblestone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Cobblestone)),
    count: 2,
  },
  // [L2877] Cobblestone to Cobblestone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Cobblestone)),
    count: 1,
  },
  // [L2877] Cobblestone to Cobblestone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Cobblestone)),
    count: 1,
  },
  // [L2877] Mossy Cobblestone to Mossy Cobblestone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MossyCobblestone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::MossyCobblestone)),
    count: 2,
  },
  // [L2877] Mossy Cobblestone to Mossy Cobblestone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MossyCobblestone)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::MossyCobblestone,
    )),
    count: 1,
  },
  // [L2877] Mossy Cobblestone to Mossy Cobblestone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MossyCobblestone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::MossyCobblestone)),
    count: 1,
  },
  // [L2877] Mossy Stone Bricks to Mossy Stone Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MossyStoneBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::MossyStoneBricks)),
    count: 2,
  },
  // [L2877] Mossy Stone Bricks to Mossy Stone Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MossyStoneBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::MossyStoneBricks,
    )),
    count: 1,
  },
  // [L2877] Mossy Stone Bricks to Mossy Stone Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MossyStoneBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::MossyStoneBricks)),
    count: 1,
  },
  // [L2878] Granite to Granite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Granite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Granite)),
    count: 2,
  },
  // [L2878] Granite to Granite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Granite)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Granite)),
    count: 1,
  },
  // [L2878] Granite to Granite Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Granite)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Granite)),
    count: 1,
  },
  // [L2878] Granite to Polished Granite.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Granite)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedGranite)),
    count: 1,
  },
  // [L2878] Granite to Polished Granite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Granite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedGranite)),
    count: 2,
  },
  // [L2878] Granite to Polished Granite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Granite)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedGranite,
    )),
    count: 1,
  },
  // [L2878] Diorite to Diorite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Diorite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Diorite)),
    count: 2,
  },
  // [L2878] Diorite to Diorite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Diorite)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Diorite)),
    count: 1,
  },
  // [L2878] Diorite to Diorite Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Diorite)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Diorite)),
    count: 1,
  },
  // [L2878] Diorite to Polished Diorite.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Diorite)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDiorite)),
    count: 1,
  },
  // [L2878] Diorite to Polished Diorite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Diorite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedDiorite)),
    count: 2,
  },
  // [L2878] Diorite to Polished Diorite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Diorite)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedDiorite,
    )),
    count: 1,
  },
  // [L2878] Andesite to Andesite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Andesite)),
    count: 2,
  },
  // [L2878] Andesite to Andesite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Andesite)),
    count: 1,
  },
  // [L2878] Andesite to Andesite Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Andesite)),
    count: 1,
  },
  // [L2878] Andesite to Polished Andesite.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedAndesite)),
    count: 1,
  },
  // [L2878] Andesite to Polished Andesite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedAndesite)),
    count: 2,
  },
  // [L2878] Andesite to Polished Andesite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedAndesite,
    )),
    count: 1,
  },
  // [L2878] Polished Granite to Polished Granite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedGranite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedGranite)),
    count: 2,
  },
  // [L2878] Polished Granite to Polished Granite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedGranite)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedGranite,
    )),
    count: 1,
  },
  // [L2878] Polished Diorite to Polished Diorite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDiorite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedDiorite)),
    count: 2,
  },
  // [L2878] Polished Diorite to Polished Diorite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDiorite)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedDiorite,
    )),
    count: 1,
  },
  // [L2878] Polished Andesite to Polished Andesite Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedAndesite)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedAndesite)),
    count: 2,
  },
  // [L2878] Polished Andesite to Polished Andesite Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedAndesite)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedAndesite,
    )),
    count: 1,
  },
  // [L2879] Sandstone to Chiseled Sandstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledSandstone)),
    count: 1,
  },
  // [L2879] Sandstone to Cut Sandstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::CutSandstone)),
    count: 1,
  },
  // [L2879] Sandstone to Cut Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CutSandstone)),
    count: 2,
  },
  // [L2879] Sandstone to Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Sandstone)),
    count: 2,
  },
  // [L2879] Sandstone to Sandstone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Sandstone)),
    count: 1,
  },
  // [L2879] Sandstone to Sandstone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Sandstone)),
    count: 1,
  },
  // [L2879] Red Sandstone to Chiseled Red Sandstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledRedSandstone)),
    count: 1,
  },
  // [L2879] Red Sandstone to Cut Red Sandstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::CutRedSandstone)),
    count: 1,
  },
  // [L2879] Red Sandstone to Cut Red Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CutRedSandstone)),
    count: 2,
  },
  // [L2879] Red Sandstone to Red Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::RedSandstone)),
    count: 2,
  },
  // [L2879] Red Sandstone to Red Sandstone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::RedSandstone)),
    count: 1,
  },
  // [L2879] Red Sandstone to Red Sandstone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::RedSandstone)),
    count: 1,
  },
  // [L2879] Cut Sandstone to Cut Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CutSandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CutSandstone)),
    count: 2,
  },
  // [L2879] Cut Red Sandstone to Cut Red Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CutRedSandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CutRedSandstone)),
    count: 2,
  },
  // [L2880] Smooth Quartz to Smooth Quartz Slab x2 (R219).
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothQuartz)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SmoothQuartz)),
    count: 2,
  },
  // [L2880] Smooth Quartz to Smooth Quartz Stairs (R219).
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothQuartz)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::SmoothQuartz)),
    count: 1,
  },
  // [L2879] Smooth Sandstone to Smooth Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothSandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SmoothSandstone)),
    count: 2,
  },
  // [L2879] Smooth Sandstone to Smooth Sandstone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothSandstone)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::SmoothSandstone,
    )),
    count: 1,
  },
  // [L2879] Smooth Red Sandstone to Smooth Red Sandstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothRedSandstone)),
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::SmoothRedSandstone,
    )),
    count: 2,
  },
  // [L2879] Smooth Red Sandstone to Smooth Red Sandstone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothRedSandstone)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::SmoothRedSandstone,
    )),
    count: 1,
  },
  // [L2880] Smooth Stone to Smooth Stone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SmoothStone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SmoothStone)),
    count: 2,
  },
  // [L2881] Bricks to Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Bricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Bricks)),
    count: 2,
  },
  // [L2881] Bricks to Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Bricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Bricks)),
    count: 1,
  },
  // [L2881] Bricks to Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Bricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Bricks)),
    count: 1,
  },
  // [L2881] Mud Bricks to Mud Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MudBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::MudBricks)),
    count: 2,
  },
  // [L2881] Mud Bricks to Mud Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MudBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::MudBricks)),
    count: 1,
  },
  // [L2881] Mud Bricks to Mud Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::MudBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::MudBricks)),
    count: 1,
  },
  // [L2882] Deepslate to Cobbled Deepslate.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    count: 1,
  },
  // [L2882] Deepslate to Polished Deepslate.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    count: 1,
  },
  // [L2882] Deepslate to Deepslate Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    count: 1,
  },
  // [L2882] Deepslate to Deepslate Tiles.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate to Chiseled Deepslate.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledDeepslate)),
    count: 1,
  },
  // [L2882] Deepslate to Cobbled Deepslate Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CobbledDeepslate)),
    count: 2,
  },
  // [L2882] Deepslate to Cobbled Deepslate Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::CobbledDeepslate,
    )),
    count: 1,
  },
  // [L2882] Deepslate to Cobbled Deepslate Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::CobbledDeepslate)),
    count: 1,
  },
  // [L2882] Deepslate to Polished Deepslate Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::PolishedDeepslate,
    )),
    count: 2,
  },
  // [L2882] Deepslate to Polished Deepslate Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedDeepslate,
    )),
    count: 1,
  },
  // [L2882] Deepslate to Polished Deepslate Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockWall(
      RockKind::PolishedDeepslate,
    )),
    count: 1,
  },
  // [L2882] Deepslate to Deepslate Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateBricks)),
    count: 2,
  },
  // [L2882] Deepslate to Deepslate Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::DeepslateBricks,
    )),
    count: 1,
  },
  // [L2882] Deepslate to Deepslate Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateBricks)),
    count: 1,
  },
  // [L2882] Deepslate to Deepslate Tiles Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateTiles)),
    count: 2,
  },
  // [L2882] Deepslate to Deepslate Tiles Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate to Deepslate Tiles Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Polished Deepslate.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Deepslate Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Deepslate Tiles.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Chiseled Deepslate.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledDeepslate)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Cobbled Deepslate Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CobbledDeepslate)),
    count: 2,
  },
  // [L2882] Cobbled Deepslate to Cobbled Deepslate Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::CobbledDeepslate,
    )),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Cobbled Deepslate Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::CobbledDeepslate)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Polished Deepslate Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::PolishedDeepslate,
    )),
    count: 2,
  },
  // [L2882] Cobbled Deepslate to Polished Deepslate Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedDeepslate,
    )),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Polished Deepslate Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockWall(
      RockKind::PolishedDeepslate,
    )),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Deepslate Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateBricks)),
    count: 2,
  },
  // [L2882] Cobbled Deepslate to Deepslate Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::DeepslateBricks,
    )),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Deepslate Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateBricks)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Deepslate Tiles Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateTiles)),
    count: 2,
  },
  // [L2882] Cobbled Deepslate to Deepslate Tiles Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Cobbled Deepslate to Deepslate Tiles Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Polished Deepslate to Deepslate Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    count: 1,
  },
  // [L2882] Polished Deepslate to Deepslate Tiles.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Polished Deepslate to Deepslate Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateBricks)),
    count: 2,
  },
  // [L2882] Polished Deepslate to Deepslate Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::DeepslateBricks,
    )),
    count: 1,
  },
  // [L2882] Polished Deepslate to Deepslate Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateBricks)),
    count: 1,
  },
  // [L2882] Polished Deepslate to Deepslate Tiles Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateTiles)),
    count: 2,
  },
  // [L2882] Polished Deepslate to Deepslate Tiles Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Polished Deepslate to Deepslate Tiles Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate Bricks to Deepslate Tiles.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate Bricks to Deepslate Tiles Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateTiles)),
    count: 2,
  },
  // [L2882] Deepslate Bricks to Deepslate Tiles Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate Bricks to Deepslate Tiles Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate Tiles to Deepslate Tiles Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateTiles)),
    count: 2,
  },
  // [L2882] Deepslate Tiles to Deepslate Tiles Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2882] Deepslate Tiles to Deepslate Tiles Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateTiles)),
    count: 1,
  },
  // [L2884] Tuff to Polished Tuff.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedTuff)),
    count: 1,
  },
  // [L2884] Tuff to Tuff Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::TuffBricks)),
    count: 1,
  },
  // [L2884] Tuff to Chiseled Tuff.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledTuff)),
    count: 1,
  },
  // [L2884] Tuff to Chiseled Tuff Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledTuffBricks)),
    count: 1,
  },
  // [L2884] Tuff to Tuff Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Tuff)),
    count: 2,
  },
  // [L2884] Tuff to Tuff Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Tuff)),
    count: 1,
  },
  // [L2884] Tuff to Tuff Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Tuff)),
    count: 1,
  },
  // [L2884] Tuff to Polished Tuff Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedTuff)),
    count: 2,
  },
  // [L2884] Tuff to Polished Tuff Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::PolishedTuff)),
    count: 1,
  },
  // [L2884] Tuff to Polished Tuff Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedTuff)),
    count: 1,
  },
  // [L2884] Tuff to Tuff Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::TuffBricks)),
    count: 2,
  },
  // [L2884] Tuff to Tuff Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::TuffBricks)),
    count: 1,
  },
  // [L2884] Tuff to Tuff Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Tuff)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::TuffBricks)),
    count: 1,
  },
  // [L2884] Polished Tuff to Polished Tuff Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedTuff)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedTuff)),
    count: 2,
  },
  // [L2884] Polished Tuff to Polished Tuff Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedTuff)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::PolishedTuff)),
    count: 1,
  },
  // [L2884] Polished Tuff to Polished Tuff Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedTuff)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedTuff)),
    count: 1,
  },
  // [L2884] Tuff Bricks to Tuff Bricks Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::TuffBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::TuffBricks)),
    count: 2,
  },
  // [L2884] Tuff Bricks to Tuff Bricks Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::TuffBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::TuffBricks)),
    count: 1,
  },
  // [L2884] Tuff Bricks to Tuff Bricks Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::TuffBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::TuffBricks)),
    count: 1,
  },
  // [L2887] White Concrete to White Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::White)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::White)),
    count: 2,
  },
  // [L2887] White Concrete to White Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::White)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::White)),
    count: 1,
  },
  // [L2887] Orange Concrete to Orange Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Orange)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Orange)),
    count: 2,
  },
  // [L2887] Orange Concrete to Orange Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Orange)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Orange)),
    count: 1,
  },
  // [L2887] Magenta Concrete to Magenta Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Magenta)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Magenta)),
    count: 2,
  },
  // [L2887] Magenta Concrete to Magenta Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Magenta)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Magenta)),
    count: 1,
  },
  // [L2887] Light Blue Concrete to Light Blue Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::LightBlue)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::LightBlue)),
    count: 2,
  },
  // [L2887] Light Blue Concrete to Light Blue Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::LightBlue)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::LightBlue)),
    count: 1,
  },
  // [L2887] Yellow Concrete to Yellow Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Yellow)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Yellow)),
    count: 2,
  },
  // [L2887] Yellow Concrete to Yellow Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Yellow)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Yellow)),
    count: 1,
  },
  // [L2887] Lime Concrete to Lime Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Lime)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Lime)),
    count: 2,
  },
  // [L2887] Lime Concrete to Lime Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Lime)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Lime)),
    count: 1,
  },
  // [L2887] Pink Concrete to Pink Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Pink)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Pink)),
    count: 2,
  },
  // [L2887] Pink Concrete to Pink Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Pink)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Pink)),
    count: 1,
  },
  // [L2887] Gray Concrete to Gray Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Gray)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Gray)),
    count: 2,
  },
  // [L2887] Gray Concrete to Gray Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Gray)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Gray)),
    count: 1,
  },
  // [L2887] Light Gray Concrete to Light Gray Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::LightGray)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::LightGray)),
    count: 2,
  },
  // [L2887] Light Gray Concrete to Light Gray Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::LightGray)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::LightGray)),
    count: 1,
  },
  // [L2887] Cyan Concrete to Cyan Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Cyan)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Cyan)),
    count: 2,
  },
  // [L2887] Cyan Concrete to Cyan Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Cyan)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Cyan)),
    count: 1,
  },
  // [L2887] Purple Concrete to Purple Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Purple)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Purple)),
    count: 2,
  },
  // [L2887] Purple Concrete to Purple Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Purple)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Purple)),
    count: 1,
  },
  // [L2887] Blue Concrete to Blue Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Blue)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Blue)),
    count: 2,
  },
  // [L2887] Blue Concrete to Blue Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Blue)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Blue)),
    count: 1,
  },
  // [L2887] Brown Concrete to Brown Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Brown)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Brown)),
    count: 2,
  },
  // [L2887] Brown Concrete to Brown Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Brown)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Brown)),
    count: 1,
  },
  // [L2887] Green Concrete to Green Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Green)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Green)),
    count: 2,
  },
  // [L2887] Green Concrete to Green Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Green)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Green)),
    count: 1,
  },
  // [L2887] Red Concrete to Red Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Red)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Red)),
    count: 2,
  },
  // [L2887] Red Concrete to Red Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Red)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Red)),
    count: 1,
  },
  // [L2887] Black Concrete to Black Concrete Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Black)),
    result: ItemKind::Block(BlockKind::ConcreteSlab(DyeColor::Black)),
    count: 2,
  },
  // [L2887] Black Concrete to Black Concrete Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Concrete(DyeColor::Black)),
    result: ItemKind::Block(BlockKind::ConcreteStairs(DyeColor::Black)),
    count: 1,
  },
  // [L2888] Copper Block to Cut Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Unaffected)),
    count: 4,
  },
  // [L2888] Copper Block to Chiseled Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Unaffected,
    )),
    count: 4,
  },
  // [L2888] Copper Block to Copper Grate x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Unaffected)),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper Slab x8.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(
      CopperStage::Unaffected,
    )),
    count: 8,
  },
  // [L2888] Copper Block to Cut Copper Stairs x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Unaffected,
    )),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Exposed)),
    count: 4,
  },
  // [L2888] Copper Block to Chiseled Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(CopperStage::Exposed)),
    count: 4,
  },
  // [L2888] Copper Block to Copper Grate x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Exposed)),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper Slab x8.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(CopperStage::Exposed)),
    count: 8,
  },
  // [L2888] Copper Block to Cut Copper Stairs x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Exposed,
    )),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Weathered)),
    count: 4,
  },
  // [L2888] Copper Block to Chiseled Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Weathered,
    )),
    count: 4,
  },
  // [L2888] Copper Block to Copper Grate x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Weathered)),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper Slab x8.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(
      CopperStage::Weathered,
    )),
    count: 8,
  },
  // [L2888] Copper Block to Cut Copper Stairs x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Weathered,
    )),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Oxidized)),
    count: 4,
  },
  // [L2888] Copper Block to Chiseled Copper x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Oxidized,
    )),
    count: 4,
  },
  // [L2888] Copper Block to Copper Grate x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Oxidized)),
    count: 4,
  },
  // [L2888] Copper Block to Cut Copper Slab x8.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(CopperStage::Oxidized)),
    count: 8,
  },
  // [L2888] Copper Block to Cut Copper Stairs x4.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Oxidized,
    )),
    count: 4,
  },
  // [L2888] Cut Copper to Chiseled Copper.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Unaffected,
    )),
    count: 1,
  },
  // [L2888] Cut Copper to Cut Copper Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(
      CopperStage::Unaffected,
    )),
    count: 2,
  },
  // [L2888] Cut Copper to Cut Copper Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Unaffected)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Unaffected,
    )),
    count: 1,
  },
  // [L2888] Cut Copper to Chiseled Copper.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(CopperStage::Exposed)),
    count: 1,
  },
  // [L2888] Cut Copper to Cut Copper Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(CopperStage::Exposed)),
    count: 2,
  },
  // [L2888] Cut Copper to Cut Copper Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Exposed)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Exposed,
    )),
    count: 1,
  },
  // [L2888] Cut Copper to Chiseled Copper.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Weathered,
    )),
    count: 1,
  },
  // [L2888] Cut Copper to Cut Copper Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(
      CopperStage::Weathered,
    )),
    count: 2,
  },
  // [L2888] Cut Copper to Cut Copper Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Weathered)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Weathered,
    )),
    count: 1,
  },
  // [L2888] Cut Copper to Chiseled Copper.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Oxidized,
    )),
    count: 1,
  },
  // [L2888] Cut Copper to Cut Copper Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::CutCopperSlab(CopperStage::Oxidized)),
    count: 2,
  },
  // [L2888] Cut Copper to Cut Copper Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::CutCopper(CopperStage::Oxidized)),
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Oxidized,
    )),
    count: 1,
  },
  // [L2883] Blackstone to Polished Blackstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedBlackstone)),
    count: 1,
  },
  // [L2883] Blackstone to Polished Blackstone Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::PolishedBlackstoneBricks,
    )),
    count: 1,
  },
  // [L2883] Blackstone to Chiseled Polished Blackstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::ChiseledPolishedBlackstone,
    )),
    count: 1,
  },
  // [L2883] Blackstone to Blackstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Blackstone)),
    count: 2,
  },
  // [L2883] Blackstone to Blackstone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Blackstone)),
    count: 1,
  },
  // [L2883] Blackstone to Blackstone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Blackstone)),
    count: 1,
  },
  // [L2883] Blackstone to Polished Blackstone Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::PolishedBlackstone,
    )),
    count: 2,
  },
  // [L2883] Blackstone to Polished Blackstone Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedBlackstone,
    )),
    count: 1,
  },
  // [L2883] Blackstone to Polished Blackstone Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockWall(
      RockKind::PolishedBlackstone,
    )),
    count: 1,
  },
  // [L2883] Blackstone to Polished Blackstone Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::PolishedBlackstoneBricks,
    )),
    count: 2,
  },
  // [L2883] Blackstone to Polished Blackstone Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedBlackstoneBricks,
    )),
    count: 1,
  },
  // [L2883] Blackstone to Polished Blackstone Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Blackstone)),
    result: ItemKind::Block(BlockKind::RockWall(
      RockKind::PolishedBlackstoneBricks,
    )),
    count: 1,
  },
  // [L2883] Polished Blackstone to Polished Blackstone Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(
      RockKind::PolishedBlackstone,
    )),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::PolishedBlackstoneBricks,
    )),
    count: 1,
  },
  // [L2883] Polished Blackstone to Chiseled Polished Blackstone.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(
      RockKind::PolishedBlackstone,
    )),
    result: ItemKind::Block(BlockKind::Rock(
      RockKind::ChiseledPolishedBlackstone,
    )),
    count: 1,
  },
  // [L2886] Basalt to Polished Basalt.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Basalt)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedBasalt)),
    count: 1,
  },
  // [L2880] Quartz Block to Chiseled Quartz Block.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledQuartzBlock)),
    count: 1,
  },
  // [L2880] Quartz Block to Quartz Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::QuartzBricks)),
    count: 1,
  },
  // [L2880] Quartz Block to Quartz Pillar.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::QuartzPillar)),
    count: 1,
  },
  // [L2880] Quartz Block to Quartz Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::QuartzBlock)),
    count: 2,
  },
  // [L2880] Quartz Block to Quartz Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::QuartzBlock)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::QuartzBlock)),
    count: 1,
  },
  // [L2881] Purpur Block to Purpur Pillar.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PurpurBlock)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PurpurPillar)),
    count: 1,
  },
  // [L2881] Purpur Block to Purpur Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PurpurBlock)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PurpurBlock)),
    count: 2,
  },
  // [L2881] Purpur Block to Purpur Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PurpurBlock)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::PurpurBlock)),
    count: 1,
  },
  // [L2881] End Stone to End Stone Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::EndStone)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::EndStoneBricks)),
    count: 1,
  },
  // [L2881] End Stone Bricks to End Stone Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::EndStoneBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::EndStoneBricks)),
    count: 2,
  },
  // [L2881] End Stone Bricks to End Stone Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::EndStoneBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::EndStoneBricks)),
    count: 1,
  },
  // [L2881] End Stone Bricks to End Stone Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::EndStoneBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::EndStoneBricks)),
    count: 1,
  },
  // [L2881] Red Nether Bricks to Red Nether Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedNetherBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::RedNetherBricks)),
    count: 2,
  },
  // [L2881] Red Nether Bricks to Red Nether Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedNetherBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::RedNetherBricks,
    )),
    count: 1,
  },
  // [L2881] Red Nether Bricks to Red Nether Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::RedNetherBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::RedNetherBricks)),
    count: 1,
  },
  // [L2881] Prismarine to Prismarine Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Prismarine)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Prismarine)),
    count: 2,
  },
  // [L2881] Prismarine to Prismarine Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Prismarine)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Prismarine)),
    count: 1,
  },
  // [L2881] Prismarine to Prismarine Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Prismarine)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Prismarine)),
    count: 1,
  },
  // [L2881] Prismarine Bricks to Prismarine Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PrismarineBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PrismarineBricks)),
    count: 2,
  },
  // [L2881] Prismarine Bricks to Prismarine Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PrismarineBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PrismarineBricks,
    )),
    count: 1,
  },
  // [L2881] Dark Prismarine to Dark Prismarine Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DarkPrismarine)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DarkPrismarine)),
    count: 2,
  },
  // [L2881] Dark Prismarine to Dark Prismarine Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::DarkPrismarine)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DarkPrismarine)),
    count: 1,
  },
  // [L2881] Nether Bricks to Chiseled Nether Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::NetherBricks)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledNetherBricks)),
    count: 1,
  },
  // [L2881] Resin Bricks to Resin Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::ResinBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::ResinBricks)),
    count: 2,
  },
  // [L2881] Resin Bricks to Resin Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::ResinBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::ResinBricks)),
    count: 1,
  },
  // [L2881] Resin Bricks to Resin Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::ResinBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::ResinBricks)),
    count: 1,
  },
  // [L2881] Resin Bricks to Chiseled Resin Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::ResinBricks)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledResinBricks)),
    count: 1,
  },
  // [L2885] Cinnabar to Polished Cinnabar.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedCinnabar)),
    count: 1,
  },
  // [L2885] Cinnabar to Cinnabar Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::CinnabarBricks)),
    count: 1,
  },
  // [L2885] Cinnabar to Chiseled Cinnabar.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledCinnabar)),
    count: 1,
  },
  // [L2885] Cinnabar to Cinnabar Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Cinnabar)),
    count: 2,
  },
  // [L2885] Cinnabar to Cinnabar Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Cinnabar)),
    count: 1,
  },
  // [L2885] Cinnabar to Cinnabar Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Cinnabar)),
    count: 1,
  },
  // [L2885] Cinnabar to Polished Cinnabar Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedCinnabar)),
    count: 2,
  },
  // [L2885] Cinnabar to Polished Cinnabar Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedCinnabar,
    )),
    count: 1,
  },
  // [L2885] Cinnabar to Polished Cinnabar Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedCinnabar)),
    count: 1,
  },
  // [L2885] Cinnabar to Cinnabar Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CinnabarBricks)),
    count: 2,
  },
  // [L2885] Cinnabar to Cinnabar Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::CinnabarBricks,
    )),
    count: 1,
  },
  // [L2885] Cinnabar to Cinnabar Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Cinnabar)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::CinnabarBricks)),
    count: 1,
  },
  // [L2885] Polished Cinnabar to Polished Cinnabar Slab x2.
  // APPROX: the Polished and Bricks forms cut to their own slab, stairs,
  // and wall, as the Tuff rows (L2884) do.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedCinnabar)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedCinnabar)),
    count: 2,
  },
  // [L2885] Polished Cinnabar to Polished Cinnabar Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedCinnabar)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedCinnabar,
    )),
    count: 1,
  },
  // [L2885] Polished Cinnabar to Polished Cinnabar Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedCinnabar)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedCinnabar)),
    count: 1,
  },
  // [L2885] Cinnabar Bricks to Cinnabar Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CinnabarBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CinnabarBricks)),
    count: 2,
  },
  // [L2885] Cinnabar Bricks to Cinnabar Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CinnabarBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::CinnabarBricks,
    )),
    count: 1,
  },
  // [L2885] Cinnabar Bricks to Cinnabar Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::CinnabarBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::CinnabarBricks)),
    count: 1,
  },
  // [L2885] Sulfur to Polished Sulfur.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedSulfur)),
    count: 1,
  },
  // [L2885] Sulfur to Sulfur Bricks.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::SulfurBricks)),
    count: 1,
  },
  // [L2885] Sulfur to Chiseled Sulfur.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledSulfur)),
    count: 1,
  },
  // [L2885] Sulfur to Sulfur Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Sulfur)),
    count: 2,
  },
  // [L2885] Sulfur to Sulfur Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Sulfur)),
    count: 1,
  },
  // [L2885] Sulfur to Sulfur Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Sulfur)),
    count: 1,
  },
  // [L2885] Sulfur to Polished Sulfur Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedSulfur)),
    count: 2,
  },
  // [L2885] Sulfur to Polished Sulfur Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::PolishedSulfur)),
    count: 1,
  },
  // [L2885] Sulfur to Polished Sulfur Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedSulfur)),
    count: 1,
  },
  // [L2885] Sulfur to Sulfur Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SulfurBricks)),
    count: 2,
  },
  // [L2885] Sulfur to Sulfur Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::SulfurBricks)),
    count: 1,
  },
  // [L2885] Sulfur to Sulfur Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::Sulfur)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::SulfurBricks)),
    count: 1,
  },
  // [L2885] Polished Sulfur to Polished Sulfur Slab x2.
  // APPROX: the Polished and Bricks forms cut to their own slab, stairs,
  // and wall, as the Tuff rows (L2884) do.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedSulfur)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedSulfur)),
    count: 2,
  },
  // [L2885] Polished Sulfur to Polished Sulfur Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedSulfur)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::PolishedSulfur)),
    count: 1,
  },
  // [L2885] Polished Sulfur to Polished Sulfur Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::PolishedSulfur)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedSulfur)),
    count: 1,
  },
  // [L2885] Sulfur Bricks to Sulfur Brick Slab x2.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SulfurBricks)),
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SulfurBricks)),
    count: 2,
  },
  // [L2885] Sulfur Bricks to Sulfur Brick Stairs.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SulfurBricks)),
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::SulfurBricks)),
    count: 1,
  },
  // [L2885] Sulfur Bricks to Sulfur Brick Wall.
  StonecuttingRow {
    input: ItemKind::Block(BlockKind::Rock(RockKind::SulfurBricks)),
    result: ItemKind::Block(BlockKind::RockWall(RockKind::SulfurBricks)),
    count: 1,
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
