//! EndIsland: one island of End Stone, a flat top over a cone (Spec 2.13,
//! R391).
//!
//! The spec gives a set of floating islands with a large central island
//! (L109) and an End noise height of 128 (L911). The sizes, spacing, and
//! shapes of the islands are our own (APPROX, R391).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Rng};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the outer island draws, one stream per cell (APPROX, R391).
const END_ISLAND_SALT: u64 = 0x454E_4449_534C;

/// Radius of the central island in blocks (APPROX, R391: the spec says
/// only "a large central island", L109).
pub(crate) const CENTRAL_RADIUS: i32 = 60;

/// The flat top layer of the central island (APPROX, R391).
pub(crate) const CENTRAL_TOP: i32 = 64;

/// Side of one outer island cell in blocks (APPROX, R391).
pub(crate) const CELL_WIDTH: i32 = 192;

/// Least distance from a cell edge to an outer island centre (APPROX,
/// R391).
const CELL_MARGIN: i32 = 24;

/// Chance that a cell holds an outer island (APPROX, R391).
const OUTER_ISLAND_CHANCE: f64 = 0.6;

/// Least distance from the origin of an outer island centre. It keeps
/// the arrival point (100, 50, 0) of Spec 1.3.6 clear, though that
/// platform is not built yet (APPROX, R391).
pub(crate) const OUTER_MIN_DISTANCE: i32 = 160;

/// Smallest outer island radius in blocks (APPROX, R391).
pub(crate) const OUTER_RADIUS_MIN: i32 = 6;

/// Largest outer island radius in blocks (APPROX, R391).
pub(crate) const OUTER_RADIUS_MAX: i32 = 20;

/// Lowest flat top of an outer island (APPROX, R391).
pub(crate) const OUTER_TOP_MIN: i32 = 56;

/// Highest flat top of an outer island, below the End noise height of
/// 128 (APPROX, R391).
pub(crate) const OUTER_TOP_MAX: i32 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One island of End Stone (Spec 2.13, R391).
///
/// The top layer is flat over `radius` blocks. Under it the island is a
/// cone that narrows to nothing `radius` layers below the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EndIsland {
  /// The x of the centre column.
  pub(crate) centre_x: i32,
  /// The z of the centre column.
  pub(crate) centre_z: i32,
  /// The horizontal radius at the flat top, in blocks.
  pub(crate) radius: i32,
  /// The highest layer of the island.
  pub(crate) top: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndIsland {
  /// The central island at the origin (Spec 2.13 (L109), R391).
  pub(crate) const CENTRAL: EndIsland = EndIsland {
    centre_x: 0,
    centre_z: 0,
    radius: CENTRAL_RADIUS,
    top: CENTRAL_TOP,
  };

  /// The layer under which the island is empty: `radius` below the top.
  pub(crate) fn bottom(&self) -> i32 {
    self.top - self.radius
  }

  /// The outer island of cell (`gx`, `gz`) in the world with `seed`, or
  /// `None` when the cell holds none or its centre lies closer than
  /// `OUTER_MIN_DISTANCE` to the origin (APPROX, R391).
  ///
  /// The draws come from one stream per cell, so the answer depends only
  /// on the seed and the cell, never on the order of the queries.
  pub(crate) fn in_cell(seed: i64, gx: i32, gz: i32) -> Option<EndIsland> {
    let cell = BlockPos::new(gx, 0, gz);
    let mut rng = Rng::for_block(seed, END_ISLAND_SALT, cell);
    if !rng.chance(OUTER_ISLAND_CHANCE) {
      return None;
    }
    let dx = rng.range_i32(CELL_MARGIN, CELL_WIDTH - CELL_MARGIN);
    let dz = rng.range_i32(CELL_MARGIN, CELL_WIDTH - CELL_MARGIN);
    let radius = rng.range_i32(OUTER_RADIUS_MIN, OUTER_RADIUS_MAX);
    let top = rng.range_i32(OUTER_TOP_MIN, OUTER_TOP_MAX);
    let centre_x = gx * CELL_WIDTH + dx;
    let centre_z = gz * CELL_WIDTH + dz;
    let (x, z) = (i64::from(centre_x), i64::from(centre_z));
    let near = i64::from(OUTER_MIN_DISTANCE);
    if x * x + z * z < near * near {
      return None;
    }
    Some(EndIsland {
      centre_x,
      centre_z,
      radius,
      top,
    })
  }

  /// Whether block (`x`, `y`, `z`) is End Stone of this island, given the
  /// edge `wobble` of its column in blocks (APPROX, R391).
  ///
  /// The island fills the layers above its bottom up to its top. At layer
  /// `y` its reach is the radius times the share of the cone under `y`,
  /// plus the wobble.
  pub(crate) fn is_solid(
    &self,
    x: i32,
    y: i32,
    z: i32,
    wobble: f64,
  ) -> bool {
    let bottom = self.bottom();
    if y <= bottom || y > self.top {
      return false;
    }
    let share = f64::from(y - bottom) / f64::from(self.radius);
    let reach = f64::from(self.radius) * share + wobble;
    if reach < 0.0 {
      return false;
    }
    let dx = f64::from(x - self.centre_x);
    let dz = f64::from(z - self.centre_z);
    dx * dx + dz * dz <= reach * reach
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r391_the_central_island_is_60_wide_with_its_top_at_64() {
    let c = EndIsland::CENTRAL;
    assert_eq!(c.radius, 60);
    assert_eq!(c.top, 64);
    assert_eq!(c.bottom(), 4);
    assert_eq!((c.centre_x, c.centre_z), (0, 0));
  }

  #[test]
  fn r391_the_cone_narrows_under_a_flat_top() {
    let island = EndIsland {
      centre_x: 0,
      centre_z: 0,
      radius: 10,
      top: 50,
    };
    // The flat top keeps the full radius.
    assert!(island.is_solid(10, 50, 0, 0.0));
    assert!(!island.is_solid(11, 50, 0, 0.0));
    // One layer above the bottom (40) the reach is 10 / 10 = 1.
    assert!(island.is_solid(1, 41, 0, 0.0));
    assert!(!island.is_solid(2, 41, 0, 0.0));
    // Nothing at or below the bottom, nothing above the top.
    assert!(!island.is_solid(0, 40, 0, 0.0));
    assert!(!island.is_solid(0, 51, 0, 0.0));
  }

  #[test]
  fn r391_the_edge_wobble_moves_the_edge_both_ways() {
    let island = EndIsland {
      centre_x: 0,
      centre_z: 0,
      radius: 10,
      top: 50,
    };
    assert!(island.is_solid(12, 50, 0, 3.0));
    assert!(!island.is_solid(12, 50, 0, -3.0));
  }

  #[test]
  fn r391_outer_cells_hold_islands_beyond_the_centre() {
    let mut count = 0;
    for gz in -8..=8 {
      for gx in -8..=8 {
        if let Some(i) = EndIsland::in_cell(1234, gx, gz) {
          count += 1;
          let (x, z) = (i64::from(i.centre_x), i64::from(i.centre_z));
          let near = i64::from(OUTER_MIN_DISTANCE);
          assert!(x * x + z * z >= near * near);
          assert!((OUTER_RADIUS_MIN..=OUTER_RADIUS_MAX).contains(&i.radius));
          assert!((OUTER_TOP_MIN..=OUTER_TOP_MAX).contains(&i.top));
          assert!(i.bottom() > 0);
        }
      }
    }
    assert!(count > 0, "no outer island in 17 by 17 cells");
  }

  #[test]
  fn r391_each_cell_answers_the_same_every_time() {
    let first = EndIsland::in_cell(77, 3, -2);
    assert_eq!(first, EndIsland::in_cell(77, 3, -2));
  }
}
