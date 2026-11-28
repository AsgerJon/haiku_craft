//! Spec 4.4.4 (L1614-L1640): expected rows 27.
//!
//! Kinds: `Ore(k)` and `DeepslateOre(k)` for the 8 `OreKind`s,
//! `MineralBlock(k)` for the 11 `MineralKind`s (Netherite, 50 / 1200,
//! diamond tier). Ores use `BlockLoot::Item`
//! and `xp`; Redstone ores take `PropertySpec::LIT` and light 9 (L1638);
//! Block of Coal burns 5 / 5 (L1486).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, Flammability, HarvestTier, ItemKind, MineralKind,
  OreKind, PropertySpec, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1616)(L1640): ores and metal, gem, and raw blocks need a
/// pickaxe; the row sets the tier.
const PICKAXE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  ..BlockRow::SOLID
};

/// The ores and mineral blocks of Spec 4.4.4, one row per block.
pub(crate) const ORES_AND_MINERALS: &[BlockRow] = &[
  // [L1619] Coal Ore 3 / 3, wood tier; Coal, 0 to 2 xp.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Coal),
    name: "coal_ore",
    display_name: "Coal Ore",
    hardness: 3.0,
    resistance: 3.0,
    loot: BlockLoot::Item {
      item: ItemKind::Coal,
      min: 1,
      max: 1,
    },
    xp: Some((0, 2)),
    ..PICKAXE
  },
  // [L1620] Deepslate Coal Ore 4.5 / 3, wood tier; as Coal Ore.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Coal),
    name: "deepslate_coal_ore",
    display_name: "Deepslate Coal Ore",
    hardness: 4.5,
    resistance: 3.0,
    loot: BlockLoot::Item {
      item: ItemKind::Coal,
      min: 1,
      max: 1,
    },
    xp: Some((0, 2)),
    ..PICKAXE
  },
  // [L1621] Copper Ore 3 / 3, stone tier; 2 to 5 Raw Copper, no xp.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Copper),
    name: "copper_ore",
    display_name: "Copper Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    loot: BlockLoot::Item {
      item: ItemKind::RawCopper,
      min: 2,
      max: 5,
    },
    ..PICKAXE
  },
  // [L1622] Deepslate Copper Ore 4.5 / 3, stone tier; as Copper Ore.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Copper),
    name: "deepslate_copper_ore",
    display_name: "Deepslate Copper Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    loot: BlockLoot::Item {
      item: ItemKind::RawCopper,
      min: 2,
      max: 5,
    },
    ..PICKAXE
  },
  // [L1623] Iron Ore 3 / 3, stone tier; Raw Iron.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Iron),
    name: "iron_ore",
    display_name: "Iron Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    loot: BlockLoot::Item {
      item: ItemKind::RawIron,
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
  // [L1624] Deepslate Iron Ore 4.5 / 3, stone tier; Raw Iron.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Iron),
    name: "deepslate_iron_ore",
    display_name: "Deepslate Iron Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    loot: BlockLoot::Item {
      item: ItemKind::RawIron,
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
  // [L1625] Gold Ore 3 / 3, iron tier; Raw Gold.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Gold),
    name: "gold_ore",
    display_name: "Gold Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::RawGold,
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
  // [L1626] Deepslate Gold Ore 4.5 / 3, iron tier; Raw Gold.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Gold),
    name: "deepslate_gold_ore",
    display_name: "Deepslate Gold Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::RawGold,
      min: 1,
      max: 1,
    },
    ..PICKAXE
  },
  // [L1628] Lapis Lazuli Ore 3 / 3, stone tier; 4 to 9 Lapis, 2 to 5 xp.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Lapis),
    name: "lapis_lazuli_ore",
    display_name: "Lapis Lazuli Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    loot: BlockLoot::Item {
      item: ItemKind::LapisLazuli,
      min: 4,
      max: 9,
    },
    xp: Some((2, 5)),
    ..PICKAXE
  },
  // [L1629] Deepslate Lapis Lazuli Ore 4.5 / 3, stone tier; as above.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Lapis),
    name: "deepslate_lapis_lazuli_ore",
    display_name: "Deepslate Lapis Lazuli Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    loot: BlockLoot::Item {
      item: ItemKind::LapisLazuli,
      min: 4,
      max: 9,
    },
    xp: Some((2, 5)),
    ..PICKAXE
  },
  // [L1630][L1638] Redstone Ore 3 / 3, iron tier; lit, light 9.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Redstone),
    name: "redstone_ore",
    display_name: "Redstone Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::Redstone,
      min: 4,
      max: 5,
    },
    xp: Some((1, 5)),
    properties: PropertySpec::LIT,
    light: 9,
    ..PICKAXE
  },
  // [L1631][L1638] Deepslate Redstone Ore 4.5 / 3, iron tier; lit, light 9.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Redstone),
    name: "deepslate_redstone_ore",
    display_name: "Deepslate Redstone Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::Redstone,
      min: 4,
      max: 5,
    },
    xp: Some((1, 5)),
    properties: PropertySpec::LIT,
    light: 9,
    ..PICKAXE
  },
  // [L1632] Diamond Ore 3 / 3, iron tier; Diamond, 3 to 7 xp.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Diamond),
    name: "diamond_ore",
    display_name: "Diamond Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::Diamond,
      min: 1,
      max: 1,
    },
    xp: Some((3, 7)),
    ..PICKAXE
  },
  // [L1633] Deepslate Diamond Ore 4.5 / 3, iron tier; as Diamond Ore.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Diamond),
    name: "deepslate_diamond_ore",
    display_name: "Deepslate Diamond Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::Diamond,
      min: 1,
      max: 1,
    },
    xp: Some((3, 7)),
    ..PICKAXE
  },
  // [L1634] Emerald Ore 3 / 3, iron tier; Emerald, 3 to 7 xp.
  BlockRow {
    kind: BlockKind::Ore(OreKind::Emerald),
    name: "emerald_ore",
    display_name: "Emerald Ore",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::Emerald,
      min: 1,
      max: 1,
    },
    xp: Some((3, 7)),
    ..PICKAXE
  },
  // [L1635] Deepslate Emerald Ore 4.5 / 3, iron tier; as Emerald Ore.
  BlockRow {
    kind: BlockKind::DeepslateOre(OreKind::Emerald),
    name: "deepslate_emerald_ore",
    display_name: "Deepslate Emerald Ore",
    hardness: 4.5,
    resistance: 3.0,
    harvest_tier: HarvestTier::Iron,
    loot: BlockLoot::Item {
      item: ItemKind::Emerald,
      min: 1,
      max: 1,
    },
    xp: Some((3, 7)),
    ..PICKAXE
  },
  // [L1640] Block of Gold 3 / 6, iron tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Gold),
    name: "block_of_gold",
    display_name: "Block of Gold",
    hardness: 3.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Iron,
    ..PICKAXE
  },
  // [L1640] Block of Iron 5 / 6, stone tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Iron),
    name: "block_of_iron",
    display_name: "Block of Iron",
    hardness: 5.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1640] Block of Diamond 5 / 6, iron tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Diamond),
    name: "block_of_diamond",
    display_name: "Block of Diamond",
    hardness: 5.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Iron,
    ..PICKAXE
  },
  // [L1640] Block of Emerald 5 / 6, iron tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Emerald),
    name: "block_of_emerald",
    display_name: "Block of Emerald",
    hardness: 5.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Iron,
    ..PICKAXE
  },
  // [L1640] Block of Redstone 5 / 6, any pickaxe.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Redstone),
    name: "block_of_redstone",
    display_name: "Block of Redstone",
    hardness: 5.0,
    resistance: 6.0,
    ..PICKAXE
  },
  // [L1640][L1486] Block of Coal 5 / 6, any pickaxe; burns 5 / 5.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Coal),
    name: "block_of_coal",
    display_name: "Block of Coal",
    hardness: 5.0,
    resistance: 6.0,
    flammability: Some(Flammability::LOGS),
    ..PICKAXE
  },
  // [L1640] Block of Lapis Lazuli 3 / 3, stone tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Lapis),
    name: "block_of_lapis_lazuli",
    display_name: "Block of Lapis Lazuli",
    hardness: 3.0,
    resistance: 3.0,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1640] Raw Iron Block 5 / 6, stone tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::RawIron),
    name: "raw_iron_block",
    display_name: "Raw Iron Block",
    hardness: 5.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1640][L1718] Raw Copper Block 5 / 6, stone tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::RawCopper),
    name: "raw_copper_block",
    display_name: "Raw Copper Block",
    hardness: 5.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Stone,
    ..PICKAXE
  },
  // [L1640] Raw Gold Block 5 / 6, iron tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::RawGold),
    name: "raw_gold_block",
    display_name: "Raw Gold Block",
    hardness: 5.0,
    resistance: 6.0,
    harvest_tier: HarvestTier::Iron,
    ..PICKAXE
  },
  // [L1640][L1459] Block of Netherite 50 / 1200, diamond tier.
  BlockRow {
    kind: BlockKind::MineralBlock(MineralKind::Netherite),
    name: "block_of_netherite",
    display_name: "Block of Netherite",
    hardness: 50.0,
    resistance: 1200.0,
    harvest_tier: HarvestTier::Diamond,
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
