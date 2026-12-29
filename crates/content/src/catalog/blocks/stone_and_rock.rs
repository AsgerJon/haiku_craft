//! Spec 4.4.1 (L1570-L1594): expected rows 79.
//!
//! Kinds: `Rock(k)` for the 82 `RockKind`s (the seven infested blocks
//! are the last of them, R220), ReinforcedDeepslate, HeavyCore,
//! MagmaBlock, Obsidian, and Crimson and Warped Nylium (L1582). R250 adds
//! the Pointed Dripstone and the Sulfur Spike (both with the thickness and
//! vertical direction states, 1.5 / 3) and Potent Sulfur (1.5 / 6, dry
//! state only). The non-rock rows of 4.4.1 (coral, wart, shroomlight,
//! resin block, crying obsidian, ancient debris, nether gold ore) and Bone
//! Block (4.4.14 decorative) are not in this table (R75). Stone, Deepslate,
//! and Nylium drop their processed forms, and themselves with Silk Touch
//! (L1593, R675).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, FortuneRule, HarvestTier, ItemKind,
  PropertySpec, RenderLayer, RockKind, SilkRule, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1572): a pickaxe is needed (any tier unless stated),
/// and the block drops itself.
const PICKAXE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  ..BlockRow::SOLID
};

/// The stone and rock family of Spec 4.4.1, one row per block.
pub(crate) const STONE_AND_ROCK: &[BlockRow] = &[
  // [L1575] Stone 1.5 / 6; drops Cobblestone without silk touch.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Stone),
    name: "stone",
    display_name: "Stone",
    hardness: 1.5,
    resistance: 6.0,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
  // [L1575] Granite 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Granite),
    name: "granite",
    display_name: "Granite",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Polished Granite 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedGranite),
    name: "polished_granite",
    display_name: "Polished Granite",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Diorite 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Diorite),
    name: "diorite",
    display_name: "Diorite",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Polished Diorite 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedDiorite),
    name: "polished_diorite",
    display_name: "Polished Diorite",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Andesite 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Andesite),
    name: "andesite",
    display_name: "Andesite",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Polished Andesite 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedAndesite),
    name: "polished_andesite",
    display_name: "Polished Andesite",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Stone Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::StoneBricks),
    name: "stone_bricks",
    display_name: "Stone Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Mossy Stone Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::MossyStoneBricks),
    name: "mossy_stone_bricks",
    display_name: "Mossy Stone Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Cracked Stone Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CrackedStoneBricks),
    name: "cracked_stone_bricks",
    display_name: "Cracked Stone Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1575] Chiseled Stone Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledStoneBricks),
    name: "chiseled_stone_bricks",
    display_name: "Chiseled Stone Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1576] Cobblestone 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Cobblestone),
    name: "cobblestone",
    display_name: "Cobblestone",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1576] Mossy Cobblestone 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::MossyCobblestone),
    name: "mossy_cobblestone",
    display_name: "Mossy Cobblestone",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1576] Smooth Stone 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::SmoothStone),
    name: "smooth_stone",
    display_name: "Smooth Stone",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1576] Smooth Sandstone 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::SmoothSandstone),
    name: "smooth_sandstone",
    display_name: "Smooth Sandstone",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1576] Smooth Quartz Block 2 / 6 (R219). Its textures are the Quartz
  // Block's bottom file on every face (the pack has no smooth file).
  BlockRow {
    kind: BlockKind::Rock(RockKind::SmoothQuartz),
    name: "smooth_quartz",
    display_name: "Smooth Quartz Block",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1576] Smooth Red Sandstone 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::SmoothRedSandstone),
    name: "smooth_red_sandstone",
    display_name: "Smooth Red Sandstone",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1579][L1763] Reinforced Deepslate 55 / 1200, drops nothing. The
  // tool is not named; a pickaxe is used, as for the stone family. The
  // immovable flag (L1476) is read by the piston rules (R309).
  // The block breaking spec (section 10) gives hardness 55 and a harvest
  // level no tool has, so every break uses the divisor 100 and drops
  // nothing; the mining data agrees. R481 had made it unbreakable by the
  // user's rule of that day; the block breaking spec is the newer word
  // (R517).
  BlockRow {
    kind: BlockKind::ReinforcedDeepslate,
    name: "reinforced_deepslate",
    display_name: "Reinforced Deepslate",
    hardness: 55.0,
    resistance: 1200.0,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
    // CSV (textures/minecraft_mining_data.csv): min_tier never.
    harvest_tier: HarvestTier::Never,
    ..PICKAXE
  },
  // [L1591] Heavy Core 10 / 1200. The tool and the drop are not named, so
  // a pickaxe is used and it drops itself (APPROX, as Reinforced Deepslate).
  // Its model is a full cube (APPROX). It moves by the piston rules, both
  // ways, as a plain cube (L1478, R309). (R220)
  BlockRow {
    kind: BlockKind::HeavyCore,
    name: "heavy_core",
    display_name: "Heavy Core",
    hardness: 10.0,
    resistance: 1200.0,
    ..PICKAXE
  },
  // [L1578] Deepslate 3 / 6 with an axis; drops Cobbled Deepslate.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Deepslate),
    name: "deepslate",
    display_name: "Deepslate",
    hardness: 3.0,
    resistance: 6.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::CobbledDeepslate)),
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
  // [L1578] Cobbled Deepslate 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CobbledDeepslate),
    name: "cobbled_deepslate",
    display_name: "Cobbled Deepslate",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1578] Polished Deepslate 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedDeepslate),
    name: "polished_deepslate",
    display_name: "Polished Deepslate",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1578] Deepslate Tiles 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::DeepslateTiles),
    name: "deepslate_tiles",
    display_name: "Deepslate Tiles",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1578] Deepslate Bricks 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::DeepslateBricks),
    name: "deepslate_bricks",
    display_name: "Deepslate Bricks",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1578] Chiseled Deepslate 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledDeepslate),
    name: "chiseled_deepslate",
    display_name: "Chiseled Deepslate",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1578] Cracked Deepslate Bricks 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CrackedDeepslateBricks),
    name: "cracked_deepslate_bricks",
    display_name: "Cracked Deepslate Bricks",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1578] Cracked Deepslate Tiles 3.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CrackedDeepslateTiles),
    name: "cracked_deepslate_tiles",
    display_name: "Cracked Deepslate Tiles",
    hardness: 3.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1580] Tuff 1.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Tuff),
    name: "tuff",
    display_name: "Tuff",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1580] Polished Tuff 1.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedTuff),
    name: "polished_tuff",
    display_name: "Polished Tuff",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1580] Chiseled Tuff 1.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledTuff),
    name: "chiseled_tuff",
    display_name: "Chiseled Tuff",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1580] Tuff Bricks 1.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::TuffBricks),
    name: "tuff_bricks",
    display_name: "Tuff Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1580] Chiseled Tuff Bricks 1.5 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledTuffBricks),
    name: "chiseled_tuff_bricks",
    display_name: "Chiseled Tuff Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1580] Calcite 0.75 / 0.75.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Calcite),
    name: "calcite",
    display_name: "Calcite",
    hardness: 0.75,
    resistance: 0.75,
    ..PICKAXE
  },
  // [L1580] Dripstone Block 1.5 / 1.
  BlockRow {
    kind: BlockKind::Rock(RockKind::DripstoneBlock),
    name: "dripstone_block",
    display_name: "Dripstone Block",
    hardness: 1.5,
    resistance: 1.0,
    ..PICKAXE
  },
  // [L1583] Magma Block 0.5 / 0.5, light 3 [L1735].
  BlockRow {
    kind: BlockKind::MagmaBlock,
    name: "magma_block",
    display_name: "Magma Block",
    hardness: 0.5,
    resistance: 0.5,
    light: 3,
    ..PICKAXE
  },
  // [L1584] Sandstone 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Sandstone),
    name: "sandstone",
    display_name: "Sandstone",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Chiseled Sandstone 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledSandstone),
    name: "chiseled_sandstone",
    display_name: "Chiseled Sandstone",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Cut Sandstone 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CutSandstone),
    name: "cut_sandstone",
    display_name: "Cut Sandstone",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Red Sandstone 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Rock(RockKind::RedSandstone),
    name: "red_sandstone",
    display_name: "Red Sandstone",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Chiseled Red Sandstone 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledRedSandstone),
    name: "chiseled_red_sandstone",
    display_name: "Chiseled Red Sandstone",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Cut Red Sandstone 0.8 / 0.8.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CutRedSandstone),
    name: "cut_red_sandstone",
    display_name: "Cut Red Sandstone",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1585] Bricks 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Bricks),
    name: "bricks",
    display_name: "Bricks",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Mud Bricks 1.5 / 3.
  BlockRow {
    kind: BlockKind::Rock(RockKind::MudBricks),
    name: "mud_bricks",
    display_name: "Mud Bricks",
    hardness: 1.5,
    resistance: 3.0,
    ..PICKAXE
  },
  // [L1581] Blackstone 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Blackstone),
    name: "blackstone",
    display_name: "Blackstone",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1581] Polished Blackstone 2 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedBlackstone),
    name: "polished_blackstone",
    display_name: "Polished Blackstone",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1581] Polished Blackstone Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedBlackstoneBricks),
    name: "polished_blackstone_bricks",
    display_name: "Polished Blackstone Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1581] Cracked Polished Blackstone Bricks 1.5 / 6, drops itself.
  // Worldgen cracking (L1127) is not built.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CrackedPolishedBlackstoneBricks),
    name: "cracked_polished_blackstone_bricks",
    display_name: "Cracked Polished Blackstone Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1581] Chiseled Polished Blackstone 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledPolishedBlackstone),
    name: "chiseled_polished_blackstone",
    display_name: "Chiseled Polished Blackstone",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1581] Gilded Blackstone 1.5 / 6; 2 to 5 Gold Nuggets at 10 percent,
  // at about 14, 25, and 100 percent with Fortune, otherwise itself. The
  // spec has "otherwise itself with silk touch", which R675 reads as: the
  // block where the nuggets fail, and always the block with Silk Touch.
  BlockRow {
    kind: BlockKind::Rock(RockKind::GildedBlackstone),
    name: "gilded_blackstone",
    display_name: "Gilded Blackstone",
    hardness: 1.5,
    resistance: 6.0,
    loot: BlockLoot::ItemChance {
      item: ItemKind::GoldNugget,
      min: 2,
      max: 5,
      chance: 0.10,
    },
    fortune: FortuneRule::Chances([0.14, 0.25, 1.0]),
    ..PICKAXE
  },
  // [L1582] Basalt 1.25 / 4.2, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Basalt),
    name: "basalt",
    display_name: "Basalt",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1582] Polished Basalt 1.25 / 4.2, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedBasalt),
    name: "polished_basalt",
    display_name: "Polished Basalt",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1582] Smooth Basalt 1.25 / 4.2, drops itself. The geode shell
  // (L883) is not built.
  BlockRow {
    kind: BlockKind::Rock(RockKind::SmoothBasalt),
    name: "smooth_basalt",
    display_name: "Smooth Basalt",
    hardness: 1.25,
    resistance: 4.2,
    ..PICKAXE
  },
  // [L1582] Netherrack 0.4 / 0.4, drops itself. Infiniburn (L90,
  // L2023) is not built.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Netherrack),
    name: "netherrack",
    display_name: "Netherrack",
    hardness: 0.4,
    resistance: 0.4,
    ..PICKAXE
  },
  // [L1582] Crimson Nylium 0.4 hardness; resistance 0.4 is APPROX (one
  // value is stated). CSV (textures/minecraft_mining_data.csv): tool
  // pickaxe. Drops one Netherrack (count APPROX: L1582 states no count).
  // Silk Touch gives the Nylium (L1582). Spread onto Netherrack (a random
  // tick) is not built.
  BlockRow {
    kind: BlockKind::CrimsonNylium,
    name: "crimson_nylium",
    display_name: "Crimson Nylium",
    hardness: 0.4,
    resistance: 0.4,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::Netherrack)),
      min: 1,
      max: 1,
    },
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1582] Warped Nylium: as Crimson Nylium, 0.4 / 0.4 (resistance
  // APPROX), drops one Netherrack (count APPROX), itself with Silk Touch.
  // Spread is not built.
  // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
  BlockRow {
    kind: BlockKind::WarpedNylium,
    name: "warped_nylium",
    display_name: "Warped Nylium",
    hardness: 0.4,
    resistance: 0.4,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::Netherrack)),
      min: 1,
      max: 1,
    },
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1583] End Stone 3 / 9, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::EndStone),
    name: "end_stone",
    display_name: "End Stone",
    hardness: 3.0,
    resistance: 9.0,
    ..PICKAXE
  },
  // [L1583] End Stone Bricks 3 / 9, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::EndStoneBricks),
    name: "end_stone_bricks",
    display_name: "End Stone Bricks",
    hardness: 3.0,
    resistance: 9.0,
    ..PICKAXE
  },
  // [L1583] Purpur Block 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PurpurBlock),
    name: "purpur_block",
    display_name: "Purpur Block",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1583] Purpur Pillar 1.5 / 6, with an axis; drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PurpurPillar),
    name: "purpur_pillar",
    display_name: "Purpur Pillar",
    hardness: 1.5,
    resistance: 6.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..PICKAXE
  },
  // [L1584] Quartz Block 0.8 / 0.8, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::QuartzBlock),
    name: "quartz_block",
    display_name: "Quartz Block",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Chiseled Quartz Block 0.8 / 0.8, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledQuartzBlock),
    name: "chiseled_quartz_block",
    display_name: "Chiseled Quartz Block",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1584] Quartz Pillar 0.8 / 0.8, with an axis; drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::QuartzPillar),
    name: "quartz_pillar",
    display_name: "Quartz Pillar",
    hardness: 0.8,
    resistance: 0.8,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..PICKAXE
  },
  // [L1584] Quartz Bricks 0.8 / 0.8, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::QuartzBricks),
    name: "quartz_bricks",
    display_name: "Quartz Bricks",
    hardness: 0.8,
    resistance: 0.8,
    ..PICKAXE
  },
  // [L1585] Prismarine 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Prismarine),
    name: "prismarine",
    display_name: "Prismarine",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Prismarine Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PrismarineBricks),
    name: "prismarine_bricks",
    display_name: "Prismarine Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Dark Prismarine 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::DarkPrismarine),
    name: "dark_prismarine",
    display_name: "Dark Prismarine",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Nether Bricks 2 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::NetherBricks),
    name: "nether_bricks",
    display_name: "Nether Bricks",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Red Nether Bricks 2 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::RedNetherBricks),
    name: "red_nether_bricks",
    display_name: "Red Nether Bricks",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Chiseled Nether Bricks 2 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledNetherBricks),
    name: "chiseled_nether_bricks",
    display_name: "Chiseled Nether Bricks",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Cracked Nether Bricks 2 / 6, drops itself. Smelting
  // (L2935) is not built.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CrackedNetherBricks),
    name: "cracked_nether_bricks",
    display_name: "Cracked Nether Bricks",
    hardness: 2.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Resin Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ResinBricks),
    name: "resin_bricks",
    display_name: "Resin Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1585] Chiseled Resin Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledResinBricks),
    name: "chiseled_resin_bricks",
    display_name: "Chiseled Resin Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1586] Obsidian 50 / 1200, diamond tier [L1459].
  BlockRow {
    kind: BlockKind::Obsidian,
    name: "obsidian",
    display_name: "Obsidian",
    hardness: 50.0,
    resistance: 1200.0,
    harvest_tier: HarvestTier::Diamond,
    ..PICKAXE
  },
  // [L1587] Sulfur 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Sulfur),
    name: "sulfur",
    display_name: "Sulfur",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Polished Sulfur 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedSulfur),
    name: "polished_sulfur",
    display_name: "Polished Sulfur",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Sulfur Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::SulfurBricks),
    name: "sulfur_bricks",
    display_name: "Sulfur Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Chiseled Sulfur 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledSulfur),
    name: "chiseled_sulfur",
    display_name: "Chiseled Sulfur",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Cinnabar 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::Cinnabar),
    name: "cinnabar",
    display_name: "Cinnabar",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Polished Cinnabar 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::PolishedCinnabar),
    name: "polished_cinnabar",
    display_name: "Polished Cinnabar",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Cinnabar Bricks 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::CinnabarBricks),
    name: "cinnabar_bricks",
    display_name: "Cinnabar Bricks",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1587] Chiseled Cinnabar 1.5 / 6, drops itself.
  BlockRow {
    kind: BlockKind::Rock(RockKind::ChiseledCinnabar),
    name: "chiseled_cinnabar",
    display_name: "Chiseled Cinnabar",
    hardness: 1.5,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1577] Infested Stone: half the host's hardness (0.75) and resistance
  // 0.75. CSV (textures/minecraft_mining_data.csv): tool none, so no
  // mining tool speeds it. It drops the plain host with or without silk
  // touch.
  // Breaking it releases a silverfish, which is not built (R220).
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedStone),
    name: "infested_stone",
    display_name: "Infested Stone",
    hardness: 0.75,
    resistance: 0.75,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1577] Infested Cobblestone: half of 2 (1), resistance 0.75.
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedCobblestone),
    name: "infested_cobblestone",
    display_name: "Infested Cobblestone",
    hardness: 1.0,
    resistance: 0.75,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1577] Infested Stone Bricks: half of 1.5 (0.75), resistance 0.75.
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedStoneBricks),
    name: "infested_stone_bricks",
    display_name: "Infested Stone Bricks",
    hardness: 0.75,
    resistance: 0.75,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1577] Infested Mossy Stone Bricks: 0.75 / 0.75.
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedMossyStoneBricks),
    name: "infested_mossy_stone_bricks",
    display_name: "Infested Mossy Stone Bricks",
    hardness: 0.75,
    resistance: 0.75,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::MossyStoneBricks)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1577] Infested Cracked Stone Bricks: 0.75 / 0.75.
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedCrackedStoneBricks),
    name: "infested_cracked_stone_bricks",
    display_name: "Infested Cracked Stone Bricks",
    hardness: 0.75,
    resistance: 0.75,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::CrackedStoneBricks)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1577] Infested Chiseled Stone Bricks: 0.75 / 0.75.
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedChiseledStoneBricks),
    name: "infested_chiseled_stone_bricks",
    display_name: "Infested Chiseled Stone Bricks",
    hardness: 0.75,
    resistance: 0.75,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledStoneBricks)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1577][L1578] Infested Deepslate: half of 3 (1.5), resistance 0.75.
  // It has an axis, as Deepslate does, and drops plain Deepslate.
  BlockRow {
    kind: BlockKind::Rock(RockKind::InfestedDeepslate),
    name: "infested_deepslate",
    display_name: "Infested Deepslate",
    hardness: 1.5,
    resistance: 0.75,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Rock(RockKind::Deepslate)),
      min: 1,
      max: 1,
    },
    silk: SilkRule::NoDifference,
    requires_tool: false,
    // CSV (textures/minecraft_mining_data.csv): tool none.
    mineable: None,
    ..PICKAXE
  },
  // [L1589][L1572][L2432] Pointed Dripstone 1.5 / 3, with a pickaxe, and it
  // drops itself (L1572). Its thickness and vertical direction states are
  // built (R250). APPROX: the shape is four stacked bands (R250), and the
  // flags are SOLID, as the spec names none. APPROX: opacity 0 and cutout
  // drawing, as the shape is not a cube and the pack picture has holes; no
  // light (L1725 to L1737 name none). APPROX: not flammable, as the pairs at
  // L1484 to L1494 do not name it. APPROX: no waterlogged state, as L1510
  // names no speleothem. GAP (R250): the fall when its support is lost
  // (L1504, L1589, L1982, L2000), the horizontal offset of a plant of the
  // offset kind (L1565), the dripping (L6280), and the push reaction
  // (L2266).
  BlockRow {
    kind: BlockKind::PointedDripstone,
    name: "pointed_dripstone",
    display_name: "Pointed Dripstone",
    hardness: 1.5,
    resistance: 3.0,
    model: BlockModel::Pointed,
    properties: PropertySpec::SPELEOTHEM,
    opacity: 0,
    flags: StateFlags::SOLID,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1587][L1572][L2432] Sulfur Spike 1.5 / 3, as Pointed Dripstone (R250).
  // APPROX: the same shape, flags, opacity, and cutout drawing as the
  // Pointed Dripstone, as the spec gives none for it. GAP (R250): its
  // maximum growing length and growth rate (L1809), its growth, its fall
  // when its support is lost (L1504, L1982, L2000), and its offset (L1565).
  BlockRow {
    kind: BlockKind::SulfurSpike,
    name: "sulfur_spike",
    display_name: "Sulfur Spike",
    hardness: 1.5,
    resistance: 3.0,
    model: BlockModel::Pointed,
    properties: PropertySpec::SPELEOTHEM,
    opacity: 0,
    flags: StateFlags::SOLID,
    render_layer: RenderLayer::Cutout,
    ..PICKAXE
  },
  // [L1587][L1572] Potent Sulfur 1.5 / 6, with a pickaxe, and it drops
  // itself (L1572). APPROX: a plain cube, as the spec gives no model, with
  // the SOLID flags and no light, as the spec names neither (R250). Only the
  // dry state is built, as the pack has one picture (texture_pack.rs). GAP
  // (R250): the wet state (water above, L2246), the periodic dormant and
  // erupting cycle (L2246, L2247), the continuous eruption over lava
  // (L2246), the geyser launch of entities (L2248), the eruption sound
  // (L2250), the noxious gas particles (L1587), and the Nausea effect
  // (L2249, L4961). The spec says "four states" at L2245 but names five.
  BlockRow {
    kind: BlockKind::PotentSulfur,
    name: "potent_sulfur",
    display_name: "Potent Sulfur",
    hardness: 1.5,
    resistance: 6.0,
    flags: StateFlags::SOLID,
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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::blocks::block_registry::BlockRegistry;
  use crate::{BlockStateId, StateFlags};

  /// The table registered behind a minimal Air row.
  fn registry() -> BlockRegistry {
    const AIR: BlockRow = BlockRow {
      kind: BlockKind::Air,
      name: "air",
      display_name: "Air",
      hardness: 0.0,
      resistance: 0.0,
      model: BlockModel::Invisible,
      opacity: 0,
      flags: StateFlags::NONE,
      loot: BlockLoot::Nothing,
      item_stack: None,
      ..BlockRow::SOLID
    };
    BlockRegistry::build(&[&[AIR], STONE_AND_ROCK])
  }

  fn row(kind: BlockKind) -> &'static BlockRow {
    STONE_AND_ROCK
      .iter()
      .find(|r| r.kind == kind)
      .expect("the exemplar has a row for every kind it covers")
  }

  #[test]
  fn spec_4_4_1_every_rock_kind_has_exactly_one_row() {
    // 74 rock rows, Magma Block, Obsidian, and Reinforced Deepslate
    // (R206), and Smooth Quartz Block (R219). R220 adds Heavy Core and the
    // seven infested blocks. R250 adds the Pointed Dripstone, the Sulfur
    // Spike, and Potent Sulfur: 91.
    assert_eq!(STONE_AND_ROCK.len(), 91);
    for kind in RockKind::ALL {
      let n = STONE_AND_ROCK
        .iter()
        .filter(|r| r.kind == BlockKind::Rock(kind))
        .count();
      assert_eq!(n, 1, "{kind:?}");
    }
  }

  #[test]
  fn spec_4_4_1_names_follow_the_rock_kind_names() {
    for kind in RockKind::ALL {
      assert_eq!(row(BlockKind::Rock(kind)).name, kind.name());
    }
  }

  #[test]
  fn r220_infested_stone_drops_plain_stone_with_no_tool() {
    let infested = row(BlockKind::Rock(RockKind::InfestedStone));
    assert_eq!((infested.hardness, infested.resistance), (0.75, 0.75));
    assert!(!infested.requires_tool);
    assert_eq!(infested.mineable, None, "CSV: tool none");
    assert_eq!(
      infested.loot,
      BlockLoot::Item {
        item: ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
        min: 1,
        max: 1,
      }
    );
  }

  #[test]
  fn r220_each_infested_block_is_half_its_host_and_drops_it() {
    // (infested form, host, hardness of the infested form)
    let pairs = [
      (RockKind::InfestedCobblestone, RockKind::Cobblestone, 1.0),
      (RockKind::InfestedStoneBricks, RockKind::StoneBricks, 0.75),
      (
        RockKind::InfestedMossyStoneBricks,
        RockKind::MossyStoneBricks,
        0.75,
      ),
      (
        RockKind::InfestedCrackedStoneBricks,
        RockKind::CrackedStoneBricks,
        0.75,
      ),
      (
        RockKind::InfestedChiseledStoneBricks,
        RockKind::ChiseledStoneBricks,
        0.75,
      ),
      (RockKind::InfestedDeepslate, RockKind::Deepslate, 1.5),
    ];
    for (infested, host, hardness) in pairs {
      let block = row(BlockKind::Rock(infested));
      assert_eq!(block.hardness, hardness, "{infested:?}");
      assert_eq!(block.resistance, 0.75, "{infested:?}");
      assert!(!block.requires_tool, "{infested:?}");
      assert_eq!(
        block.loot,
        BlockLoot::Item {
          item: ItemKind::Block(BlockKind::Rock(host)),
          min: 1,
          max: 1,
        },
        "{infested:?}"
      );
    }
  }

  #[test]
  fn r220_infested_deepslate_has_an_axis_like_deepslate() {
    let reg = registry();
    let def = reg.def(reg.id(BlockKind::Rock(RockKind::InfestedDeepslate)));
    assert_eq!(def.state_count, 3);
    assert_eq!(
      reg.describe(def.default_state),
      "infested_deepslate[axis=y]"
    );
  }

  #[test]
  fn r220_heavy_core_is_a_pickaxe_block_that_drops_itself() {
    let heavy = row(BlockKind::HeavyCore);
    assert_eq!((heavy.hardness, heavy.resistance), (10.0, 1200.0));
    assert!(heavy.requires_tool);
    assert_eq!(heavy.mineable, Some(ToolKind::Pickaxe));
    assert_eq!(heavy.loot, BlockLoot::Itself);
  }

  #[test]
  fn spec_4_4_1_stone_is_1_5_over_6_and_drops_cobblestone() {
    let stone = row(BlockKind::Rock(RockKind::Stone));
    assert_eq!((stone.hardness, stone.resistance), (1.5, 6.0));
    assert!(stone.requires_tool);
    assert_eq!(stone.mineable, Some(ToolKind::Pickaxe));
    assert_eq!(
      stone.loot,
      BlockLoot::Item {
        item: ItemKind::Block(BlockKind::Rock(RockKind::Cobblestone)),
        min: 1,
        max: 1,
      }
    );
  }

  #[test]
  fn spec_4_4_1_cobblestone_and_smooth_forms_are_2_over_6() {
    for kind in [
      RockKind::Cobblestone,
      RockKind::MossyCobblestone,
      RockKind::SmoothStone,
      RockKind::SmoothSandstone,
      RockKind::SmoothRedSandstone,
    ] {
      let r = row(BlockKind::Rock(kind));
      assert_eq!((r.hardness, r.resistance), (2.0, 6.0), "{kind:?}");
      assert_eq!(r.loot, BlockLoot::Itself);
    }
  }

  #[test]
  fn spec_4_4_1_deepslate_has_an_axis_and_drops_cobbled_deepslate() {
    let reg = registry();
    let kind = BlockKind::Rock(RockKind::Deepslate);
    let def = reg.def(reg.id(kind));
    assert_eq!((def.hardness, def.resistance), (3.0, 6.0));
    assert_eq!(def.state_count, 3);
    assert_eq!(reg.describe(def.default_state), "deepslate[axis=y]");
    let cobbled = row(BlockKind::Rock(RockKind::CobbledDeepslate));
    assert_eq!((cobbled.hardness, cobbled.resistance), (3.5, 6.0));
  }

  #[test]
  fn spec_4_4_1_tuff_calcite_and_dripstone_values() {
    let tuff = row(BlockKind::Rock(RockKind::ChiseledTuffBricks));
    assert_eq!((tuff.hardness, tuff.resistance), (1.5, 6.0));
    let calcite = row(BlockKind::Rock(RockKind::Calcite));
    assert_eq!((calcite.hardness, calcite.resistance), (0.75, 0.75));
    let drip = row(BlockKind::Rock(RockKind::DripstoneBlock));
    assert_eq!((drip.hardness, drip.resistance), (1.5, 1.0));
  }

  #[test]
  fn spec_4_4_1_sandstones_are_0_8_and_mud_bricks_1_5_over_3() {
    for kind in [
      RockKind::Sandstone,
      RockKind::ChiseledSandstone,
      RockKind::CutSandstone,
      RockKind::RedSandstone,
      RockKind::ChiseledRedSandstone,
      RockKind::CutRedSandstone,
    ] {
      let r = row(BlockKind::Rock(kind));
      assert_eq!((r.hardness, r.resistance), (0.8, 0.8), "{kind:?}");
    }
    let mud = row(BlockKind::Rock(RockKind::MudBricks));
    assert_eq!((mud.hardness, mud.resistance), (1.5, 3.0));
  }

  #[test]
  fn spec_4_4_1_magma_block_glows_3() {
    let reg = registry();
    let s = reg.default_state(BlockKind::MagmaBlock);
    assert_eq!(reg.info(s).emission, 3);
    assert_eq!(reg.def(reg.id(BlockKind::MagmaBlock)).hardness, 0.5);
  }

  #[test]
  fn spec_4_1_2_obsidian_needs_the_diamond_tier() {
    let obsidian = row(BlockKind::Obsidian);
    assert_eq!((obsidian.hardness, obsidian.resistance), (50.0, 1200.0));
    assert_eq!(obsidian.harvest_tier, HarvestTier::Diamond);
    let stone = row(BlockKind::Rock(RockKind::Stone));
    assert_eq!(stone.harvest_tier, HarvestTier::None);
  }

  #[test]
  fn r250_the_speleothems_are_1_5_over_3_pickaxe_blocks_that_drop_self() {
    for kind in [BlockKind::PointedDripstone, BlockKind::SulfurSpike] {
      let r = row(kind);
      assert_eq!((r.hardness, r.resistance), (1.5, 3.0), "{kind:?}");
      assert!(r.requires_tool, "{kind:?} (L1572)");
      assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "{kind:?} (L2432)");
      assert_eq!(r.loot, BlockLoot::Itself, "{kind:?} (L1572)");
    }
  }

  #[test]
  fn r250_potent_sulfur_is_a_1_5_over_6_pickaxe_block_that_drops_self() {
    let potent = row(BlockKind::PotentSulfur);
    assert_eq!((potent.hardness, potent.resistance), (1.5, 6.0));
    assert!(potent.requires_tool, "L1572");
    assert_eq!(potent.mineable, Some(ToolKind::Pickaxe));
    assert_eq!(potent.loot, BlockLoot::Itself);
  }

  #[test]
  fn r250_each_speleothem_has_ten_states_and_starts_as_a_tip_up() {
    let reg = registry();
    for kind in [BlockKind::PointedDripstone, BlockKind::SulfurSpike] {
      let def = reg.def(reg.id(kind));
      assert_eq!(def.state_count, 10, "{kind:?}: 5 thicknesses, 2 ways");
      assert_eq!(
        reg.describe(def.default_state),
        format!("{}[thickness=tip,vertical_direction=up]", def.name)
      );
    }
  }

  #[test]
  fn r250_potent_sulfur_is_one_dry_cube_state() {
    let reg = registry();
    let def = reg.def(reg.id(BlockKind::PotentSulfur));
    assert_eq!(def.state_count, 1, "only the dry state is built");
    assert_eq!(reg.describe(def.default_state), "potent_sulfur");
  }

  #[test]
  fn spec_4_4_1_rocks_are_opaque_full_cubes() {
    let reg = registry();
    for kind in RockKind::ALL {
      let s = reg.default_state(BlockKind::Rock(kind));
      let info = reg.info(s);
      assert!(info.flags.contains(StateFlags::FULL_CUBE), "{kind:?}");
      assert_eq!(info.opacity, 15, "{kind:?}");
      assert_ne!(s, BlockStateId::AIR);
    }
  }
}
