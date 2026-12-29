//! The blocks of the great End ship (docs/end_ship_design.md, 7.1; R600,
//! R632): expected rows 5.
//!
//! Kinds: the `ShipLamp`, the `WingLoom`, the `WingMount`, the `Helm` and
//! the `WingGate`. All five are our own (APPROX, R600, R632): the owner
//! asked for the ship, its machine and its gate, and the design gives them
//! their names and values. They are made by generation alone, so none has
//! an item, a drop or a recipe, and no tool or blast breaks one. These rows
//! are catalog data only; the work of the loom and the lines of the helm
//! and of the wings are later work (R601), and the gate is moved by the
//! session (R632).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, PropertySpec, RenderLayer, StateFlags,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Hardness of the five blocks: they never break, as Bedrock (L1763).
const FIXED_HARDNESS: f32 = -1.0;

/// Blast resistance of the five blocks, copied from Bedrock (L1763).
const FIXED_RESISTANCE: f32 = 3600000.0;

/// Light of a lit Ship Lamp: the strongest light (APPROX, R600).
const LAMP_LIGHT: u8 = 15;

/// An unbreakable opaque cube without a drop or an item, as the warded
/// masonry of the stronghold (R528): no spawn floor, a redstone conductor.
const FIXED: BlockRow = BlockRow {
  hardness: FIXED_HARDNESS,
  resistance: FIXED_RESISTANCE,
  loot: BlockLoot::Nothing,
  flags: StateFlags::REDSTONE_CONDUCTOR,
  item_stack: None,
  ..BlockRow::SOLID
};

/// An unbreakable piece of furniture that is no full cube: light passes
/// it, and it conducts nothing.
const FITTING: BlockRow = BlockRow {
  properties: PropertySpec::HORIZONTAL_FACING,
  opacity: 0,
  flags: StateFlags::NONE,
  render_layer: RenderLayer::Cutout,
  ..FIXED
};

/// The blocks of the great End ship (R600, R632), one row per block.
pub(crate) const GREAT_SHIP: &[BlockRow] = &[
  // [7.1] Ship Lamp: dark it shows violet stone (`amethyst_block`), lit it
  // gives light 15. Only generation and the awakening switch it; it is no
  // redstone consumer. Only the `Lit` state, off by default.
  BlockRow {
    kind: BlockKind::ShipLamp,
    name: "ship_lamp",
    display_name: "Ship Lamp",
    properties: PropertySpec::LIT,
    light: LAMP_LIGHT,
    ..FIXED
  },
  // [7.1] Wing Loom: the machine that makes Elytras out of Chorus Fruit.
  // Its facing is the side toward the room, and it is `Lit` while it
  // works; it gives no light. Marked as having a block entity, which R601
  // makes at the first use, as the brewing stand's screen does.
  BlockRow {
    kind: BlockKind::WingLoom,
    name: "wing_loom",
    display_name: "Wing Loom",
    properties: PropertySpec::FURNACE,
    flags: StateFlags::REDSTONE_CONDUCTOR
      .union(StateFlags::HAS_BLOCK_ENTITY),
    ..FIXED
  },
  // [7.1] Wing Mount: a hook on the wall behind it. The great pair of
  // wings that hangs from it is drawn apart (design 7.8). It has no
  // collision, but an outline that a use or a hit can find.
  BlockRow {
    kind: BlockKind::WingMount,
    name: "wing_mount",
    display_name: "Wing Mount",
    model: BlockModel::WingMount,
    ..FITTING
  },
  // [7.1] Helm: the wheel of the bridge, whose facing is the side of the
  // one who steers. Steering is not built.
  BlockRow {
    kind: BlockKind::Helm,
    name: "helm",
    display_name: "Helm",
    model: BlockModel::Helm,
    ..FITTING
  },
  // Wing Gate (R632, APPROX): a cell of the gate between the deck and the
  // castle. It lets light through as every door does, so a gate that opens
  // changes no light, and its own glow is only a picture, as that of the
  // loom is.
  BlockRow {
    kind: BlockKind::WingGate,
    name: "wing_gate",
    display_name: "Wing Gate",
    model: BlockModel::WingGate,
    properties: PropertySpec::WING_GATE,
    ..FITTING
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
  use crate::{BlockStateId, Content, ItemKind, PropertyKey};

  #[test]
  fn r600_the_table_holds_the_five_kinds_of_the_ship_once() {
    let kinds: Vec<BlockKind> = GREAT_SHIP.iter().map(|r| r.kind).collect();
    assert_eq!(kinds, BlockKind::GREAT_SHIP.to_vec());
  }

  #[test]
  fn r600_no_block_of_the_ship_breaks_drops_or_has_an_item() {
    let content = Content::get();
    let bedrock = content.blocks.def(content.blocks.id(BlockKind::Bedrock));
    for kind in BlockKind::GREAT_SHIP {
      let def = content.blocks.def(content.blocks.id(kind));
      assert_eq!(def.hardness, bedrock.hardness, "{kind:?} hardness");
      assert_eq!(def.resistance, bedrock.resistance, "{kind:?} resistance");
      assert_eq!(def.loot, BlockLoot::Nothing, "{kind:?} drops nothing");
      let item = content.items.try_id(ItemKind::Block(kind));
      assert_eq!(item, None, "{kind:?} has no item");
    }
  }

  #[test]
  fn r600_a_ship_lamp_gives_light_15_only_while_lit_and_starts_dark() {
    let blocks = &Content::get().blocks;
    let dark = blocks.default_state(BlockKind::ShipLamp);
    assert_eq!(blocks.value(dark, PropertyKey::Lit), Some(0));
    assert_eq!(blocks.info(dark).emission, 0, "dark: no light");
    let lit = blocks.with_value(dark, PropertyKey::Lit, 1);
    assert_eq!(blocks.info(lit).emission, 15, "lit: light 15");
    for state in [dark, lit] {
      let info = blocks.info(state);
      assert_eq!(info.opacity, 15, "an opaque cube");
      assert!(info.flags.contains(StateFlags::FULL_CUBE));
    }
  }

  #[test]
  fn r600_a_wing_loom_is_a_cube_with_a_front_that_gives_no_light() {
    let blocks = &Content::get().blocks;
    let loom = blocks.default_state(BlockKind::WingLoom);
    assert!(blocks.value(loom, PropertyKey::HorizontalFacing).is_some());
    let busy = blocks.with_value(loom, PropertyKey::Lit, 1);
    let info = blocks.info(busy);
    assert_eq!(info.emission, 0, "its light is only a picture");
    assert!(info.flags.contains(StateFlags::FULL_CUBE));
    assert!(info.flags.contains(StateFlags::HAS_BLOCK_ENTITY));
  }

  #[test]
  fn r600_a_wing_mount_can_be_aimed_at_but_stops_nobody() {
    let blocks = &Content::get().blocks;
    let mount = blocks.default_state(BlockKind::WingMount);
    for side in 0..4 {
      let turned =
        blocks.with_value(mount, PropertyKey::HorizontalFacing, side);
      let info = blocks.info(turned);
      assert!(blocks.shape(info.collision).is_empty(), "side {side}");
      assert!(!blocks.shape(info.outline).is_empty(), "side {side}");
    }
  }

  #[test]
  fn r600_a_helm_stops_one_at_its_post_and_its_wheel_is_14_wide() {
    let blocks = &Content::get().blocks;
    let helm = blocks.default_state(BlockKind::Helm);
    let info = blocks.info(helm);
    let post = blocks.shape(info.collision);
    let all = blocks.shape(info.outline);
    assert_eq!(post.len(), 2, "foot and post");
    assert_eq!(all.len(), 10, "and four bars and four spokes");
    // The wheel of a helm that faces north lies across x.
    let lo = all.iter().map(|b| b.min.x).fold(1.0_f64, f64::min);
    let hi = all.iter().map(|b| b.max.x).fold(0.0_f64, f64::max);
    assert_eq!((lo, hi), (1.0 / 16.0, 15.0 / 16.0), "14 pixels across");
    assert!(!info.flags.contains(StateFlags::FULL_CUBE));
  }

  #[test]
  fn r632_a_gate_stops_everything_while_it_is_shut_and_nothing_when_open() {
    let blocks = &Content::get().blocks;
    let def = blocks.def(blocks.id(BlockKind::WingGate));
    assert_eq!(def.display_name, "Wing Gate");
    assert_eq!(def.state_count, 2 * 9 * 2 * 2);
    let gate = blocks.default_state(BlockKind::WingGate);
    let heart = blocks.value(gate, PropertyKey::GateCell);
    assert_eq!(heart, Some(4), "the middle cell");
    for open in 0..2 {
      for lit in 0..2 {
        let state = blocks.with_value(gate, PropertyKey::Open, open);
        let state = blocks.with_value(state, PropertyKey::Lit, lit);
        let info = blocks.info(state);
        assert_eq!(info.collision, info.outline, "what stops is seen");
        let shape = blocks.shape(info.collision);
        assert_eq!(shape.is_empty(), open == 1, "open {open}, lit {lit}");
        // A gate that moves or wakes changes no light.
        assert_eq!((info.opacity, info.emission), (0, 0));
      }
    }
  }

  #[test]
  fn r632_a_saved_gate_comes_back_in_the_state_it_had() {
    // A chunk keeps the text of a state, not its number.
    let blocks = &Content::get().blocks;
    let gate = blocks.default_state(BlockKind::WingGate);
    assert_eq!(
      blocks.describe(gate),
      "wing_gate[axis=x,cell=4,open=false,lit=false]"
    );
    let def = blocks.def(blocks.id(BlockKind::WingGate));
    for local in 0..def.state_count {
      let state = BlockStateId(def.first_state.0 + local);
      let text = blocks.describe(state);
      assert_eq!(blocks.parse_state(&text), Ok(state), "{text}");
    }
  }
}
