//! Spec 4.4.4 (L1614-L1640): expected rows 27.
//!
//! Kinds: `Ore(k)` and `DeepslateOre(k)` for the 8 `OreKind`s,
//! `MineralBlock(k)` for the 11 `MineralKind`s (Netherite, 50 / 1200,
//! diamond tier), and `NetherQuartzOre` (R255, L1636, wood tier). Ores
//! use `BlockLoot::Item` and `xp`; Redstone ores take `PropertySpec::LIT`
//! and light 9 (L1638); Block of Coal burns 5 / 5 (L1486).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, Flammability, FortuneRule, HarvestTier,
  ItemKind, MineralKind, OreKind, PropertySpec, SilkRule, ToolKind,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
    ..PICKAXE
  },
  // [L1627] Nether Gold Ore 3 / 3, wood tier; 2 to 6 Gold Nuggets, 0 to 1
  // xp. NOT IMPLEMENTED: smelting to Gold Ingot (L2932), which is a
  // separate recipe row.
  BlockRow {
    kind: BlockKind::NetherGoldOre,
    name: "nether_gold_ore",
    display_name: "Nether Gold Ore",
    hardness: 3.0,
    resistance: 3.0,
    loot: BlockLoot::Item {
      item: ItemKind::GoldNugget,
      min: 2,
      max: 6,
    },
    fortune: FortuneRule::Multiplies,
    xp: Some((0, 1)),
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
    xp: Some((2, 5)),
    ..PICKAXE
  },
  // [L1630][L1638] Redstone Ore 3 / 3, iron tier; lit, light 9. Fortune
  // adds to its dust ("plus fortune bonus") and does not multiply it.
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
    fortune: FortuneRule::Adds { most: None },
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
    fortune: FortuneRule::Adds { most: None },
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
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
    fortune: FortuneRule::Multiplies,
    xp: Some((3, 7)),
    ..PICKAXE
  },
  // [L1636] Nether Quartz Ore 3 / 3, wood tier (the default
  // HarvestTier::None); Nether Quartz, 2 to 5 xp. R255 lifts the R75 and
  // R222 deferral. APPROX: the drop count is 1, since L1636 gives none.
  // APPROX: the model is a cube and light 0, as the light lists (L1725,
  // L1726) do not name it;
  // the solid, opaque, no-spawn, and no-conduction flags come from the
  // SOLID template, as the spec names none of them for ores.
  // NOT IMPLEMENTED: smelting to Quartz (L2932), blasting (L2940), and the
  // Nether worldgen placement (L910 names the feature, with no count).
  BlockRow {
    kind: BlockKind::NetherQuartzOre,
    name: "nether_quartz_ore",
    display_name: "Nether Quartz Ore",
    hardness: 3.0,
    resistance: 3.0,
    loot: BlockLoot::Item {
      item: ItemKind::NetherQuartz,
      min: 1,
      max: 1,
    },
    fortune: FortuneRule::Multiplies,
    xp: Some((2, 5)),
    ..PICKAXE
  },
  // [L1637][L1459][L1783] Ancient Debris 30 / 1200, diamond tier; drops
  // itself. APPROX: the model is a cube, as the spec gives no axis state.
  // NOT IMPLEMENTED: smelting to Netherite Scrap (L2932, L2940).
  BlockRow {
    kind: BlockKind::AncientDebris,
    name: "ancient_debris",
    display_name: "Ancient Debris",
    hardness: 30.0,
    resistance: 1200.0,
    harvest_tier: HarvestTier::Diamond,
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
  // [L1590][L1782] Amethyst Block 1.5 / 1.5, pickaxe tag (L1782), drops
  // itself. APPROX: the pickaxe is required, as for the metal blocks; the
  // spec names the pickaxe tag but gives no drop rule for the block.
  BlockRow {
    kind: BlockKind::AmethystBlock,
    name: "amethyst_block",
    display_name: "Amethyst Block",
    hardness: 1.5,
    resistance: 1.5,
    ..PICKAXE
  },
  // [L1590] Amethyst Cluster 1.5 / 1.5, light 5, drops 4 Amethyst Shards
  // to a pickaxe, times the factor of Fortune, and 2 where it falls off or
  // is blown up (R675). APPROX: every pickaxe counts, as the spec names a
  // tag for them and not its members. APPROX: the factor is that of the
  // ores (L1467), as the spec names one without a figure. APPROX: the
  // cluster stands on the block below only (R224).
  BlockRow {
    kind: BlockKind::AmethystCluster,
    name: "amethyst_cluster",
    display_name: "Amethyst Cluster",
    hardness: 1.5,
    resistance: 1.5,
    model: BlockModel::CrystalCluster,
    light: 5,
    loot: BlockLoot::ToolOr {
      tools: &[ToolKind::Pickaxe],
      item: ItemKind::AmethystShard,
      count: 4,
      otherwise: ItemKind::AmethystShard,
      otherwise_count: 2,
    },
    fortune: FortuneRule::Multiplies,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::PLANT
  },
  // [L1590] Large Amethyst Bud, light 4. Drops nothing except with Silk
  // Touch. Hardness 1.5 is APPROX: the spec gives the cluster's (R224).
  BlockRow {
    kind: BlockKind::LargeAmethystBud,
    name: "large_amethyst_bud",
    display_name: "Large Amethyst Bud",
    hardness: 1.5,
    resistance: 1.5,
    model: BlockModel::CrystalLarge,
    light: 4,
    loot: BlockLoot::Nothing,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::PLANT
  },
  // [L1590] Medium Amethyst Bud, light 2. As the Large Bud (R224).
  BlockRow {
    kind: BlockKind::MediumAmethystBud,
    name: "medium_amethyst_bud",
    display_name: "Medium Amethyst Bud",
    hardness: 1.5,
    resistance: 1.5,
    model: BlockModel::CrystalMedium,
    light: 2,
    loot: BlockLoot::Nothing,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::PLANT
  },
  // [L1590] Small Amethyst Bud, light 1. As the Large Bud (R224).
  BlockRow {
    kind: BlockKind::SmallAmethystBud,
    name: "small_amethyst_bud",
    display_name: "Small Amethyst Bud",
    hardness: 1.5,
    resistance: 1.5,
    model: BlockModel::CrystalSmall,
    light: 1,
    loot: BlockLoot::Nothing,
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::PLANT
  },
  // [L1590] Budding Amethyst 1.5 / 1.5, drops nothing, not even with silk
  // touch. Same tool as Amethyst Block (APPROX). NOT IMPLEMENTED: the buds
  // it grows on random ticks, so it never changes (R220).
  BlockRow {
    kind: BlockKind::BuddingAmethyst,
    name: "budding_amethyst",
    display_name: "Budding Amethyst",
    hardness: 1.5,
    resistance: 1.5,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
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

  #[test]
  fn r255_nether_quartz_ore_is_a_wood_tier_ore_with_two_to_five_xp() {
    let row = ORES_AND_MINERALS
      .iter()
      .find(|r| r.kind == BlockKind::NetherQuartzOre)
      .expect("the Nether Quartz Ore row exists (L1636)");
    assert_eq!((row.hardness, row.resistance), (3.0, 3.0));
    assert_eq!(row.harvest_tier, HarvestTier::None, "wood tier");
    assert_eq!(row.mineable, Some(ToolKind::Pickaxe));
    assert!(row.requires_tool, "all ores need a pickaxe (L1616)");
    assert_eq!(row.xp, Some((2, 5)));
  }

  #[test]
  fn r255_nether_quartz_ore_drops_one_nether_quartz() {
    let row = ORES_AND_MINERALS
      .iter()
      .find(|r| r.kind == BlockKind::NetherQuartzOre)
      .expect("the Nether Quartz Ore row exists (L1636)");
    assert_eq!(
      row.loot,
      BlockLoot::Item {
        item: ItemKind::NetherQuartz,
        min: 1,
        max: 1,
      }
    );
  }
}
