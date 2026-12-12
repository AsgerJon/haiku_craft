//! The cells a straight line of sight passes through (design 8.3, T5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Samples taken along the line for each cell of its length.
///
/// The line is sampled and not traced exactly: a cell counts when a
/// sample lies in it, or within `EDGE` of it. A checker that samples
/// less densely, at a divisor of this rate, sees only cells that this
/// function returns.
pub(crate) const SAMPLES_PER_CELL: i32 = 64;

/// How near a sample must lie to a cell face to count the cell behind
/// the face too, in cells.
const EDGE: f64 = 1.0e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cells between `a` and `b`, found along the line from the middle
/// of `a` to the middle of `b`, without `a` and `b` themselves.
///
/// A line that runs along a cell face or through a corner counts every
/// cell it touches, so the answer holds the cells of any rounding.
pub(crate) fn cells_between(a: BlockPos, b: BlockPos) -> Vec<BlockPos> {
  let from = [a.x, a.y, a.z].map(|c| f64::from(c) + 0.5);
  let to = [b.x, b.y, b.z].map(|c| f64::from(c) + 0.5);
  let mut out = touched(from, to);
  out.retain(|&p| p != a && p != b);
  out
}

/// The cells between the point `eye` and the middle of the cell `to`,
/// without the cell that holds the eye and without `to`: the line of a
/// standing player's eye to a fire (design 8.3, T5; R541).
pub(crate) fn cells_from_eye(eye: [f64; 3], to: BlockPos) -> Vec<BlockPos> {
  let end = [to.x, to.y, to.z].map(|c| f64::from(c) + 0.5);
  let start = eye.map(|c| c.floor() as i32);
  let mut out = touched(eye, end);
  out.retain(|&p| [p.x, p.y, p.z] != start && p != to);
  out
}

/// Every cell the segment from `from` to `to` touches, both ends
/// included, sorted and without repeats.
fn touched(from: [f64; 3], to: [f64; 3]) -> Vec<BlockPos> {
  let length = (0..3)
    .map(|i| (to[i] - from[i]).powi(2))
    .sum::<f64>()
    .sqrt();
  let cells = length.ceil().max(1.0) as i32;
  let steps = cells * SAMPLES_PER_CELL;
  let mut out: Vec<BlockPos> = Vec::new();
  for k in 0..=steps {
    let t = f64::from(k) / f64::from(steps);
    let p = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * t);
    let lo = p.map(|c| (c - EDGE).floor() as i32);
    let hi = p.map(|c| (c + EDGE).floor() as i32);
    for x in lo[0]..=hi[0] {
      for y in lo[1]..=hi[1] {
        for z in lo[2]..=hi[2] {
          out.push(BlockPos::new(x, y, z));
        }
      }
    }
  }
  out.sort_by_key(|p| (p.x, p.y, p.z));
  out.dedup();
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{cells_between, cells_from_eye};
  use haiku_core::BlockPos;

  #[test]
  fn r541_an_eye_line_leaves_the_cell_of_the_eye_and_ends_before_the_fire()
  {
    // An eye 1.62 over the feet of cell (3, 10, 4) is in the cell above.
    let eye = [3.5, 11.62, 4.5];
    let fire = BlockPos::new(3, 6, 4);
    let cells = cells_from_eye(eye, fire);
    let ys: Vec<i32> = cells.iter().map(|p| p.y).collect();
    assert_eq!(ys, vec![7, 8, 9, 10]);
    assert!(!cells.contains(&BlockPos::new(3, 11, 4)));
  }

  #[test]
  fn r529_a_vertical_line_visits_every_cell_between() {
    let cells =
      cells_between(BlockPos::new(3, 10, 4), BlockPos::new(3, 6, 4));
    let ys: Vec<i32> = cells.iter().map(|p| p.y).collect();
    assert_eq!(ys, vec![7, 8, 9]);
  }

  #[test]
  fn r529_a_slanted_line_stays_connected() {
    let a = BlockPos::new(0, 20, 0);
    let b = BlockPos::new(2, 0, 5);
    let cells = cells_between(a, b);
    assert!(cells.len() >= 20);
    assert!(cells.iter().all(|p| (0..=2).contains(&p.x)));
  }

  #[test]
  fn r529_a_line_through_an_edge_counts_both_cells() {
    // From (0,0,0) to (2,2,0): the line passes the corner at (1,1).
    let cells =
      cells_between(BlockPos::new(0, 0, 0), BlockPos::new(2, 2, 0));
    assert!(cells.contains(&BlockPos::new(1, 0, 0)));
    assert!(cells.contains(&BlockPos::new(0, 1, 0)));
    assert!(cells.contains(&BlockPos::new(1, 1, 0)));
  }
}
