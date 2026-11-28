//! Spec 4.4.1 (L1570-L1594): expected rows 41.
//!
//! Kinds: `Rock(k)` for the 39 `RockKind`s, MagmaBlock, Obsidian. The
//! Nether, End, infested, coral, amethyst, sulfur, cinnabar, resin,
//! and Heavy Core rows of 4.4.1, Reinforced Deepslate, and Bone Block
//! (4.4.14 decorative) are absent (R75). Silk touch is DEFER, so Stone
//! and Deepslate drop their processed forms (L1593).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, HarvestTier, ItemKind, PropertySpec,
  RockKind, ToolKind,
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
  // [L1576] Smooth Red Sandstone 2 / 6.
  BlockRow {
    kind: BlockKind::Rock(RockKind::SmoothRedSandstone),
    name: "smooth_red_sandstone",
    display_name: "Smooth Red Sandstone",
    hardness: 2.0,
    resistance: 6.0,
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
    assert_eq!(STONE_AND_ROCK.len(), 41);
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
