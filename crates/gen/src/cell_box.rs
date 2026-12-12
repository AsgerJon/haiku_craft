//! CellBox: an inclusive box of world cells, the unit of the stronghold
//! plan (R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An inclusive box of cells, from `lo` to `hi` on every axis (R529).
///
/// Both corners belong to the box, so a box of one cell has `lo == hi`.
/// The axes are `[x, y, z]`, with +x east and +z south (R12).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellBox {
  /// The low corner, inclusive, as `[x, y, z]`.
  pub lo: [i32; 3],
  /// The high corner, inclusive, as `[x, y, z]`.
  pub hi: [i32; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CellBox {
  /// The box from `lo` to `hi`, both inclusive.
  ///
  /// # Panics
  ///
  /// When a low coordinate lies above its high one.
  pub fn new(lo: [i32; 3], hi: [i32; 3]) -> CellBox {
    assert!(
      (0..3).all(|a| lo[a] <= hi[a]),
      "a cell box needs lo <= hi on every axis, got {lo:?} to {hi:?}"
    );
    CellBox { lo, hi }
  }

  /// The number of cells along each axis, as `[x, y, z]`.
  pub fn size(&self) -> [i32; 3] {
    [0, 1, 2].map(|a| self.hi[a] - self.lo[a] + 1)
  }

  /// The number of cells in the box.
  pub fn volume(&self) -> i64 {
    self.size().iter().map(|&s| i64::from(s)).product()
  }

  /// Whether `p` lies in the box.
  pub fn contains(&self, p: BlockPos) -> bool {
    let c = [p.x, p.y, p.z];
    (0..3).all(|a| self.lo[a] <= c[a] && c[a] <= self.hi[a])
  }

  /// Whether this box and `other` share at least one cell.
  pub fn intersects(&self, other: &CellBox) -> bool {
    (0..3).all(|a| self.lo[a] <= other.hi[a] && other.lo[a] <= self.hi[a])
  }

  /// This box grown by `n` cells on every side.
  pub fn expand(&self, n: i32) -> CellBox {
    CellBox {
      lo: self.lo.map(|c| c - n),
      hi: self.hi.map(|c| c + n),
    }
  }

  /// This box moved by `(dx, dy, dz)`.
  pub fn shift(&self, dx: i32, dy: i32, dz: i32) -> CellBox {
    let d = [dx, dy, dz];
    CellBox {
      lo: [0, 1, 2].map(|a| self.lo[a] + d[a]),
      hi: [0, 1, 2].map(|a| self.hi[a] + d[a]),
    }
  }

  /// The part both boxes share, or `None` when they are apart.
  pub fn clip(&self, other: &CellBox) -> Option<CellBox> {
    if !self.intersects(other) {
      return None;
    }
    Some(CellBox {
      lo: [0, 1, 2].map(|a| self.lo[a].max(other.lo[a])),
      hi: [0, 1, 2].map(|a| self.hi[a].min(other.hi[a])),
    })
  }

  /// Every cell of the box, x fastest, then z, then y.
  pub fn cells(&self) -> impl Iterator<Item = BlockPos> {
    let (lo, hi) = (self.lo, self.hi);
    (lo[1]..=hi[1]).flat_map(move |y| {
      (lo[2]..=hi[2]).flat_map(move |z| {
        (lo[0]..=hi[0]).map(move |x| BlockPos::new(x, y, z))
      })
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::CellBox;
  use haiku_core::BlockPos;

  #[test]
  fn r529_a_box_counts_both_corners() {
    let b = CellBox::new([0, 0, 0], [2, 3, 4]);
    assert_eq!(b.size(), [3, 4, 5]);
    assert_eq!(b.volume(), 60);
    assert_eq!(b.cells().count(), 60);
    assert!(b.contains(BlockPos::new(2, 3, 4)));
    assert!(!b.contains(BlockPos::new(3, 3, 4)));
  }

  #[test]
  fn r529_boxes_that_touch_share_no_cell() {
    let a = CellBox::new([0, 0, 0], [4, 4, 4]);
    let b = CellBox::new([5, 0, 0], [9, 4, 4]);
    assert!(!a.intersects(&b));
    assert!(a.expand(1).intersects(&b));
    assert_eq!(a.expand(1).clip(&b).map(|c| c.size()), Some([1, 5, 5]));
  }

  #[test]
  #[should_panic(expected = "needs lo <= hi")]
  fn r529_an_inverted_box_is_refused() {
    CellBox::new([1, 0, 0], [0, 0, 0]);
  }
}
