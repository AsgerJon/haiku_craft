//! PlannedLayout: the envelope, floor, boxes and fills of one planned
//! layout of a structure.
//!
//! Boxes are inclusive and layout-local. Their x and z run from the
//! layout's own origin, and their y runs from the bottom of the overall
//! box. The floor is the absolute height of the origin, so the world cell
//! of a layout-local cell is `origin + local`.

#![cfg_attr(
  not(test),
  expect(dead_code, reason = "no caller outside the tests yet")
)]

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::layout_fill::LayoutFill;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest `top` that a support may name. A support top sits one cell
/// under the lowest cell of its piece, and that cell lies at layout-local
/// y 0 or above, so the top is at least -1.
const SUPPORT_TOP_MIN: i32 = -1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A planned layout: its envelope size, its floor, its overall box, the
/// boxes of its pieces and its fills in write order.
///
/// A layout is a pure function of its plan seed, so every chunk that
/// derives it writes the same cells (Nether Fortress spec 7.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlannedLayout {
  /// The envelope size: width along x, height, and depth along z.
  size: [i32; 3],
  /// The absolute height of the layout's origin.
  floor: i32,
  /// The inclusive layout-local box that holds every piece box.
  overall: [i32; 6],
  /// The inclusive layout-local box of each piece.
  boxes: Vec<[i32; 6]>,
  /// The fills in write order. A later fill overwrites an earlier one
  /// inside the same piece.
  fills: Vec<LayoutFill>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlannedLayout {
  /// A layout of `size` with its `floor`, its `overall` box, its piece
  /// `boxes` and its `fills`. Every box is inclusive and layout-local.
  ///
  /// # Panics
  ///
  /// When the overall box or a piece box lies outside `size`, when a
  /// block fill lies outside `size`, when a box or block fill is inverted
  /// (a guard of ours, APPROX), or when a support has `x` or `z` outside
  /// `size` or a `top` below -1.
  pub(crate) fn new(
    size: [i32; 3],
    floor: i32,
    overall: [i32; 6],
    boxes: Vec<[i32; 6]>,
    fills: Vec<LayoutFill>,
  ) -> PlannedLayout {
    let (lo, hi) = split(overall);
    assert_span(size, lo, hi, "the overall box");
    for piece in &boxes {
      let (lo, hi) = split(*piece);
      assert_span(size, lo, hi, "a piece box");
    }
    for fill in &fills {
      match *fill {
        LayoutFill::Block { lo, hi, .. } => {
          assert_span(size, lo, hi, "a block fill");
        }
        LayoutFill::Support { x, z, top } => {
          assert!(
            (0..size[0]).contains(&x) && (0..size[2]).contains(&z),
            "a support at ({x}, {z}) lies outside the layout of {size:?}"
          );
          assert!(
            top >= SUPPORT_TOP_MIN,
            "a support top {top} is below {SUPPORT_TOP_MIN}"
          );
        }
      }
    }
    PlannedLayout {
      size,
      floor,
      overall,
      boxes,
      fills,
    }
  }

  /// The envelope size: width along x, height, and depth along z.
  pub(crate) fn size(&self) -> [i32; 3] {
    self.size
  }

  /// The absolute height of the layout's origin, where its floor lies.
  pub(crate) fn floor(&self) -> i32 {
    self.floor
  }

  /// The inclusive layout-local box that holds every piece box.
  pub(crate) fn overall(&self) -> [i32; 6] {
    self.overall
  }

  /// The inclusive layout-local box of each piece.
  pub(crate) fn boxes(&self) -> &[[i32; 6]] {
    &self.boxes
  }

  /// The fills in write order.
  pub(crate) fn fills(&self) -> &[LayoutFill] {
    &self.fills
  }

  /// Whether some piece box holds the layout-local cell `x`, `y`, `z`.
  ///
  /// Boxes are inclusive, so a corner cell is covered and the cell just
  /// past a face is not.
  pub(crate) fn covers(&self, x: i32, y: i32, z: i32) -> bool {
    self.boxes.iter().any(|b| holds(*b, [x, y, z]))
  }
}

/// Splits the inclusive box `[x0, y0, z0, x1, y1, z1]` into its low and
/// high corners.
fn split(b: [i32; 6]) -> ([i32; 3], [i32; 3]) {
  ([b[0], b[1], b[2]], [b[3], b[4], b[5]])
}

/// Whether the inclusive box `b` holds the cell `p`.
fn holds(b: [i32; 6], p: [i32; 3]) -> bool {
  let (lo, hi) = split(b);
  (0..3).all(|a| lo[a] <= p[a] && p[a] <= hi[a])
}

/// Panics unless the inclusive box from `lo` to `hi` is not inverted and
/// lies inside `size`. The panic message names `what`, the item refused.
fn assert_span(size: [i32; 3], lo: [i32; 3], hi: [i32; 3], what: &str) {
  let axes = lo.iter().zip(hi.iter()).zip(size.iter());
  for (axis, ((&low, &high), &side)) in axes.enumerate() {
    assert!(
      low <= high,
      "{what} is inverted on axis {axis}: {low} is above {high}"
    );
    assert!(
      low >= 0 && high < side,
      "{what} lies outside the layout of {size:?} on axis {axis}"
    );
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::PlannedLayout;
  use crate::layout_fill::LayoutFill;
  use crate::planned_cell::PlannedCell;
  use haiku_content::BlockKind;

  /// The envelope of the tests: 20 wide, 10 high and 20 deep.
  const SIZE: [i32; 3] = [20, 10, 20];

  /// The cell that the block fills of these tests hold.
  fn air() -> PlannedCell {
    PlannedCell::block(BlockKind::Air)
  }

  #[test]
  fn new_accepts_an_in_envelope_layout() {
    let fills = vec![LayoutFill::Block {
      lo: [2, 1, 2],
      hi: [8, 4, 8],
      cell: air(),
    }];
    let layout = PlannedLayout::new(
      SIZE,
      70,
      [2, 1, 2, 8, 4, 8],
      vec![[2, 1, 2, 8, 4, 8]],
      fills,
    );
    assert_eq!(layout.size(), SIZE);
    assert_eq!(layout.floor(), 70);
  }

  #[test]
  fn accessors_return_the_values_given_to_new() {
    let fill = LayoutFill::Support { x: 3, z: 4, top: 0 };
    let layout = PlannedLayout::new(
      SIZE,
      48,
      [2, 0, 2, 8, 4, 8],
      vec![[2, 0, 2, 8, 4, 8]],
      vec![fill],
    );
    assert_eq!(layout.size(), SIZE);
    assert_eq!(layout.floor(), 48);
    assert_eq!(layout.overall(), [2, 0, 2, 8, 4, 8]);
    assert_eq!(layout.boxes(), &[[2, 0, 2, 8, 4, 8]]);
    assert_eq!(layout.fills(), &[fill]);
  }

  #[test]
  fn new_accepts_a_support_with_top_minus_one() {
    let fill = LayoutFill::Support { x: 0, z: 19, top: -1 };
    let layout = PlannedLayout::new(
      SIZE,
      0,
      [0, 0, 0, 1, 1, 1],
      vec![[0, 0, 0, 1, 1, 1]],
      vec![fill],
    );
    assert_eq!(layout.fills(), &[fill]);
  }

  #[test]
  #[should_panic(expected = "the overall box lies outside")]
  fn new_panics_when_the_overall_box_leaves_the_envelope_height() {
    PlannedLayout::new(SIZE, 0, [0, 0, 0, 1, 10, 1], vec![], vec![]);
  }

  #[test]
  #[should_panic(expected = "a piece box lies outside")]
  fn new_panics_when_a_piece_box_leaves_the_envelope() {
    PlannedLayout::new(
      SIZE,
      0,
      [0, 0, 0, 5, 5, 5],
      vec![[0, 0, 0, 20, 5, 5]],
      vec![],
    );
  }

  #[test]
  #[should_panic(expected = "a block fill lies outside")]
  fn new_panics_when_a_block_fill_leaves_the_envelope() {
    let fills = vec![LayoutFill::Block {
      lo: [0, 0, 0],
      hi: [0, 0, 20],
      cell: air(),
    }];
    PlannedLayout::new(SIZE, 0, [0, 0, 0, 1, 1, 1], vec![], fills);
  }

  #[test]
  #[should_panic(expected = "a piece box is inverted")]
  fn new_panics_when_a_piece_box_is_inverted() {
    PlannedLayout::new(
      SIZE,
      0,
      [0, 0, 0, 5, 5, 5],
      vec![[5, 0, 0, 2, 0, 0]],
      vec![],
    );
  }

  #[test]
  #[should_panic(expected = "a support top -2 is below -1")]
  fn new_panics_when_a_support_top_is_below_minus_one() {
    let fill = LayoutFill::Support { x: 0, z: 0, top: -2 };
    PlannedLayout::new(SIZE, 0, [0, 0, 0, 1, 1, 1], vec![], vec![fill]);
  }

  #[test]
  #[should_panic(expected = "a support at (20, 0) lies outside")]
  fn new_panics_when_a_support_lies_outside_the_envelope() {
    let fill = LayoutFill::Support { x: 20, z: 0, top: 0 };
    PlannedLayout::new(SIZE, 0, [0, 0, 0, 1, 1, 1], vec![], vec![fill]);
  }

  #[test]
  fn covers_includes_every_corner_of_a_box() {
    let b = [2, 1, 3, 8, 4, 9];
    let layout = PlannedLayout::new(SIZE, 0, b, vec![b], vec![]);
    for &x in &[2, 8] {
      for &y in &[1, 4] {
        for &z in &[3, 9] {
          assert!(layout.covers(x, y, z), "corner ({x}, {y}, {z})");
        }
      }
    }
  }

  #[test]
  fn covers_excludes_the_cells_just_past_each_face() {
    let b = [2, 1, 3, 8, 4, 9];
    let layout = PlannedLayout::new(SIZE, 0, b, vec![b], vec![]);
    assert!(!layout.covers(1, 2, 5), "below x");
    assert!(!layout.covers(9, 2, 5), "above x");
    assert!(!layout.covers(5, 0, 5), "below y");
    assert!(!layout.covers(5, 5, 5), "above y");
    assert!(!layout.covers(5, 2, 2), "below z");
    assert!(!layout.covers(5, 2, 10), "above z");
  }

  #[test]
  fn covers_is_true_in_any_of_several_boxes() {
    let boxes = vec![[0, 0, 0, 1, 1, 1], [10, 5, 10, 12, 6, 12]];
    let overall = [0, 0, 0, 12, 6, 12];
    let layout = PlannedLayout::new(SIZE, 0, overall, boxes, vec![]);
    assert!(layout.covers(0, 0, 0));
    assert!(layout.covers(11, 6, 11));
    assert!(!layout.covers(5, 3, 5), "inside the overall box only");
  }

  #[test]
  fn covers_is_false_when_no_box_is_given() {
    let layout = PlannedLayout::new(SIZE, 0, [0; 6], vec![], vec![]);
    assert!(!layout.covers(0, 0, 0));
  }
}
