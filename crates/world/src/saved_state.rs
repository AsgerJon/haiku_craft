//! The text under which a chunk file keeps a block state (architecture
//! section 7).
//!
//! It is the state's own text (`BlockRegistry::describe`), but for a shulker
//! box. Until R681 a box had a facing that told nothing but which side a
//! click had set it against: its lid opened upward all the same. Those that
//! were saved then are to stand as they were seen, with their lids up,
//! whatever facing was written (the owner, 28 December 2026). So the way of
//! a lid has a word of its own in a file, `lid`, and a box that is written
//! with the old word `facing` reads as one that opens upward.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockRegistry, BlockStateId, PropertyKey, StateParseError,
};
use haiku_core::Direction;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The word for the way the lid of a shulker box opens, in a chunk file
/// (own value, R681).
const LID: &str = "lid";

/// How the properties of a shulker box begin in a file: the way of its lid
/// comes first, as in its schema (`PropertySpec::SHULKER_BOX`).
const LID_FIRST: &str = "[lid=";

/// How they begin in the text of the state.
const FACING_FIRST: &str = "[facing=";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The text that a chunk file keeps for `state`.
///
/// # Panics
///
/// When `state` is not registered, or the facing is not the first property
/// of a shulker box.
pub(crate) fn text_of(
  blocks: &BlockRegistry,
  state: BlockStateId,
) -> String {
  let text = blocks.describe(state);
  if !blocks.kind_of(state).is_shulker_box() {
    return text;
  }
  assert!(
    text.contains(FACING_FIRST),
    "the facing of {text} is not its first property (R681)"
  );
  text.replacen(FACING_FIRST, LID_FIRST, 1)
}

/// The state that `text` of a chunk file stands for. A shulker box without
/// the word `lid` was saved before R681 and opens upward.
///
/// # Errors
///
/// Those of `BlockRegistry::parse_state`, and `UnknownProperty` for any
/// other block with the word `lid`.
pub(crate) fn state_of(
  blocks: &BlockRegistry,
  text: &str,
) -> Result<BlockStateId, StateParseError> {
  let told = text.contains(LID_FIRST);
  let state = if told {
    blocks.parse_state(&text.replacen(LID_FIRST, FACING_FIRST, 1))?
  } else {
    blocks.parse_state(text)?
  };
  match (blocks.kind_of(state).is_shulker_box(), told) {
    (true, false) => {
      let up = Direction::Up.index() as u8;
      Ok(blocks.with_value(state, PropertyKey::Facing, up))
    }
    (false, true) => Err(StateParseError::UnknownProperty {
      block: blocks.def(blocks.block_of(state)).name,
      key: LID.to_string(),
    }),
    _ => Ok(state),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content, DyeColor};

  /// The plain shulker box and the sixteen dyed ones.
  fn boxes() -> Vec<BlockKind> {
    let mut all = vec![BlockKind::ShulkerBox];
    all.extend(DyeColor::ALL.map(BlockKind::DyedShulkerBox));
    all
  }

  #[test]
  fn r681_a_box_keeps_the_way_of_its_lid_in_a_file() {
    let blocks = &Content::get().blocks;
    for kind in boxes() {
      let shut = blocks.default_state(kind);
      for way in 0..6_u8 {
        let turned = blocks.with_value(shut, PropertyKey::Facing, way);
        for open in 0..2_u8 {
          let state = blocks.with_value(turned, PropertyKey::Open, open);
          let text = text_of(blocks, state);
          assert!(text.contains("[lid="), "{text}");
          assert_eq!(state_of(blocks, &text), Ok(state), "{text}");
        }
      }
    }
    let east = blocks.with_value(
      blocks.default_state(BlockKind::ShulkerBox),
      PropertyKey::Facing,
      Direction::East.index() as u8,
    );
    assert_eq!(text_of(blocks, east), "shulker_box[lid=east,open=false]");
  }

  #[test]
  fn r681_a_box_of_an_older_file_opens_upward_whatever_it_faced() {
    let blocks = &Content::get().blocks;
    let ways = ["down", "up", "north", "south", "west", "east"];
    for kind in boxes() {
      let up = blocks.default_state(kind);
      let name = blocks.def(blocks.id(kind)).name;
      for way in ways {
        let old = format!("{name}[facing={way},open=false]");
        assert_eq!(state_of(blocks, &old), Ok(up), "{old}");
      }
      assert_eq!(state_of(blocks, name), Ok(up), "without properties");
      let open = blocks.with_value(up, PropertyKey::Open, 1);
      let old = format!("{name}[facing=west,open=true]");
      assert_eq!(state_of(blocks, &old), Ok(open), "still open");
    }
  }

  #[test]
  fn r681_no_other_block_is_written_or_read_in_another_way() {
    let blocks = &Content::get().blocks;
    for def in blocks.defs().iter().filter(|d| !d.kind.is_shulker_box()) {
      let state = def.default_state;
      let text = text_of(blocks, state);
      assert_eq!(text, blocks.describe(state));
      assert_eq!(state_of(blocks, &text), Ok(state), "{text}");
    }
    let barrel = "barrel[facing=north,open=false]";
    let north = state_of(blocks, barrel).expect("a barrel of a file");
    let way = blocks.value(north, PropertyKey::Facing);
    assert_eq!(way, Some(2), "a barrel keeps its facing");
    let odd = state_of(blocks, "barrel[lid=north,open=false]");
    let unknown = StateParseError::UnknownProperty {
      block: "barrel",
      key: "lid".to_string(),
    };
    assert_eq!(odd, Err(unknown), "the word is that of a shulker box");
    let gone = state_of(blocks, "no_such_box[lid=north]");
    let name = "no_such_box".to_string();
    assert_eq!(gone, Err(StateParseError::UnknownBlock { name }));
  }
}
