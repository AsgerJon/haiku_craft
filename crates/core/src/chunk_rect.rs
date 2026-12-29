//! ChunkRect: a rectangle of chunk columns.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ChunkPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The chunks from `lo` to `hi`, both of them included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkRect {
  /// The corner with the smallest x and z.
  pub lo: ChunkPos,
  /// The corner with the largest x and z.
  pub hi: ChunkPos,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkRect {
  /// The square of the chunks within `reach` of `middle`.
  pub fn around(middle: ChunkPos, reach: i32) -> ChunkRect {
    ChunkRect {
      lo: middle,
      hi: middle,
    }
    .grown(reach)
  }

  /// This rectangle with `by` more chunks on every side.
  pub fn grown(&self, by: i32) -> ChunkRect {
    ChunkRect {
      lo: ChunkPos::new(self.lo.x - by, self.lo.z - by),
      hi: ChunkPos::new(self.hi.x + by, self.hi.z + by),
    }
  }

  /// Whether `pos` lies in it.
  pub fn contains(&self, pos: ChunkPos) -> bool {
    (self.lo.x..=self.hi.x).contains(&pos.x)
      && (self.lo.z..=self.hi.z).contains(&pos.z)
  }

  /// The distance from `pos` to its nearest chunk, as
  /// `ChunkPos::chebyshev` counts, 0 inside.
  pub fn distance(&self, pos: ChunkPos) -> i32 {
    let near = ChunkPos::new(
      pos.x.clamp(self.lo.x, self.hi.x),
      pos.z.clamp(self.lo.z, self.hi.z),
    );
    near.chebyshev(pos)
  }

  /// The chunk in its middle, rounded toward `lo`.
  pub fn middle(&self) -> ChunkPos {
    ChunkPos::new(
      self.lo.x + (self.hi.x - self.lo.x) / 2,
      self.lo.z + (self.hi.z - self.lo.z) / 2,
    )
  }

  /// Its chunks, by z and then by x.
  pub fn positions(&self) -> impl Iterator<Item = ChunkPos> {
    let ChunkRect { lo, hi } = *self;
    (lo.z..=hi.z)
      .flat_map(move |z| (lo.x..=hi.x).map(move |x| ChunkPos::new(x, z)))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The chunks from (-2, 3) to (1, 5).
  fn rect() -> ChunkRect {
    ChunkRect {
      lo: ChunkPos::new(-2, 3),
      hi: ChunkPos::new(1, 5),
    }
  }

  #[test]
  fn r602_a_rectangle_holds_both_of_its_corners() {
    let r = rect();
    assert!(r.contains(r.lo) && r.contains(r.hi));
    assert!(r.contains(ChunkPos::new(-2, 5)));
    assert!(!r.contains(ChunkPos::new(-3, 4)));
    assert!(!r.contains(ChunkPos::new(0, 6)));
    assert_eq!(r.middle(), ChunkPos::new(-1, 4));
  }

  #[test]
  fn r602_its_chunks_are_listed_once_each_by_z_and_then_by_x() {
    let all: Vec<ChunkPos> = rect().positions().collect();
    assert_eq!(all.len(), 12);
    assert_eq!(all[0], ChunkPos::new(-2, 3));
    assert_eq!(all[1], ChunkPos::new(-1, 3));
    assert_eq!(all[4], ChunkPos::new(-2, 4));
    assert_eq!(all[11], ChunkPos::new(1, 5));
    assert!(all.iter().all(|&pos| rect().contains(pos)));
  }

  #[test]
  fn r602_the_distance_is_that_to_its_nearest_chunk() {
    let r = rect();
    assert_eq!(r.distance(ChunkPos::new(0, 4)), 0);
    assert_eq!(r.distance(ChunkPos::new(5, 4)), 4);
    assert_eq!(r.distance(ChunkPos::new(-4, 10)), 5);
    let square = ChunkRect::around(ChunkPos::new(7, -7), 2);
    assert_eq!(square.lo, ChunkPos::new(5, -9));
    assert_eq!(square.hi, ChunkPos::new(9, -5));
    let more = square.grown(1);
    assert!(more.positions().all(|pos| square.distance(pos) <= 1));
    assert_eq!(more.positions().count(), 49);
  }
}
