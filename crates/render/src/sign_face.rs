//! SignFace: the text of a sign drawn on the front face of its board
//! (Spec 12.6.2, L5638 to L5640; R439). The text is flat-coloured
//! quads, one per run of lit cells of the built-in bitmap font, put in
//! the world batch each frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockModel, BlockStateId, Content, PropertyKey};
use haiku_core::{Aabb, BlockPos, Direction, Rgb, Vec3, GLYPH_ADVANCE};
use haiku_items::{BlockEntity, SignSide, SIGN_LINES, SIGN_LINE_UNITS};

use crate::bitmap_font::{BitmapFont, GLYPH_COLUMNS, GLYPH_ROWS};
use crate::flat_batch::FlatBatch;
use crate::scene::Scene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Height of one sign line in units, 10 (Spec 12.6.2, L5640).
const LINE_HEIGHT: i32 = 10;

/// Height of the four lines together, in units (Spec 12.6.2, L5638).
const TEXT_HEIGHT: i32 = LINE_HEIGHT * SIGN_LINES as i32;

/// Units per block along a face. A board is 16 sixteenths wide, so the
/// 90 units of a line span one block (APPROX, R439: L5639 gives the
/// width in units and no scale for the board).
const UNITS_PER_BLOCK: f64 = SIGN_LINE_UNITS as f64;

/// How far the text stands off the board's face, in blocks, 0.004
/// (APPROX, R439: keeps the text from sharing the board's depth).
const FACE_LIFT: f64 = 0.004;

/// The colour of sign text, black (APPROX, R439: L5638 to L5640 name no
/// colour; dyes change it, L5728, and that is not built here).
const TEXT_COLOUR: u32 = 0x00_00_00;

/// The front of a standing sign for each quarter turn of its rotation,
/// from the rotation divided by 4 (APPROX, R439: the spec names no front).
/// Rotations 0 to 3 face south, 4 to 7 west, 8 to 11 north, 12 to 15 east.
const STANDING_FRONTS: [Direction; 4] = [
  Direction::South,
  Direction::West,
  Direction::North,
  Direction::East,
];

/// The front of a ceiling hanging sign, which has no rotation (APPROX,
/// R439: the spec names no front).
const HANGING_FRONT: Direction = Direction::South;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A run of lit cells on one row of a sign line, in units from the left
/// edge of the line (R439).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
  /// The column of the first lit cell.
  pub(crate) x: i32,
  /// The row of the cells, from 0 at the top of the line.
  pub(crate) row: i32,
  /// The number of lit cells in the run.
  pub(crate) len: i32,
}

/// The front face of a sign board in world space (R439).
///
/// The face is the board's side towards `normal`, lifted by `FACE_LIFT`.
/// Text reads from left to right for a reader who faces the face, with
/// the top of the text up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SignFace {
  /// The centre of the face, in world blocks.
  centre: Vec3,
  /// The horizontal unit vector the face looks along.
  normal: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SignFace {
  /// The front face of `board`, which sits at `origin` in its block, and
  /// looks towards the horizontal direction `front`.
  pub(crate) fn new(
    board: Aabb,
    origin: Vec3,
    front: Direction,
  ) -> SignFace {
    let normal = direction_vec(front);
    let size = board.max - board.min;
    let half_depth = size.dot(normal).abs() / 2.0;
    let lift = half_depth + FACE_LIFT;
    let centre = origin + board.center() + normal * lift;
    SignFace { centre, normal }
  }

  /// The direction the text runs in: to the right of a reader at the face.
  pub(crate) fn right(&self) -> Vec3 {
    Vec3::new(self.normal.z, 0.0, -self.normal.x)
  }

  /// The world point at column `x` and row `y` of the text, in units.
  ///
  /// Column 0 is the left edge of the board and row 0 is the top of the
  /// first line. The text is centred on the face.
  fn point(&self, x: i32, y: i32) -> Vec3 {
    let across = f64::from(x) / UNITS_PER_BLOCK - 0.5;
    let top = f64::from(TEXT_HEIGHT) / 2.0;
    let up = (top - f64::from(y)) / UNITS_PER_BLOCK;
    self.centre + self.right() * across + Vec3::new(0.0, up, 0.0)
  }
}

/// The horizontal direction `d` as a unit vector.
fn direction_vec(d: Direction) -> Vec3 {
  let (x, y, z) = d.offset();
  Vec3::new(f64::from(x), f64::from(y), f64::from(z))
}

/// The front of a standing sign with `rotation`, 0 to 15 (APPROX, R439).
pub(crate) fn standing_front(rotation: u8) -> Direction {
  STANDING_FRONTS[usize::from(rotation / 4)]
}

/// The direction a sign of `model` in `state` faces, or None when `model`
/// is not a sign (R439).
fn front_direction(
  content: &Content,
  state: BlockStateId,
  model: BlockModel,
) -> Option<Direction> {
  match model {
    BlockModel::StandingSign => {
      let rotation = content
        .blocks
        .value(state, PropertyKey::Rotation)
        .expect("a standing sign declares its rotation");
      Some(standing_front(rotation))
    }
    BlockModel::WallSign | BlockModel::WallHangingSign => {
      let facing = content
        .blocks
        .value(state, PropertyKey::HorizontalFacing)
        .expect("a wall sign declares its facing");
      Some(Direction::HORIZONTAL[usize::from(facing)])
    }
    BlockModel::HangingSign => Some(HANGING_FRONT),
    _ => None,
  }
}

/// The runs of lit cells of one sign line, in units (R439).
///
/// The glyph at character `i` starts at column `i * GLYPH_ADVANCE`. A
/// glyph, or a column of one, that starts at or past `SIGN_LINE_UNITS` is
/// cut off, so a long line shows only the part that fits (L5639).
pub(crate) fn line_runs(line: &str) -> Vec<Run> {
  let width = SIGN_LINE_UNITS as usize;
  let mut lit = [[false; SIGN_LINE_UNITS as usize]; GLYPH_ROWS];
  for (index, ch) in line.chars().enumerate() {
    let start = index as i32 * GLYPH_ADVANCE;
    if start >= SIGN_LINE_UNITS {
      break;
    }
    for (row, cells) in lit.iter_mut().enumerate() {
      for col in 0..GLYPH_COLUMNS {
        let x = start + col as i32;
        if x < SIGN_LINE_UNITS && BitmapFont::is_set(ch, col, row) {
          cells[x as usize] = true;
        }
      }
    }
  }
  let mut runs = Vec::new();
  for (row, cells) in lit.iter().enumerate() {
    let mut x = 0;
    while x < width {
      if !cells[x] {
        x += 1;
        continue;
      }
      let first = x;
      while x < width && cells[x] {
        x += 1;
      }
      runs.push(Run {
        x: first as i32,
        row: row as i32,
        len: (x - first) as i32,
      });
    }
  }
  runs
}

/// Records the four lines of text on `face` into `batch` (R439).
///
/// Each run of lit cells becomes two triangles in `TEXT_COLOUR`. An empty
/// line records nothing.
pub(crate) fn push_text(
  batch: &mut FlatBatch,
  face: &SignFace,
  lines: &[String; SIGN_LINES],
) {
  let colour = Rgb::from_hex(TEXT_COLOUR);
  for (index, line) in lines.iter().enumerate() {
    let top = index as i32 * LINE_HEIGHT;
    for run in line_runs(line) {
      let upper = top + run.row;
      let lower = upper + 1;
      let x0 = run.x;
      let x1 = run.x + run.len;
      let tl = face.point(x0, upper);
      let tr = face.point(x1, upper);
      let bl = face.point(x0, lower);
      let br = face.point(x1, lower);
      batch.push_triangle([tl, bl, tr], colour);
      batch.push_triangle([tr, bl, br], colour);
    }
  }
}

/// Records the text on the front face of the sign at `pos` into `batch`
/// (R439). Nothing is recorded where no sign stands, or where the sign
/// has no block entity, so an empty sign draws no text.
///
/// The text is drawn every frame and not cached: it lives in the block
/// entity, which changes without a new section mesh, so a cache would
/// need its own invalidation.
pub(crate) fn push_sign_text(
  batch: &mut FlatBatch,
  scene: &Scene<'_>,
  pos: BlockPos,
) {
  let world = scene.world;
  let content = world.content();
  let Some(state) = world.block(pos) else {
    return;
  };
  let info = content.blocks.info(state);
  let model = content.blocks.def(info.block).model;
  let Some(front) = front_direction(content, state, model) else {
    return;
  };
  let Some(BlockEntity::Sign(text)) = scene.block_entities.get(pos) else {
    return;
  };
  let Some(board) = content.blocks.shape(info.outline).last() else {
    return;
  };
  let origin =
    Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let face = SignFace::new(*board, origin, front);
  push_text(batch, &face, text.lines(SignSide::Front));
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, RockKind, WoodType};

  /// The board of the default sign of `kind`, from the catalog.
  fn board(kind: BlockKind) -> Aabb {
    let content = Content::get();
    let state = content.blocks.default_state(kind);
    let outline = content.blocks.info(state).outline;
    *content
      .blocks
      .shape(outline)
      .last()
      .expect("a sign has a board")
  }

  /// The face of the oak standing sign, looking `front`.
  fn oak_face(front: Direction) -> SignFace {
    let origin = Vec3::new(0.0, 0.0, 0.0);
    SignFace::new(board(BlockKind::WoodSign(WoodType::Oak)), origin, front)
  }

  /// Four empty lines.
  fn blank() -> [String; SIGN_LINES] {
    std::array::from_fn(|_| String::new())
  }

  #[test]
  fn r439_a_sign_with_text_draws_text_on_its_front_face() {
    let mut lines = blank();
    lines[0] = "Spawn".to_string();
    let mut batch = FlatBatch::new();
    push_text(&mut batch, &oak_face(Direction::South), &lines);
    assert!(!batch.triangles().is_empty(), "the text draws");
    // The south face of the board is at z = 9 / 16 (L1667 layout), and
    // the text stands FACE_LIFT in front of it.
    let front = 9.0 / 16.0 + FACE_LIFT;
    for tri in batch.triangles() {
      for c in tri.corners {
        assert!((c.z - front).abs() < 1e-9, "{c:?} is off the front");
        assert!((0.0..=1.0).contains(&c.x), "{c:?} leaves the board");
        assert!((0.5..=1.0).contains(&c.y), "{c:?} leaves the board");
      }
    }
  }

  #[test]
  fn r439_an_empty_sign_draws_no_text() {
    let mut batch = FlatBatch::new();
    push_text(&mut batch, &oak_face(Direction::South), &blank());
    assert!(batch.triangles().is_empty(), "no text, no quads");
    assert!(line_runs("").is_empty());
    assert!(line_runs("   ").is_empty(), "spaces are dark");
  }

  #[test]
  fn r439_a_long_line_is_cut_to_90_units() {
    let long = "W".repeat(20);
    let runs = line_runs(&long);
    assert!(!runs.is_empty());
    assert!(
      runs.iter().all(|r| r.x + r.len <= SIGN_LINE_UNITS),
      "no cell past 90 units"
    );
    assert_eq!(runs, line_runs(&"W".repeat(15)), "15 glyphs fit");
  }

  #[test]
  fn r439_text_reads_from_left_to_right_for_a_reader_at_the_face() {
    let south = oak_face(Direction::South);
    assert_eq!(south.right(), Vec3::new(1.0, 0.0, 0.0));
    let north = oak_face(Direction::North);
    assert_eq!(north.right(), Vec3::new(-1.0, 0.0, 0.0));
  }

  #[test]
  fn r439_a_standing_sign_faces_the_quarter_its_rotation_names() {
    assert_eq!(standing_front(0), Direction::South);
    assert_eq!(standing_front(3), Direction::South);
    assert_eq!(standing_front(4), Direction::West);
    assert_eq!(standing_front(8), Direction::North);
    assert_eq!(standing_front(15), Direction::East);
  }

  #[test]
  fn r439_a_wall_sign_faces_its_facing_and_a_hanging_sign_south() {
    let content = Content::get();
    let oak = WoodType::Oak;
    let wall = content.blocks.default_state(BlockKind::WoodWallSign(oak));
    let wall_front = front_direction(content, wall, BlockModel::WallSign);
    assert_eq!(wall_front, Some(Direction::North), "default facing");
    let hang = BlockKind::WoodHangingSign(oak);
    let hanging = content.blocks.default_state(hang);
    let model = BlockModel::HangingSign;
    let front = front_direction(content, hanging, model);
    assert_eq!(front, Some(HANGING_FRONT));
    let stone = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(stone);
    assert_eq!(front_direction(content, stone, BlockModel::Cube), None);
  }
}
