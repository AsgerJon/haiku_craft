//! TextureId: index of one 16 by 16 tile in the texture atlas (Spec 13.2.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockId;
use haiku_core::{Axis, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tile role of a side face (structural, R123).
pub const ROLE_SIDE: usize = 0;

/// Tile role of a top face, or of the positive end of a column (R123).
pub const ROLE_TOP: usize = 1;

/// Tile role of a bottom face, or of the negative end of a column (R123).
pub const ROLE_BOTTOM: usize = 2;

/// Tiles per block, one for each face role (structural, R123).
pub const ROLES_PER_BLOCK: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One tile of the texture atlas, by its index.
///
/// The index is `block.index() * ROLES_PER_BLOCK + role`, so every block
/// owns one tile per face role (architecture section 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureId(u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TextureId {
  /// The tile of `block` seen on a face pointing `face`.
  ///
  /// `column` is the axis of a log-like block (`BlockModel::Column`).
  /// Its faces across that axis show the rings of the ends, and the
  /// other four faces show the bark. Other blocks pass `None`.
  ///
  /// # Panics
  ///
  /// When the atlas index does not fit in `u16`.
  pub fn for_face(
    block: BlockId,
    face: Direction,
    column: Option<Axis>,
  ) -> TextureId {
    let role = face_role(face, column);
    TextureId::from_index(block.index() * ROLES_PER_BLOCK + role)
  }

  /// The tile at atlas index `index`.
  ///
  /// # Panics
  ///
  /// When `index` does not fit in `u16`.
  pub fn from_index(index: usize) -> TextureId {
    let v = u16::try_from(index).expect("texture index fits in u16");
    TextureId(v)
  }

  /// The position of this tile in the atlas tile list.
  pub fn index(self) -> usize {
    usize::from(self.0)
  }
}

/// Whether `face` points towards the positive end of its axis.
fn is_positive(face: Direction) -> bool {
  let (dx, dy, dz) = face.offset();
  dx + dy + dz > 0
}

/// The tile role of `face`, given the axis of a column block if any.
fn face_role(face: Direction, column: Option<Axis>) -> usize {
  match column {
    Some(axis) => {
      if face.axis() != axis {
        ROLE_SIDE
      } else if is_positive(face) {
        ROLE_TOP
      } else {
        ROLE_BOTTOM
      }
    }
    None => match face {
      Direction::Up => ROLE_TOP,
      Direction::Down => ROLE_BOTTOM,
      Direction::North
      | Direction::South
      | Direction::West
      | Direction::East => ROLE_SIDE,
    },
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn tile_index_is_block_times_roles_plus_role() {
    let block = BlockId(7);
    let up = TextureId::for_face(block, Direction::Up, None);
    let side = TextureId::for_face(block, Direction::North, None);
    let down = TextureId::for_face(block, Direction::Down, None);
    assert_eq!(up.index(), 7 * ROLES_PER_BLOCK + ROLE_TOP);
    assert_eq!(side.index(), 7 * ROLES_PER_BLOCK + ROLE_SIDE);
    assert_eq!(down.index(), 7 * ROLES_PER_BLOCK + ROLE_BOTTOM);
  }

  #[test]
  fn column_ends_show_rings_and_sides_show_bark() {
    let block = BlockId(2);
    let end = TextureId::for_face(block, Direction::Up, Some(Axis::Y));
    let bark = TextureId::for_face(block, Direction::East, Some(Axis::Y));
    let x_end = TextureId::for_face(block, Direction::West, Some(Axis::X));
    assert_eq!(end.index(), 2 * ROLES_PER_BLOCK + ROLE_TOP);
    assert_eq!(bark.index(), 2 * ROLES_PER_BLOCK + ROLE_SIDE);
    assert_eq!(x_end.index(), 2 * ROLES_PER_BLOCK + ROLE_BOTTOM);
  }

  #[test]
  fn from_index_round_trips() {
    let id = TextureId::from_index(513);
    assert_eq!(id.index(), 513);
  }
}
