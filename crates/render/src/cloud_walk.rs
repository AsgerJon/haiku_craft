//! CloudWalk: the cells of the cloud map that a ray crosses, one after
//! another (R587).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Axis;

use crate::cloud_map::{CloudMap, LUMP_CELLS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The place of a ray on the cloud map (R587).
///
/// The walk stands on a square: a whole lump of 8 by 8 cells, which a ray
/// over all the clouds of it crosses in one step, or one cell. It is in
/// whole numbers from square to square, so no rounding can hold it on the
/// line between two of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CloudWalk {
  /// The eye on the map, in cells.
  start: (f64, f64),
  /// The cells the ray goes east and south for each block of distance.
  slope: (f64, f64),
  /// The cell of the ray, or one of the lump it stands on.
  cell: (i64, i64),
  /// Whether the walk stands on a whole lump.
  lump: bool,
  /// The axis along which the ray came into its square, or None on the
  /// first one.
  crossed: Option<Axis>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CloudWalk {
  /// The walk of a ray from `start`, in cells, that goes `slope` cells
  /// for each block, on the lump it is over at the distance `at`.
  pub(crate) fn new(
    start: (f64, f64),
    slope: (f64, f64),
    at: f64,
  ) -> CloudWalk {
    CloudWalk {
      start,
      slope,
      cell: (
        (start.0 + slope.0 * at).floor() as i64,
        (start.1 + slope.1 * at).floor() as i64,
      ),
      lump: true,
      crossed: None,
    }
  }

  /// Whether the walk stands on a whole lump.
  pub(crate) fn on_lump(&self) -> bool {
    self.lump
  }

  /// The axis along which the ray came into its square, or None on the
  /// first one.
  pub(crate) fn crossed(&self) -> Option<Axis> {
    self.crossed
  }

  /// The cell of the ray, or one of the lump the walk stands on (R714).
  pub(crate) fn cell(&self) -> (i64, i64) {
    self.cell
  }

  /// The two table values of the square, the strength and the readiness:
  /// those of its cell, or the most of each of its lump (R714).
  pub(crate) fn bytes(&self, map: &CloudMap) -> (u8, u8) {
    let (ix, iz) = self.cell;
    if self.lump {
      map.lump_bytes(ix.div_euclid(LUMP_CELLS), iz.div_euclid(LUMP_CELLS))
    } else {
      map.bytes(ix, iz)
    }
  }

  /// The distance at which the ray leaves its square, and the axis along
  /// which it does. A ray straight up or down never leaves it.
  pub(crate) fn leave(&self) -> (f64, Axis) {
    let (low, side) = self.square();
    let x = reach_of(self.start.0, self.slope.0, (low.0, low.0 + side));
    let z = reach_of(self.start.1, self.slope.1, (low.1, low.1 + side));
    if x <= z {
      (x, Axis::X)
    } else {
      (z, Axis::Z)
    }
  }

  /// Steps from the lump down to the cell of the ray in it.
  pub(crate) fn go_down(&mut self) {
    self.lump = false;
  }

  /// Steps to the next square, which the ray enters along `axis` at the
  /// distance `at`, as `leave` gives them. A walk on cells goes back to
  /// lumps when it enters another lump.
  pub(crate) fn go_on(&mut self, at: f64, axis: Axis) {
    let (low, side) = self.square();
    let before = self.cell;
    // Along the axis the next cell is known. Across it, a step over a
    // lump looks the cell up, held to the lump against rounding.
    let across = |start: f64, slope: f64, low: i64| -> i64 {
      ((start + slope * at).floor() as i64).clamp(low, low + side - 1)
    };
    let onward = |slope: f64, low: i64| -> i64 {
      if slope > 0.0 {
        low + side
      } else {
        low - 1
      }
    };
    self.cell = if axis == Axis::X {
      let z = across(self.start.1, self.slope.1, low.1);
      (onward(self.slope.0, low.0), z)
    } else {
      let x = across(self.start.0, self.slope.0, low.0);
      (x, onward(self.slope.1, low.1))
    };
    self.crossed = Some(axis);
    let lump_of = |cell: (i64, i64)| {
      (cell.0.div_euclid(LUMP_CELLS), cell.1.div_euclid(LUMP_CELLS))
    };
    self.lump = self.lump || lump_of(self.cell) != lump_of(before);
  }

  /// The first cell of the square, and the cells along its side.
  fn square(&self) -> ((i64, i64), i64) {
    if self.lump {
      let first = |cell: i64| cell.div_euclid(LUMP_CELLS) * LUMP_CELLS;
      ((first(self.cell.0), first(self.cell.1)), LUMP_CELLS)
    } else {
      (self.cell, 1)
    }
  }
}

/// The distance at which a ray from `start` with `slope` leaves the cells
/// from the first of `span` up to the second along one axis: never when
/// it does not move along it.
fn reach_of(start: f64, slope: f64, span: (i64, i64)) -> f64 {
  if slope > 0.0 {
    (span.1 as f64 - start) / slope
  } else if slope < 0.0 {
    (span.0 as f64 - start) / slope
  } else {
    f64::INFINITY
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r587_a_walk_steps_over_lumps_and_over_the_cells_of_one() {
    // One cell east for each block, and half a cell south.
    let mut walk = CloudWalk::new((6.25, 7.75), (1.0, 0.5), 0.0);
    assert!(walk.on_lump() && walk.crossed().is_none());
    // The lump ends at the cell 8: 1.75 cells to the east, and 0.25 to
    // the south, which the ray has gone after half a block.
    assert_eq!(walk.leave(), (0.5, Axis::Z));
    walk.go_down();
    assert_eq!(walk.square(), ((6, 7), 1));
    assert_eq!(walk.leave(), (0.5, Axis::Z));
    walk.go_on(0.5, Axis::Z);
    // Another lump, so the walk is on lumps again.
    assert_eq!(walk.square(), ((0, 8), 8));
    assert_eq!(walk.crossed(), Some(Axis::Z));
    assert_eq!(walk.leave(), (1.75, Axis::X));
    walk.go_on(1.75, Axis::X);
    assert_eq!(walk.square(), ((8, 8), 8));
    walk.go_down();
    // At x 8 the ray is at z 8.625, in the cell (8, 8).
    assert_eq!(walk.square(), ((8, 8), 1));
    assert_eq!(walk.leave(), (2.5, Axis::Z));
    walk.go_on(2.5, Axis::Z);
    assert_eq!(walk.square(), ((8, 9), 1), "a cell of the same lump");
    assert_eq!(walk.leave(), (2.75, Axis::X));
  }

  #[test]
  fn r587_a_walk_goes_west_and_north_past_the_middle_of_the_world() {
    let mut walk = CloudWalk::new((0.5, 0.5), (-1.0, -0.25), 0.0);
    assert_eq!(walk.square(), ((0, 0), 8));
    assert_eq!(walk.leave(), (0.5, Axis::X));
    walk.go_on(0.5, Axis::X);
    assert_eq!(walk.square(), ((-8, 0), 8));
    assert_eq!(walk.leave(), (2.0, Axis::Z));
    walk.go_on(2.0, Axis::Z);
    assert_eq!(walk.square(), ((-8, -8), 8));
    // A ray straight up stays where it is.
    let up = CloudWalk::new((-3.2, 5.0), (0.0, 0.0), 40.0);
    assert_eq!(up.leave().0, f64::INFINITY);
  }
}
