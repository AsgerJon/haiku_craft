//! Stronghold design specification 4, 6, 8.6, 10, 14.1 (R528, R531):
//! expected rows 15.
//!
//! Kinds: the warded masonry (`WardedStoneBricks`, `WardedMossyStoneBricks`,
//! `WardedCrackedStoneBricks`, `WardedDeepslateBricks`,
//! `WardedCrackedDeepslateBricks`, the two warded stairs, and
//! `WardedObsidian`), the `WardedGrate`, the `Ward`, the `Brazier`, the
//! `Pedestal` and `KeystonePedestal`, the `ProvisionChest`, and the
//! `WardedLamp` of R531. They stand
//! apart from the `RockKind` families: a rock kind carries slabs, walls, a
//! stonecutter row and fixed-length arrays, and the warded blocks need none
//! of those. These rows are catalog data only; their behaviour (the ward's
//! credit rule, the pedestal's item, the provision chest's contents) is
//! later work.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, PropertySpec, RenderLayer, StateFlags,
  ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Hardness of every unbreakable stronghold block: it never breaks, as
/// Bedrock (L1763; R528).
const UNBREAKABLE_HARDNESS: f32 = -1.0;

/// Blast resistance of every unbreakable stronghold block, copied from
/// Bedrock (L1763; R528).
const UNBREAKABLE_RESISTANCE: f32 = 3600000.0;

/// Hardness and resistance of the two pedestals: those of the Quartz Block
/// (L1584). APPROX: the stronghold spec says only "crafted from quartz".
const PEDESTAL_STRENGTH: f32 = 0.8;

/// Hardness and resistance of the brazier: those of the Lantern, the other
/// metal light (L1716). APPROX: the spec gives no value.
const BRAZIER_STRENGTH: f32 = 3.5;

/// Light of the Ward (R528). APPROX: the spec says only that it is a
/// barrier, so the 7 is ours, to read as a magic barrier.
const WARD_LIGHT: u8 = 7;

/// Light of a lit brazier (R528): as a torch's strongest light (L1725).
const BRAZIER_LIGHT: u8 = 15;

/// Light of a lit Warded Lamp (R531): the strongest light, as the
/// Redstone Lamp's (L1725). The spec gives the lamp no value (it names
/// "fully lit" halls and says "the lights come on", design 8.3 and 10.1).
const LAMP_LIGHT: u8 = 15;

/// An unbreakable opaque cube in the look of ordinary masonry (R528): the
/// values of Bedrock, no drop, no item, and not a spawn floor (APPROX: the
/// staging halls and arenas keep their natural spawns off). It still
/// conducts redstone, as Bedrock does.
const WARDED: BlockRow = BlockRow {
  hardness: UNBREAKABLE_HARDNESS,
  resistance: UNBREAKABLE_RESISTANCE,
  loot: BlockLoot::Nothing,
  flags: StateFlags::REDSTONE_CONDUCTOR,
  item_stack: None,
  ..BlockRow::SOLID
};

/// The stairs of warded masonry (R528): the shapes and properties of any
/// rock's stairs, with the warded values.
const WARDED_STAIRS: BlockRow = BlockRow {
  model: BlockModel::Stairs,
  properties: PropertySpec::STAIRS,
  ..WARDED
};

/// A pedestal (R528): quartz strength, a pickaxe, drops itself, the
/// pedestal's boxes. APPROX: it is marked as having a block entity, as the
/// item it holds will live in one; the world tolerates a flagged block with
/// no entity (`Session::lose_entry` returns when it finds none), and the
/// flag keeps a piston from moving the block and its item.
const PEDESTAL: BlockRow = BlockRow {
  hardness: PEDESTAL_STRENGTH,
  resistance: PEDESTAL_STRENGTH,
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  model: BlockModel::Pedestal,
  opacity: 0,
  flags: StateFlags::HAS_BLOCK_ENTITY,
  ..BlockRow::SOLID
};

/// The stronghold blocks of R528, one row per block.
pub(crate) const STRONGHOLD: &[BlockRow] = &[
  // [S8.6][S14.1] Warded Stone Bricks: the look of Stone Bricks
  // (`stone_bricks`, texture_pack.rs). Unbreakable.
  BlockRow {
    kind: BlockKind::WardedStoneBricks,
    name: "warded_stone_bricks",
    display_name: "Warded Stone Bricks",
    ..WARDED
  },
  // [S14.1] Warded Mossy Stone Bricks: the look of Mossy Stone Bricks.
  BlockRow {
    kind: BlockKind::WardedMossyStoneBricks,
    name: "warded_mossy_stone_bricks",
    display_name: "Warded Mossy Stone Bricks",
    ..WARDED
  },
  // [S14.1] Warded Cracked Stone Bricks: the look of Cracked Stone Bricks.
  BlockRow {
    kind: BlockKind::WardedCrackedStoneBricks,
    name: "warded_cracked_stone_bricks",
    display_name: "Warded Cracked Stone Bricks",
    ..WARDED
  },
  // [S14.1] Warded Deepslate Bricks: the look of Deepslate Bricks.
  BlockRow {
    kind: BlockKind::WardedDeepslateBricks,
    name: "warded_deepslate_bricks",
    display_name: "Warded Deepslate Bricks",
    ..WARDED
  },
  // [S14.1] Warded Cracked Deepslate Bricks: the look of Cracked
  // Deepslate Bricks.
  BlockRow {
    kind: BlockKind::WardedCrackedDeepslateBricks,
    name: "warded_cracked_deepslate_bricks",
    display_name: "Warded Cracked Deepslate Bricks",
    ..WARDED
  },
  // [S14.1] Warded Stone Brick Stairs: the stairs of Warded Stone Bricks.
  BlockRow {
    kind: BlockKind::WardedStoneBrickStairs,
    name: "warded_stone_brick_stairs",
    display_name: "Warded Stone Brick Stairs",
    ..WARDED_STAIRS
  },
  // [S14.1] Warded Deepslate Brick Stairs: the stairs of Warded Deepslate
  // Bricks.
  BlockRow {
    kind: BlockKind::WardedDeepslateBrickStairs,
    name: "warded_deepslate_brick_stairs",
    display_name: "Warded Deepslate Brick Stairs",
    ..WARDED_STAIRS
  },
  // [S8.6] Warded Obsidian: the look of Obsidian, unbreakable. It is not
  // the Obsidian of a portal frame, so no portal rule reads it.
  BlockRow {
    kind: BlockKind::WardedObsidian,
    name: "warded_obsidian",
    display_name: "Warded Obsidian",
    ..WARDED
  },
  // [S8.6] Warded Grate: the see-through grating of the Well. A full cube
  // (walkable on top), opacity 0, the cutout layer, in the look of the
  // Copper Grate (`copper_grate`, which has holes). It is not a redstone
  // conductor, as the Copper Grate is not.
  BlockRow {
    kind: BlockKind::WardedGrate,
    name: "warded_grate",
    display_name: "Warded Grate",
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..WARDED
  },
  // [S4][S8.4] Ward: the credit barrier. A full unbreakable cube that
  // lets light through (opacity 0), translucent, in the look of purple
  // stained glass (`purple_stained_glass`), so it differs from the grate.
  // APPROX: light 7. Later code removes it for a player who holds the
  // credit; this row only sets the block.
  BlockRow {
    kind: BlockKind::Ward,
    name: "ward",
    display_name: "Ward",
    light: WARD_LIGHT,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Translucent,
    ..WARDED
  },
  // [S14.1] Brazier: "the fire that never goes out". The `Lit` flag is
  // off by default, and light is 15 only while lit (the registry reads
  // `Lit`). APPROX: 3.5 / 3.5 with a pickaxe, as the Lantern, and it drops
  // itself. No rule in the game puts it out: it has no `Waterlogged`
  // state, no random tick, and no flag that rain or water reads. Its look
  // is `netherite_block`, with `shroomlight` while lit.
  BlockRow {
    kind: BlockKind::Brazier,
    name: "brazier",
    display_name: "Brazier",
    hardness: BRAZIER_STRENGTH,
    resistance: BRAZIER_STRENGTH,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::Brazier,
    properties: PropertySpec::LIT,
    light: BRAZIER_LIGHT,
    opacity: 0,
    flags: StateFlags::NONE,
    ..BlockRow::SOLID
  },
  // [S4][S6.1] Pedestal: quartz strength, the quartz look (`quartz_block`).
  // Its recipe is in building_recipes.rs.
  BlockRow {
    kind: BlockKind::Pedestal,
    name: "pedestal",
    display_name: "Pedestal",
    ..PEDESTAL
  },
  // [S4][S6.1][S6.2] Keystone Pedestal: the same strength and shape, in
  // the look of the Chiseled Quartz Block (`chiseled_quartz_block`), so it
  // differs from the Pedestal. Its recipe is in building_recipes.rs.
  BlockRow {
    kind: BlockKind::KeystonePedestal,
    name: "keystone_pedestal",
    display_name: "Keystone Pedestal",
    ..PEDESTAL
  },
  // [S4][S10.2] Provision Chest: an unbreakable full cube in the look of
  // the Barrel (`barrel`), with no item. Marked as having a block entity
  // (see `PEDESTAL`). Its behaviour is later work.
  BlockRow {
    kind: BlockKind::ProvisionChest,
    name: "provision_chest",
    display_name: "Provision Chest",
    flags: StateFlags::REDSTONE_CONDUCTOR
      .union(StateFlags::HAS_BLOCK_ENTITY),
    ..WARDED
  },
  // [S8.3][S10.1] Warded Lamp (R531): an unbreakable opaque cube in the
  // look of the Redstone Lamp (`redstone_lamp`, `redstone_lamp_on` while
  // lit). Only the `Lit` state, off by default; light 15 only while lit
  // (the registry reads `Lit`). It is no redstone consumer: only
  // generation and the encounter code switch it.
  BlockRow {
    kind: BlockKind::WardedLamp,
    name: "warded_lamp",
    display_name: "Warded Lamp",
    properties: PropertySpec::LIT,
    light: LAMP_LIGHT,
    ..WARDED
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
  use crate::{BlockStateId, Content, ItemKind, PropertyKey, RockKind};

  /// The row of `kind`.
  fn row(kind: BlockKind) -> &'static BlockRow {
    STRONGHOLD
      .iter()
      .find(|r| r.kind == kind)
      .expect("a stronghold row")
  }

  #[test]
  fn r528_the_table_holds_the_fifteen_stronghold_kinds_once() {
    let kinds: Vec<BlockKind> = STRONGHOLD.iter().map(|r| r.kind).collect();
    assert_eq!(kinds, BlockKind::STRONGHOLD.to_vec());
  }

  #[test]
  fn r528_the_unbreakable_rows_copy_bedrock_and_drop_nothing() {
    let content = Content::get();
    let bedrock = content.blocks.def(content.blocks.id(BlockKind::Bedrock));
    for kind in BlockKind::STRONGHOLD {
      if !kind.is_stronghold_unbreakable() {
        continue;
      }
      let def = content.blocks.def(content.blocks.id(kind));
      assert_eq!(def.hardness, bedrock.hardness, "{kind:?} hardness");
      assert_eq!(def.resistance, bedrock.resistance, "{kind:?} resistance");
      assert_eq!(def.loot, BlockLoot::Nothing, "{kind:?} drops nothing");
      assert_eq!(def.item_stack, None, "{kind:?} has no item form");
      assert_eq!(
        content.items.try_id(ItemKind::Block(kind)),
        None,
        "{kind:?} has no item"
      );
    }
  }

  #[test]
  fn r531_a_warded_lamp_gives_light_15_only_while_lit_and_starts_unlit() {
    let content = Content::get();
    let unlit = content.blocks.default_state(BlockKind::WardedLamp);
    assert_eq!(content.blocks.value(unlit, PropertyKey::Lit), Some(0));
    assert_eq!(content.blocks.info(unlit).emission, 0, "off: no light");
    let lit = content.blocks.with_value(unlit, PropertyKey::Lit, 1);
    assert_eq!(content.blocks.info(lit).emission, 15, "lit: light 15");
    assert_eq!(content.blocks.info(lit).opacity, 15, "an opaque cube");
    let def = content.blocks.def(content.blocks.id(BlockKind::WardedLamp));
    assert_eq!(def.state_count, 2, "Lit is its only property");
    assert_eq!(def.hardness, -1.0, "unbreakable");
    assert!(BlockKind::WardedLamp.is_stronghold_unbreakable());
  }

  #[test]
  fn r528_the_pedestals_and_the_brazier_are_breakable_and_drop_themselves() {
    for kind in [
      BlockKind::Pedestal,
      BlockKind::KeystonePedestal,
      BlockKind::Brazier,
    ] {
      let r = row(kind);
      assert!(r.hardness > 0.0, "{kind:?} breaks");
      assert_eq!(r.loot, BlockLoot::Itself, "{kind:?} drops itself");
      assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "{kind:?} pickaxe");
      assert_eq!(r.item_stack, Some(64), "{kind:?} has an item");
    }
    let flags = row(BlockKind::Pedestal).flags;
    assert!(flags.contains(StateFlags::HAS_BLOCK_ENTITY));
  }

  #[test]
  fn r528_the_warded_cubes_are_opaque_and_the_see_through_ones_are_not() {
    let content = Content::get();
    for kind in BlockKind::STRONGHOLD {
      let state = content.blocks.default_state(kind);
      let info = content.blocks.info(state);
      let (opacity, emission) = (info.opacity, info.emission);
      let see_through =
        matches!(kind, BlockKind::WardedGrate | BlockKind::Ward);
      match kind {
        BlockKind::WardedGrate => {
          assert_eq!((opacity, emission), (0, 0), "{kind:?}");
          assert_eq!(info.render_layer, RenderLayer::Cutout, "{kind:?}");
        }
        BlockKind::Ward => {
          assert_eq!((opacity, emission), (0, 7), "APPROX light 7");
          assert_eq!(info.render_layer, RenderLayer::Translucent);
        }
        BlockKind::WardedStoneBrickStairs
        | BlockKind::WardedDeepslateBrickStairs
        | BlockKind::Brazier
        | BlockKind::Pedestal
        | BlockKind::KeystonePedestal => {
          assert_eq!(opacity, 0, "{kind:?} is not a cube");
        }
        _ => assert_eq!(opacity, 15, "{kind:?} is an opaque cube"),
      }
      if see_through {
        let collision = content.blocks.shape(info.collision);
        assert_eq!(collision.len(), 1, "{kind:?} is a full cube to walk on");
        assert!(info.flags.contains(StateFlags::FULL_CUBE), "{kind:?}");
      }
    }
  }

  #[test]
  fn r528_the_grate_and_the_ward_differ_in_look_and_layer() {
    let content = Content::get();
    let id = |kind: BlockKind| content.blocks.id(kind);
    let grate = content.blocks.def(id(BlockKind::WardedGrate));
    let ward = content.blocks.def(id(BlockKind::Ward));
    let grate_row = row(BlockKind::WardedGrate);
    let ward_row = row(BlockKind::Ward);
    assert_ne!(grate.name, ward.name);
    assert_ne!(grate_row.render_layer, ward_row.render_layer);
    assert_eq!(grate_row.light, 0);
    assert_eq!(ward_row.light, WARD_LIGHT);
  }

  #[test]
  fn r528_a_brazier_gives_light_15_only_while_lit_and_starts_unlit() {
    let content = Content::get();
    let unlit = content.blocks.default_state(BlockKind::Brazier);
    assert_eq!(content.blocks.value(unlit, PropertyKey::Lit), Some(0));
    assert_eq!(content.blocks.info(unlit).emission, 0, "off: no light");
    let lit = content.blocks.with_value(unlit, PropertyKey::Lit, 1);
    assert_eq!(content.blocks.info(lit).emission, 15, "lit: light 15");
    let def = content.blocks.def(content.blocks.id(BlockKind::Brazier));
    assert_eq!(def.state_count, 2, "Lit is its only property");
    let flags = content.blocks.info(lit).flags;
    assert!(!flags.contains(StateFlags::WASHABLE), "water cannot wash it");
    assert!(!flags.contains(StateFlags::WATERLOGGED), "it holds no water");
  }

  #[test]
  fn r528_the_pedestals_are_pillars_with_a_top_at_full_height() {
    let content = Content::get();
    for kind in [BlockKind::Pedestal, BlockKind::KeystonePedestal] {
      let info = content.blocks.info(content.blocks.default_state(kind));
      let boxes = content.blocks.shape(info.outline);
      assert_eq!(boxes.len(), 3, "{kind:?}: base, shaft, plate");
      let top = boxes.iter().map(|b| b.max.y).fold(0.0_f64, f64::max);
      assert_eq!(top, 1.0, "{kind:?}: an item floats above a full top");
      assert!(!info.flags.contains(StateFlags::FULL_CUBE), "{kind:?}");
      assert_eq!(content.blocks.def(info.block).hardness, 0.8);
      assert_eq!(content.blocks.def(info.block).resistance, 0.8);
    }
  }

  #[test]
  fn r528_the_warded_stairs_have_the_shapes_of_stone_brick_stairs() {
    let content = Content::get();
    let stone = content
      .blocks
      .def(content.blocks.id(BlockKind::RockStairs(RockKind::StoneBricks)));
    for kind in [
      BlockKind::WardedStoneBrickStairs,
      BlockKind::WardedDeepslateBrickStairs,
    ] {
      let warded = content.blocks.def(content.blocks.id(kind));
      assert_eq!(warded.properties, stone.properties, "{kind:?}");
      assert_eq!(warded.state_count, stone.state_count, "{kind:?}");
      assert_eq!(warded.model, BlockModel::Stairs, "{kind:?}");
      for i in 0..stone.state_count {
        let a = BlockStateId(stone.first_state.0 + i);
        let b = BlockStateId(warded.first_state.0 + i);
        let (ia, ib) = (content.blocks.info(a), content.blocks.info(b));
        let (ca, cb) = (ia.collision, ib.collision);
        assert_eq!(content.blocks.shape(ca), content.blocks.shape(cb));
        let (oa, ob) = (ia.outline, ib.outline);
        assert_eq!(content.blocks.shape(oa), content.blocks.shape(ob));
        assert_eq!(ia.opacity, ib.opacity, "{kind:?} state {i}");
      }
    }
  }

  #[test]
  fn r528_the_provision_chest_is_an_unbreakable_cube_with_no_item() {
    let content = Content::get();
    let kind = BlockKind::ProvisionChest;
    let info = content.blocks.info(content.blocks.default_state(kind));
    assert!(info.flags.contains(StateFlags::FULL_CUBE));
    let def = content.blocks.def(content.blocks.id(kind));
    assert_eq!(def.model, BlockModel::Cube);
    assert_eq!(def.hardness, -1.0);
    assert_eq!(def.item_stack, None);
  }

  #[test]
  fn r528_the_ender_compass_stacks_to_one_and_has_no_recipe() {
    let content = Content::get();
    let id = content.items.id(ItemKind::EnderCompass);
    assert_eq!(content.items.def(id).max_stack, 1);
    let made = content.recipes.all().iter().any(|r| r.result().0 == id);
    assert!(!made, "no recipe makes the compass");
  }

  #[test]
  fn r528_the_pedestals_drop_themselves_and_have_item_forms() {
    let content = Content::get();
    for kind in [BlockKind::Pedestal, BlockKind::KeystonePedestal] {
      let item = ItemKind::Block(kind);
      assert!(content.items.try_id(item).is_some(), "{kind:?} item form");
    }
    let brazier = ItemKind::Block(BlockKind::Brazier);
    assert!(content.items.try_id(brazier).is_some(), "Brazier item form");
    let recipes = |k: BlockKind| {
      let id = content.items.id(ItemKind::Block(k));
      content.recipes.all().iter().filter(|r| r.result().0 == id).count()
    };
    assert_eq!(recipes(BlockKind::Pedestal), 1);
    assert_eq!(recipes(BlockKind::KeystonePedestal), 1);
    assert_eq!(recipes(BlockKind::Brazier), 0, "no recipe");
  }
}
