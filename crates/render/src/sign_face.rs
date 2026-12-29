//! SignFace: the text of a sign drawn on the faces of its board (Spec
//! 12.6.2, L5638 to L5640; R439). The text is flat-coloured
//! quads, one per run of lit cells of the built-in bitmap font, put in
//! the world batch each frame.
//!
//! Both sides are drawn, but for the one that a wall hides, and each stands
//! where `sign_side` of the player crate has him write it (R668). Until then
//! the front alone was drawn, and for a standing or ceiling sign on the far
//! side, so that he never saw what he had written on one.
//!
//! The flat batch takes no light. So a dyed text is darkened here by the
//! light at its sign, and one that glows (R668) is not: its letters are as
//! bright as their colour can be, with a dark line of the same colour round
//! them. Until R686 the letters were dark and the line was bright, and from
//! a few blocks away nothing of the letters was left.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockModel, BlockStateId, Content, DyeColor, PropertyKey,
};
use haiku_core::{Aabb, BlockPos, Direction, Rgb, Vec3, GLYPH_ADVANCE};
use haiku_items::{BlockEntity, SignSide, SIGN_LINES, SIGN_LINE_UNITS};
use haiku_world::World;

use crate::bitmap_font::{BitmapFont, GLYPH_COLUMNS, GLYPH_ROWS};
use crate::flat_batch::FlatBatch;
use crate::scene::Scene;
use crate::textured_items::light_at;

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

/// The colour of a text that no dye was used on, black (APPROX, R439: L5638
/// to L5640 name no colour).
const TEXT_COLOUR: Rgb = Rgb::from_hex(0x00_00_00);

/// The letters of a black text that glows: a warm white, since black gives
/// no light (APPROX, R668, R686).
const GLOW_COLOUR: Rgb = Rgb::from_hex(0xFF_F1_C8);

/// The share of white in the letters of a dyed text that glows (APPROX,
/// R686).
const GLOW_WHITE: f32 = 0.15;

/// The brightness of the line round such letters, as a share of theirs
/// (APPROX, R686).
const OUTLINE_SHARE: f32 = 0.26;

/// The brightness of a dyed text in the dark, as a share of its colour in
/// full light (APPROX, R686).
const DARKEST: f32 = 0.2;

/// The highest light level (Spec 1.6).
const FULL_LIGHT: f32 = 15.0;

/// The rows of a line with its outline: one more above and one below.
const OUTLINE_ROWS: usize = GLYPH_ROWS + 2;

/// The front of a standing sign for each quarter turn of its rotation,
/// from the rotation divided by 4, as the player crate has it: step 0 faces
/// north and the steps turn clockwise (R374, R424, R668). The board turns by
/// quarters too, so rotations 0 to 3 face north, 4 to 7 east, 8 to 11 south
/// and 12 to 15 west.
const STANDING_FRONTS: [Direction; 4] = [
  Direction::North,
  Direction::East,
  Direction::South,
  Direction::West,
];

/// The front of a ceiling hanging sign, which has no rotation, as the player
/// crate has it (APPROX, R424, R668).
const HANGING_FRONT: Direction = Direction::North;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A run of lit cells on one row of a sign line, in units from the left
/// edge of the line (R439).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Run {
  /// The column of the first lit cell.
  pub(crate) x: i32,
  /// The row of the cells, from 0 at the top of the line; -1 and 7 are the
  /// rows of the outline above and below it (R668).
  pub(crate) row: i32,
  /// The number of lit cells in the run.
  pub(crate) len: i32,
}

/// One row of cells across a board, lit or not.
type Row = [bool; SIGN_LINE_UNITS as usize];

/// One face of a sign board in world space (R439).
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
  /// The face of `board`, which sits at `origin` in its block, that looks
  /// towards the horizontal direction `front`.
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

/// The front of a standing sign with `rotation`, 0 to 15 (R668).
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

/// Whether the back of a sign of `model` can be seen: a wall hides that of
/// the forms that hang on one (R668).
fn shows_back(model: BlockModel) -> bool {
  matches!(model, BlockModel::StandingSign | BlockModel::HangingSign)
}

/// The lit cells of one sign line, in units (R439).
///
/// The glyph at character `i` starts at column `i * GLYPH_ADVANCE`. A
/// glyph, or a column of one, that starts at or past `SIGN_LINE_UNITS` is
/// cut off, so a long line shows only the part that fits (L5639).
fn lit_cells(line: &str) -> [Row; GLYPH_ROWS] {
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
  lit
}

/// The cells round the letters of one sign line: every dark cell that
/// touches a lit one, at a corner too, from the row above the line to the
/// row below it (R668). None lies beside the board, so the outline of a
/// letter at its edge is open there.
fn outline_cells(line: &str) -> [Row; OUTLINE_ROWS] {
  let lit = lit_cells(line);
  let width = SIGN_LINE_UNITS as usize;
  // The cell `x` of the row `y` of the outline, whose row 1 is the first of
  // the letters.
  let is_lit = |x: usize, y: usize| {
    (1..=GLYPH_ROWS).contains(&y) && x < width && lit[y - 1][x]
  };
  std::array::from_fn(|y| {
    std::array::from_fn(|x| {
      let rows = y.saturating_sub(1)..=y + 1;
      let near = rows
        .flat_map(|v| (x.saturating_sub(1)..=x + 1).map(move |u| (u, v)))
        .any(|(u, v)| is_lit(u, v));
      near && !is_lit(x, y)
    })
  })
}

/// The runs of lit cells of one sign line, in units (R439).
pub(crate) fn line_runs(line: &str) -> Vec<Run> {
  runs_of(&lit_cells(line), 0)
}

/// The runs of the outline of one sign line, in units (R668).
pub(crate) fn outline_runs(line: &str) -> Vec<Run> {
  runs_of(&outline_cells(line), -1)
}

/// The runs of the lit cells of `rows`, of which the first is the row
/// `first` of its line.
fn runs_of(rows: &[Row], first: i32) -> Vec<Run> {
  let width = SIGN_LINE_UNITS as usize;
  let mut runs = Vec::new();
  for (row, cells) in rows.iter().enumerate() {
    let mut x = 0;
    while x < width {
      if !cells[x] {
        x += 1;
        continue;
      }
      let start = x;
      while x < width && cells[x] {
        x += 1;
      }
      runs.push(Run {
        x: start as i32,
        row: first + row as i32,
        len: (x - start) as i32,
      });
    }
  }
  runs
}

/// The colour of the letters of a text in the colour `dye`, and that of the
/// line round them when it `glows` (R668, R686). `light` is the share of the
/// full light at the sign, from 0 to 1, which a text that glows does not
/// need.
fn inks(dye: DyeColor, glows: bool, light: f32) -> (Rgb, Option<Rgb>) {
  let black = dye == DyeColor::Black;
  let colour = dye.diffuse();
  if !glows {
    let lit = DARKEST + (1.0 - DARKEST) * light;
    let text = if black { TEXT_COLOUR } else { colour.scale(lit) };
    return (text, None);
  }
  let bright = if black {
    GLOW_COLOUR
  } else {
    let most = colour.r.max(colour.g).max(colour.b);
    let full = colour.scale(f32::from(u8::MAX) / f32::from(most));
    full.lerp(Rgb::from_hex(0xFF_FF_FF), GLOW_WHITE)
  };
  (bright, Some(bright.scale(OUTLINE_SHARE)))
}

/// The light at `pos` as a share of the full one, by lamps or by the sky at
/// this hour (R686).
fn light_share(world: &World, pos: BlockPos) -> f32 {
  let (block, sky) = light_at(world, pos);
  let day = sky - f32::from(world.sky_darkening());
  block.max(day).clamp(0.0, FULL_LIGHT) / FULL_LIGHT
}

/// Records the four lines of text on `face` into `batch` (R439), in the
/// colours that `inks` gives.
///
/// Each run of lit cells becomes two triangles, and so does each of the
/// outline. No cell is in both, so neither lies over the other. An empty
/// line records nothing.
pub(crate) fn push_text(
  batch: &mut FlatBatch,
  face: &SignFace,
  lines: &[String; SIGN_LINES],
  (letters, outline): (Rgb, Option<Rgb>),
) {
  for (index, line) in lines.iter().enumerate() {
    let top = index as i32 * LINE_HEIGHT;
    push_runs(batch, face, top, &line_runs(line), letters);
    if let Some(colour) = outline {
      push_runs(batch, face, top, &outline_runs(line), colour);
    }
  }
}

/// Records `runs` of a line that begins at the row `top` of `face`, two
/// triangles of `colour` for each.
fn push_runs(
  batch: &mut FlatBatch,
  face: &SignFace,
  top: i32,
  runs: &[Run],
  colour: Rgb,
) {
  for run in runs {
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

/// Records the text on the faces of the sign at `pos` into `batch` (R439,
/// R668). Nothing is recorded where no sign stands, or where the sign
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
  let light = light_share(world, pos);
  let back = shows_back(model).then(|| (SignSide::Back, front.opposite()));
  for (side, towards) in [(SignSide::Front, front)].into_iter().chain(back) {
    let face = SignFace::new(*board, origin, towards);
    let colours = inks(text.dye(side), text.glows(side), light);
    push_text(batch, &face, text.lines(side), colours);
  }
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
    let ink = (TEXT_COLOUR, None);
    push_text(&mut batch, &oak_face(Direction::South), &lines, ink);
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
    let ink = (GLOW_COLOUR, Some(TEXT_COLOUR));
    push_text(&mut batch, &oak_face(Direction::South), &blank(), ink);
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
  fn r668_a_standing_sign_faces_the_quarter_its_rotation_names() {
    // R374: step 0 is north, and the steps turn clockwise. Until R668 the
    // text stood on the other side of the board.
    assert_eq!(standing_front(0), Direction::North);
    assert_eq!(standing_front(3), Direction::North);
    assert_eq!(standing_front(4), Direction::East);
    assert_eq!(standing_front(8), Direction::South);
    assert_eq!(standing_front(15), Direction::West);
  }

  #[test]
  fn r668_a_wall_hides_the_back_of_a_sign_that_hangs_on_it() {
    assert!(shows_back(BlockModel::StandingSign));
    assert!(shows_back(BlockModel::HangingSign));
    assert!(!shows_back(BlockModel::WallSign));
    assert!(!shows_back(BlockModel::WallHangingSign));
  }

  #[test]
  fn r668_the_outline_goes_round_the_letters_and_covers_none() {
    let line = "Spawn";
    let cells = |runs: Vec<Run>| -> std::collections::HashSet<(i32, i32)> {
      runs
        .iter()
        .flat_map(|r| (r.x..r.x + r.len).map(move |x| (x, r.row)))
        .collect()
    };
    let text = cells(line_runs(line));
    let outline = cells(outline_runs(line));
    assert!(text.is_disjoint(&outline));
    let round = |(x, y): (i32, i32)| {
      (-1..=1).flat_map(move |v| (-1..=1).map(move |u| (x + u, y + v)))
    };
    for &cell in &text {
      for near in round(cell).filter(|(x, _)| (0..90).contains(x)) {
        let there = text.contains(&near) || outline.contains(&near);
        assert!(there, "{near:?} beside {cell:?}");
      }
    }
    for &cell in &outline {
      assert!(round(cell).any(|near| text.contains(&near)), "{cell:?}");
    }
    assert!(outline_runs("").is_empty() && outline_runs("  ").is_empty());
  }

  #[test]
  fn r686_a_text_that_glows_is_bright_with_a_dark_line_round_it() {
    let sum = |c: Rgb| u32::from(c.r) + u32::from(c.g) + u32::from(c.b);
    for dye in DyeColor::ALL {
      // As bright in the dark as in the light, and brighter than its line.
      let (letters, outline) = inks(dye, true, 0.0);
      assert_eq!(inks(dye, true, 1.0), (letters, outline), "{dye:?}");
      let most = letters.r.max(letters.g).max(letters.b);
      assert_eq!(most, 255, "{dye:?}");
      let line = outline.expect("a text that glows has a line round it");
      assert!(sum(line) * 3 < sum(letters), "{dye:?}");
      // Without the glow it has no line and goes by the light.
      let (day, none) = inks(dye, false, 1.0);
      assert_eq!(none, None);
      let (night, _) = inks(dye, false, 0.0);
      let black = dye == DyeColor::Black;
      assert_eq!(sum(night) < sum(day), !black, "{dye:?}");
    }
    let (cyan, _) = inks(DyeColor::Cyan, true, 0.0);
    assert!(cyan.g == cyan.b && cyan.r < 90, "{cyan:?}");
  }

  #[test]
  fn r668_a_text_that_glows_has_an_outline_on_the_board() {
    let mut lines = blank();
    lines[0] = "First".to_string();
    lines[3] = "Last".to_string();
    let face = oak_face(Direction::South);
    let mut plain = FlatBatch::new();
    let (letters, outline) = inks(DyeColor::Cyan, true, 1.0);
    push_text(&mut plain, &face, &lines, (letters, None));
    let mut glowing = FlatBatch::new();
    push_text(&mut glowing, &face, &lines, (letters, outline));
    let count = |batch: &FlatBatch| {
      let all = batch.triangles().iter();
      all.filter(|t| Some(t.colour) == outline).count()
    };
    assert_eq!(count(&plain), 0);
    let more = glowing.triangles().len() - plain.triangles().len();
    assert_eq!(count(&glowing), more, "the letters stay as they are");
    assert!(more > 0);
    for tri in glowing.triangles() {
      for c in tri.corners {
        assert!((0.0..=1.0).contains(&c.x), "{c:?} leaves the board");
        assert!((0.5..=1.0).contains(&c.y), "{c:?} leaves the board");
      }
    }
  }

  #[test]
  fn r439_a_wall_sign_faces_its_facing_and_a_hanging_sign_north() {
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
