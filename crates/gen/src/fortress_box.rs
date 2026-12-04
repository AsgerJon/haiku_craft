//! Box3: an inclusive box of cells of a fortress piece.
//!
//! Boxes are inclusive on every axis, so two boxes that only touch share
//! no cell and do not intersect (Nether Fortress spec 4.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The three axes, as indices into a cell `[x, y, z]`.
const AXES: [usize; 3] = [0, 1, 2];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An inclusive box of cells, from `lo` to `hi` on every axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Box3 {
  /// The low corner, inclusive, as `[x, y, z]`.
  pub(crate) lo: [i32; 3],
  /// The high corner, inclusive, as `[x, y, z]`.
  pub(crate) hi: [i32; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Box3 {
  /// Whether this box and `other` share at least one cell.
  ///
  /// Boxes that only touch on a face do not intersect.
  pub(crate) fn intersects(&self, other: &Box3) -> bool {
    AXES.iter().all(|&a| {
      self.lo[a] <= other.hi[a] && other.lo[a] <= self.hi[a]
    })
  }

  /// The smallest box that holds both this box and `other`.
  pub(crate) fn union(&self, other: &Box3) -> Box3 {
    Box3 {
      lo: AXES.map(|a| self.lo[a].min(other.lo[a])),
      hi: AXES.map(|a| self.hi[a].max(other.hi[a])),
    }
  }

  /// The low y of the box, which is its bottom layer.
  pub(crate) fn bottom(&self) -> i32 {
    self.lo[1]
  }

  /// The high y of the box, which is its top layer.
  pub(crate) fn top(&self) -> i32 {
    self.hi[1]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::Box3;

  /// The box from `lo` to `hi`.
  fn boxed(lo: [i32; 3], hi: [i32; 3]) -> Box3 {
    Box3 { lo, hi }
  }

  #[test]
  fn s4_2_boxes_that_touch_on_a_face_do_not_intersect() {
    let west = boxed([0, 0, 0], [4, 9, 18]);
    let east = boxed([5, 0, 0], [9, 9, 18]);
    assert!(!west.intersects(&east));
    assert!(!east.intersects(&west));
  }

  #[test]
  fn s4_2_boxes_that_share_one_cell_intersect() {
    let west = boxed([0, 0, 0], [4, 9, 18]);
    let overlap = boxed([4, 0, 0], [8, 9, 18]);
    assert!(west.intersects(&overlap));
    assert!(overlap.intersects(&west));
  }

  #[test]
  fn s4_2_boxes_apart_on_one_axis_do_not_intersect() {
    let low = boxed([0, 0, 0], [4, 9, 18]);
    let high = boxed([0, 10, 0], [4, 12, 18]);
    assert!(!low.intersects(&high));
    let far = boxed([0, 0, 19], [4, 9, 30]);
    assert!(!low.intersects(&far));
  }

  #[test]
  fn s4_2_a_box_intersects_itself() {
    let piece = boxed([3, 11, 2], [9, 20, 8]);
    assert!(piece.intersects(&piece));
  }

  #[test]
  fn s4_2_the_union_holds_both_boxes() {
    let low = boxed([0, 0, 0], [4, 9, 18]);
    let high = boxed([2, 5, 10], [12, 20, 30]);
    assert_eq!(low.union(&high), boxed([0, 0, 0], [12, 20, 30]));
  }

  #[test]
  fn s4_2_bottom_and_top_are_the_low_and_high_y() {
    let piece = boxed([3, 11, 2], [9, 20, 8]);
    assert_eq!(piece.bottom(), 11);
    assert_eq!(piece.top(), 20);
  }
}
