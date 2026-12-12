//! Which part of its tile a face shows, for the models whose pictures are
//! not laid out like the faces of a cube (R556).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockModel, BlockStateId, PropertyKey, StateInfo,
};
use haiku_core::Direction;

use super::{CellBox, MeshBuilder, CANDLE_CAKE_TOP};
use crate::texture_id::{
  ROLE_BED_FIRST, ROLE_BOTTOM, ROLE_STAGE_FIRST, ROLE_TOP,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The whole tile.
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// The whole tile, seen from behind.
const MIRRORED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];

/// The sides of a lantern's body, its top, and the sides of its cap, in
/// the lantern's file, in sixteenths of the tile (read off the picture).
const LANTERN_BODY: [f32; 4] = [0.0, 2.0, 6.0, 9.0];
const LANTERN_TOP: [f32; 4] = [0.0, 9.0, 6.0, 15.0];
const LANTERN_CAP: [f32; 4] = [1.0, 0.0, 5.0, 2.0];

/// The width of the body of a lantern, in sixteenths (`block_shapes.rs`).
const LANTERN_BODY_WIDTH: f32 = 6.0 / 16.0;

/// The parts of the files that are sheets for a shaped model, as the sides
/// and the ends of its box, in sixteenths (read off the pictures). Those of
/// a rod, a chain and a lever's handle run along the box, whichever way it
/// lies.
const CANDLE: Sheet = ([0.0, 8.0, 2.0, 14.0], [0.0, 6.0, 2.0, 8.0]);
const GRINDSTONE: Sheet = ([0.0, 0.0, 12.0, 12.0], [0.0, 0.0, 8.0, 12.0]);
const CONDUIT: Sheet = ([2.0, 2.0, 14.0, 14.0], [2.0, 2.0, 14.0, 14.0]);
const BELL: Sheet = ([1.0, 0.0, 7.0, 7.0], [0.0, 0.0, 8.0, 8.0]);
const TURTLE_EGG: Sheet = ([1.0, 4.0, 5.0, 10.0], [0.0, 0.0, 4.0, 4.0]);
const SEA_PICKLE: Sheet = ([4.0, 5.0, 8.0, 11.0], [8.0, 1.0, 12.0, 5.0]);
const CAMPFIRE: Sheet = ([0.0, 0.0, 16.0, 4.0], [0.0, 8.0, 16.0, 16.0]);
const LIGHTNING_ROD: Sheet = ([0.0, 4.0, 2.0, 16.0], [0.0, 0.0, 4.0, 4.0]);
const END_ROD: Sheet = ([0.0, 0.0, 2.0, 15.0], [2.0, 2.0, 6.0, 6.0]);
const CHAIN: Sheet = ([0.0, 0.0, 3.0, 16.0], [0.0, 0.0, 3.0, 3.0]);
const HANDLE: Sheet = ([7.0, 6.0, 9.0, 16.0], [7.0, 6.0, 9.0, 8.0]);

/// The size of a cocoa pod at age 0 and what each age adds, as (width,
/// height), in sixteenths (`block_shapes.rs`). The pod's sides start at the
/// right edge of its file, 4 from the top, and its top at the corner.
const COCOA: (f32, f32) = (4.0, 5.0);
const COCOA_GROWTH: f32 = 2.0;
const COCOA_SIDE_TOP: f32 = 4.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The parts of a file that the sides and the ends of a box show.
type Sheet = ([f32; 4], [f32; 4]);

/// The part of its tile that a face shows, and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FacePicture {
  /// The part `[left, top, right, bottom]` of the tile, from 0 to 1, as
  /// seen from outside. A left edge right of the right one mirrors it.
  part: [f32; 4],
  /// The quarter turns of the picture, clockwise as seen from outside.
  turns: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FacePicture {
  /// The texture coordinates at the corner `p` of the face `face` of the
  /// box `b`.
  pub(super) fn uv(
    self,
    face: Direction,
    b: &CellBox,
    p: [f32; 3],
  ) -> [f32; 2] {
    let along = |axis: usize| {
      let size = b[1][axis] - b[0][axis];
      if size > 0.0 {
        (p[axis] - b[0][axis]) / size
      } else {
        0.0
      }
    };
    let (u, v) = match face {
      Direction::North => (1.0 - along(0), 1.0 - along(1)),
      Direction::South => (along(0), 1.0 - along(1)),
      Direction::West => (along(2), 1.0 - along(1)),
      Direction::East => (1.0 - along(2), 1.0 - along(1)),
      Direction::Up | Direction::Down => (along(0), along(2)),
    };
    let (u, v) = match self.turns % 4 {
      0 => (u, v),
      1 => (v, 1.0 - u),
      2 => (1.0 - u, 1.0 - v),
      _ => (1.0 - v, u),
    };
    let [left, top, right, bottom] = self.part;
    [left + (right - left) * u, top + (bottom - top) * v]
  }
}

/// The part of `sheet` that `face` shows, for a box that stands upright.
fn standing(sheet: Sheet, face: Direction) -> FacePicture {
  if matches!(face, Direction::Up | Direction::Down) {
    upright(sheet.1)
  } else {
    upright(sheet.0)
  }
}

/// The part of `sheet` that `face` shows, for a box `b` that runs along its
/// longest side: the ends across it, and the sides turned to run with it.
fn along(sheet: Sheet, face: Direction, b: &CellBox) -> FacePicture {
  let size = |axis: usize| b[1][axis] - b[0][axis];
  let long = (0..3)
    .max_by(|x, y| size(*x).total_cmp(&size(*y)))
    .expect("a box has three sides");
  let (dx, dy, _) = face.offset();
  let across = if dx != 0 {
    0
  } else if dy != 0 {
    1
  } else {
    2
  };
  if across == long {
    return upright(sheet.1);
  }
  // The picture runs down the face; on these faces the box runs across it.
  let sideways = long == 0 || (long == 2 && across == 0);
  FacePicture {
    turns: u8::from(sideways),
    ..upright(sheet.0)
  }
}

/// `part`, given in sixteenths of the tile, upright.
fn upright(part: [f32; 4]) -> FacePicture {
  FacePicture {
    part: part.map(|v| v / 16.0),
    turns: 0,
  }
}

impl MeshBuilder<'_> {
  /// The part of its tile that the face `face` of the box `b` of `state`
  /// shows, or None when the tile lies over the cell as on a cube.
  ///
  /// - A door's picture has its hinge at the left, so the side on which the
  ///   hinge is at the right shows it mirrored.
  /// - The top of a bed is turned to the way its head points.
  /// - A lantern, a cocoa pod and the models of the sheets above show the
  ///   parts of their file.
  pub(super) fn face_picture(
    &self,
    state: BlockStateId,
    info: StateInfo,
    face: Direction,
    b: &CellBox,
  ) -> Option<FacePicture> {
    let blocks = &self.content.blocks;
    let model = blocks.def(info.block).model;
    let sideways = !matches!(face, Direction::Up | Direction::Down);
    let width = b[1][0] - b[0][0];
    match model {
      BlockModel::Door if sideways => {
        let panel = if face.offset().0 != 0 {
          b[1][2] - b[0][2]
        } else {
          width
        };
        if panel < 1.0 {
          return None;
        }
        let hinge = self.hinge_side(state)?;
        let part = if left_of(face) == hinge {
          WHOLE
        } else {
          MIRRORED
        };
        Some(FacePicture { part, turns: 0 })
      }
      BlockModel::Bed if face == Direction::Up => Some(FacePicture {
        part: WHOLE,
        turns: blocks.value(state, PropertyKey::HorizontalFacing)?,
      }),
      BlockModel::Lantern => {
        let body = width == LANTERN_BODY_WIDTH;
        Some(upright(match (sideways, body) {
          (false, _) => LANTERN_TOP,
          (true, true) => LANTERN_BODY,
          (true, false) => LANTERN_CAP,
        }))
      }
      BlockModel::Cocoa => {
        let age = f32::from(blocks.value(state, PropertyKey::Age)?);
        let wide = COCOA.0 + COCOA_GROWTH * age;
        let high = COCOA.1 + COCOA_GROWTH * age;
        let top = COCOA_SIDE_TOP;
        Some(upright(if sideways {
          [16.0 - wide, top, 16.0, top + high]
        } else {
          [0.0, 0.0, wide, wide]
        }))
      }
      BlockModel::Cube => match blocks.def(info.block).kind {
        BlockKind::Grindstone => Some(standing(GRINDSTONE, face)),
        BlockKind::Conduit => Some(standing(CONDUIT, face)),
        _ => None,
      },
      BlockModel::Candle => Some(standing(CANDLE, face)),
      BlockModel::CandleCake if b[0][1] == CANDLE_CAKE_TOP => {
        Some(standing(CANDLE, face))
      }
      BlockModel::Bell => Some(standing(BELL, face)),
      BlockModel::TurtleEgg => Some(standing(TURTLE_EGG, face)),
      BlockModel::SeaPickle => Some(standing(SEA_PICKLE, face)),
      BlockModel::Campfire => Some(standing(CAMPFIRE, face)),
      BlockModel::Chain => Some(along(CHAIN, face, b)),
      BlockModel::Rod
        if blocks.def(info.block).kind == BlockKind::EndRod =>
      {
        Some(along(END_ROD, face, b))
      }
      BlockModel::Rod => Some(along(LIGHTNING_ROD, face, b)),
      BlockModel::Lever if !self.is_lever_plate(info, b) => {
        Some(along(HANDLE, face, b))
      }
      _ => None,
    }
  }

  /// The horizontal way from the middle of a door's panel to its hinge.
  /// Closed, the hinge is left or right of one who looks the way the door
  /// faces; open, it is on the side the door faces away from (`door_panel`
  /// of `block_shapes.rs`).
  fn hinge_side(&self, state: BlockStateId) -> Option<Direction> {
    let value = |key| self.content.blocks.value(state, key);
    let facing = value(PropertyKey::HorizontalFacing)?;
    let turn = if value(PropertyKey::Open)? == 1 {
      2
    } else if value(PropertyKey::Hinge)? == 0 {
      3
    } else {
      1
    };
    Some(Direction::HORIZONTAL[usize::from(facing + turn) % 4])
  }

  /// The tile role of a face of a block whose halves or stages have a
  /// picture each, or None for any other block: a door's panel, a bed, and
  /// a cocoa pod.
  pub(super) fn state_role(
    &self,
    state: BlockStateId,
    model: BlockModel,
    face: Direction,
  ) -> Option<usize> {
    let value = |key| self.content.blocks.value(state, key);
    match model {
      BlockModel::Door => {
        let upper = value(PropertyKey::DoubleBlockHalf)? == 1;
        Some(if upper { ROLE_TOP } else { ROLE_BOTTOM })
      }
      BlockModel::Bed => {
        let head = value(PropertyKey::BedPart)? == 1;
        let place = match face {
          Direction::Down => return Some(ROLE_BOTTOM),
          Direction::Up => usize::from(head),
          _ => {
            let facing = value(PropertyKey::HorizontalFacing)?;
            let at =
              Direction::HORIZONTAL.iter().position(|d| *d == face)?;
            // The side as that of a bed whose head points north.
            match ((at + 4 - usize::from(facing)) % 4, head) {
              (1, false) => 2,
              (3, false) => 3,
              (_, false) => 4,
              (1, true) => 5,
              (3, true) => 6,
              (_, true) => 7,
            }
          }
        };
        Some(ROLE_BED_FIRST + place)
      }
      BlockModel::Cocoa => {
        Some(ROLE_STAGE_FIRST + usize::from(value(PropertyKey::Age)?))
      }
      _ => None,
    }
  }
}

/// The way that is to the left of one who looks at the face `face` from
/// outside.
fn left_of(face: Direction) -> Direction {
  match face {
    Direction::North => Direction::East,
    Direction::South => Direction::West,
    Direction::West => Direction::North,
    _ => Direction::South,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  const UNIT: CellBox = [[0.0; 3], [1.0; 3]];

  #[test]
  fn r556_a_turned_picture_has_its_top_toward_the_turn() {
    // The middle of the picture's top edge is (0.5, 0).
    let ends = [
      (0, [0.5, 1.0, 0.0]),
      (1, [1.0, 1.0, 0.5]),
      (2, [0.5, 1.0, 1.0]),
      (3, [0.0, 1.0, 0.5]),
    ];
    for (turns, at) in ends {
      let picture = FacePicture { part: WHOLE, turns };
      let uv = picture.uv(Direction::Up, &UNIT, at);
      assert_eq!(uv, [0.5, 0.0], "{turns} turns");
    }
  }

  #[test]
  fn r556_a_part_is_stretched_over_its_box() {
    let b: CellBox = [[0.25, 0.0, 0.25], [0.75, 0.5, 0.75]];
    let picture = upright([0.0, 4.0, 8.0, 12.0]);
    let uv = |p| picture.uv(Direction::South, &b, p);
    assert_eq!(uv([0.25, 0.5, 0.75]), [0.0, 0.25]);
    assert_eq!(uv([0.75, 0.0, 0.75]), [0.5, 0.75]);
  }

  #[test]
  fn r556_a_rod_shows_its_picture_along_itself() {
    // A rod along x: its picture's top is at its high x on every side.
    let lying: CellBox = [[0.0, 0.4, 0.4], [1.0, 0.6, 0.6]];
    for face in [Direction::South, Direction::Up] {
      let picture = along(LIGHTNING_ROD, face, &lying);
      let uv = |x: f32| picture.uv(face, &lying, [x, 0.6, 0.6])[1];
      assert_eq!((uv(0.0), uv(1.0)), (1.0, 0.25), "{face:?}");
    }
    let end = along(LIGHTNING_ROD, Direction::East, &lying);
    assert_eq!(end, upright(LIGHTNING_ROD.1));
  }
}
