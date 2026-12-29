//! The gate before a challenge room (docs/challenge_gates_design.md, 8;
//! R695): expected rows 1.
//!
//! Kinds: the `TallyGate`, one block for all five gates and all twelve cells
//! of each. It is our own (APPROX, R695): the owner asked for gates before
//! the arenas of a stronghold that show the number of their level. Only the
//! game sets it, so it has no item, no drop and no recipe, and no tool or
//! blast breaks it. This row is catalog data only: the session opens and
//! shuts the gates (R697), and the renderer draws them apart from the mesh
//! (R696).
//!
//! It stands in a table of its own, the last one, so that no earlier state
//! has another number for it.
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

/// Hardness of the gate: it never breaks, as Bedrock (L1763).
const FIXED_HARDNESS: f32 = -1.0;

/// Blast resistance of the gate, copied from Bedrock (L1763).
const FIXED_RESISTANCE: f32 = 3600000.0;

/// The gates before the challenge rooms (R695), one row for all of them.
pub(crate) const TALLY_GATES: &[BlockRow] = &[
  // Tally Gate (R695, APPROX): a cell of such a gate. It lets light through
  // in every state and gives none, so a gate that opens or turns red changes
  // no light. Nothing spawns on it, and it conducts nothing.
  BlockRow {
    kind: BlockKind::TallyGate,
    name: "tally_gate",
    display_name: "Tally Gate",
    hardness: FIXED_HARDNESS,
    resistance: FIXED_RESISTANCE,
    loot: BlockLoot::Nothing,
    model: BlockModel::TallyGate,
    properties: PropertySpec::TALLY_GATE,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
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
  use crate::{BlockDef, BlockStateId, Content, ItemKind, PropertyKey};

  /// The gate in the catalog.
  fn gate() -> &'static BlockDef {
    let blocks = &Content::get().blocks;
    blocks.def(blocks.id(BlockKind::TallyGate))
  }

  /// Every state of the gate.
  fn states() -> impl Iterator<Item = BlockStateId> {
    let def = gate();
    (0..def.state_count)
      .map(move |n| BlockStateId(def.first_state.0 + n))
  }

  #[test]
  fn r695_the_gate_has_480_states_and_all_earlier_ones_keep_their_numbers() {
    let blocks = &Content::get().blocks;
    let def = gate();
    assert_eq!(def.display_name, "Tally Gate");
    assert_eq!(def.state_count, 4 * 12 * 5 * 2);
    let end = usize::from(def.first_state.0) + usize::from(def.state_count);
    assert_eq!(end, blocks.state_count(), "nothing comes after it");
    let id = blocks.id(BlockKind::TallyGate);
    assert_eq!(id.index() + 1, blocks.len(), "the last block of all");
  }

  #[test]
  fn r695_no_tool_and_no_blast_breaks_a_gate_and_no_piston_moves_it() {
    let content = Content::get();
    let bedrock = content.blocks.def(content.blocks.id(BlockKind::Bedrock));
    let def = gate();
    assert_eq!(def.hardness, bedrock.hardness);
    assert_eq!(def.resistance, bedrock.resistance);
    assert_eq!(def.loot, BlockLoot::Nothing);
    let item = ItemKind::Block(BlockKind::TallyGate);
    assert_eq!(content.items.try_id(item), None, "it has no item");
    assert!(BlockKind::TallyGate.is_stronghold_unbreakable());
    assert!(BlockKind::TallyGate.is_piston_immovable());
  }

  #[test]
  fn r695_a_shut_gate_stops_all_and_an_open_one_nothing_and_light_passes() {
    let blocks = &Content::get().blocks;
    let mut open = 0;
    for state in states() {
      let info = blocks.info(state);
      let text = blocks.describe(state);
      assert_eq!(info.collision, info.outline, "{text}: what stops is met");
      let is_open = blocks.value(state, PropertyKey::Open) == Some(1);
      let shape = blocks.shape(info.collision);
      assert_eq!(shape.is_empty(), is_open, "{text}");
      open += usize::from(is_open);
      // A gate that opens or turns red changes no light, and no creature
      // comes to be on it.
      assert_eq!((info.opacity, info.emission), (0, 0), "{text}");
      let stands = StateFlags::FULL_CUBE.union(StateFlags::SOLID);
      assert!(!info.flags.intersects(stands), "{text}");
    }
    assert_eq!(open, 240);
  }

  #[test]
  fn r695_a_saved_gate_comes_back_in_the_state_it_had() {
    // A chunk keeps the text of a state, not its number.
    let blocks = &Content::get().blocks;
    let rest = blocks.default_state(BlockKind::TallyGate);
    assert_eq!(
      blocks.describe(rest),
      "tally_gate[facing=north,cell=7,marks=1,open=false]"
    );
    for state in states() {
      let text = blocks.describe(state);
      assert_eq!(blocks.parse_state(&text), Ok(state), "{text}");
    }
  }
}
