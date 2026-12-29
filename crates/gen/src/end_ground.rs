//! What lies near a place of the End: the islands round a box, for the
//! sites of the great End ships and of their harbour (R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::cell_box::CellBox;
use crate::end_island::{EndIsland, CELL_WIDTH, OUTER_RADIUS_MAX};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the edge of an island may lie beyond its radius, in blocks: its
/// wobble of at most 4.5 (R391), rounded up.
pub(crate) const EDGE: i32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The squared distance across from the column (`x`, `z`) to the nearest
/// column of `area`, 0 inside it.
pub(crate) fn away_sq(area: &CellBox, x: i32, z: i32) -> i64 {
  let near_x = x.clamp(area.lo[0], area.hi[0]);
  let near_z = z.clamp(area.lo[2], area.hi[2]);
  let dx = i64::from(x) - i64::from(near_x);
  let dz = i64::from(z) - i64::from(near_z);
  dx * dx + dz * dz
}

/// The islands that come within `gap` blocks of the columns of `area`, the
/// central island among them. An island counts with its radius and `EDGE`,
/// at any height.
pub(crate) fn islands_within(
  seed: i64,
  area: &CellBox,
  gap: i32,
) -> Vec<EndIsland> {
  let reach = OUTER_RADIUS_MAX + EDGE + gap;
  let cell = |v: i32| v.div_euclid(CELL_WIDTH);
  let (x0, x1) = (cell(area.lo[0] - reach), cell(area.hi[0] + reach));
  let (z0, z1) = (cell(area.lo[2] - reach), cell(area.hi[2] + reach));
  let mut out = vec![EndIsland::CENTRAL];
  for gz in z0..=z1 {
    for gx in x0..=x1 {
      out.extend(EndIsland::in_cell(seed, gx, gz));
    }
  }
  out.retain(|island| {
    let near = i64::from(island.radius + EDGE + gap);
    away_sq(area, island.centre_x, island.centre_z) <= near * near
  });
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r600_the_distance_to_a_box_is_0_inside_and_counts_both_axes() {
    let area = CellBox::new([10, 0, 20], [30, 5, 40]);
    assert_eq!(away_sq(&area, 10, 40), 0);
    assert_eq!(away_sq(&area, 7, 30), 9);
    assert_eq!(away_sq(&area, 33, 44), 25);
  }

  #[test]
  fn r600_the_central_island_counts_with_its_edge() {
    // Its radius is 60: with the edge of 5 it reaches column 65.
    let at = |x: i32| CellBox::new([x, 0, 0], [x + 3, 0, 0]);
    let central = |x: i32, gap: i32| {
      islands_within(1, &at(x), gap).contains(&EndIsland::CENTRAL)
    };
    assert!(central(65, 0));
    assert!(!central(66, 0));
    assert!(central(73, 8));
    assert!(!central(74, 8));
  }

  #[test]
  fn r600_every_outer_island_is_found_from_the_columns_round_it() {
    let seed = 1234;
    let mut found = 0;
    for gz in -4..=4 {
      for gx in -4..=4 {
        let Some(island) = EndIsland::in_cell(seed, gx, gz) else {
          continue;
        };
        let reach = island.radius + EDGE;
        for (dx, dz) in [(reach, 0), (-reach, 0), (0, reach), (0, -reach)] {
          let (x, z) = (island.centre_x + dx, island.centre_z + dz);
          let area = CellBox::new([x, 0, z], [x, 0, z]);
          assert!(islands_within(seed, &area, 0).contains(&island));
        }
        found += 1;
      }
    }
    assert!(found > 10, "only {found} islands in 81 cells");
  }
}
