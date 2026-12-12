//! The ring points of the 128 stronghold sites (design 5, R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{ChunkPos, Rng};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sites in each of the eight rings (design 5: 128 sites in 8 rings).
///
/// APPROX: the spec gives the total, the number of rings and the two end
/// radii, not the count of each ring; the counts are the owner's brief
/// of R529 and add up to 128.
pub(crate) const RING_COUNTS: [u32; 8] = [3, 6, 10, 15, 21, 28, 36, 9];

/// The number of sites (design 5).
pub(crate) const SITE_COUNT: usize = 128;

/// The inner radius of ring 0, in cells (design 5).
const FIRST_INNER: f64 = 1280.0;

/// The distance between the inner radii of two rings, in cells.
const RING_STEP: f64 = 3072.0;

/// The width of one ring's band, in cells: ring 0 runs from 1,280 to
/// 2,816 and the last ring ends at 24,320 (design 5).
const RING_WIDTH: f64 = 1536.0;

/// Salt of the start angle of each ring (R529).
const START_SALT: u64 = 71_000;

/// Salt of the radius of each site (R529).
const RADIUS_SALT: u64 = 71_100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The ring, 0 to 7, that site `index` belongs to.
///
/// # Panics
///
/// When `index` is not below `SITE_COUNT`.
pub(crate) fn ring_of(index: usize) -> usize {
  ring_and_place(index).0
}

/// The ring of site `index` and its place in that ring.
fn ring_and_place(index: usize) -> (usize, usize) {
  assert!(index < SITE_COUNT, "site index {index} is not below 128");
  let mut left = index;
  for (ring, &count) in RING_COUNTS.iter().enumerate() {
    let count = count as usize;
    if left < count {
      return (ring, left);
    }
    left -= count;
  }
  panic!("the ring counts add up to {SITE_COUNT}");
}

/// The inner and outer radius of `ring`, in cells (design 5).
pub(crate) fn ring_band(ring: usize) -> (f64, f64) {
  let inner = FIRST_INNER + RING_STEP * ring as f64;
  (inner, inner + RING_WIDTH)
}

/// The ring point of site `index` in the world with `seed`, as `(x, z)`.
///
/// Within a ring the angles are evenly spaced from a start drawn per
/// ring, and the radius is drawn per site inside the ring's band. The
/// answer depends on the seed and the index only.
///
/// # Panics
///
/// When `index` is not below `SITE_COUNT`.
pub(crate) fn ring_point(seed: i64, index: usize) -> (i32, i32) {
  let (ring, place) = ring_and_place(index);
  let ring_key = i32::try_from(ring).expect("a ring index fits i32");
  let site_key = i32::try_from(index).expect("a site index fits i32");
  let start =
    Rng::for_chunk(seed, START_SALT, ChunkPos::new(ring_key, 0))
      .next_f64()
      * TAU;
  let count = f64::from(RING_COUNTS[ring]);
  let angle = start + TAU * place as f64 / count;
  let (inner, outer) = ring_band(ring);
  let draw = Rng::for_chunk(seed, RADIUS_SALT, ChunkPos::new(site_key, 0))
    .next_f64();
  let radius = inner + (outer - inner) * draw;
  (
    (radius * angle.cos()).round() as i32,
    (radius * angle.sin()).round() as i32,
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{ring_band, ring_of, ring_point, RING_COUNTS, SITE_COUNT};

  /// The distance of `p` from the origin.
  fn radius(p: (i32, i32)) -> f64 {
    f64::from(p.0).hypot(f64::from(p.1))
  }

  #[test]
  fn r529_the_rings_hold_128_sites_in_the_given_counts() {
    assert_eq!(RING_COUNTS.iter().sum::<u32>() as usize, SITE_COUNT);
    for seed in 1..=20_i64 {
      let mut per_ring = [0_u32; 8];
      for index in 0..SITE_COUNT {
        per_ring[ring_of(index)] += 1;
        ring_point(seed, index);
      }
      assert_eq!(per_ring, RING_COUNTS);
    }
  }

  #[test]
  fn r529_each_site_lies_in_the_band_of_its_ring() {
    for seed in 1..=20_i64 {
      for index in 0..SITE_COUNT {
        let (inner, outer) = ring_band(ring_of(index));
        let r = radius(ring_point(seed, index));
        // The point is rounded to whole cells.
        assert!(
          (inner - 1.5..=outer + 1.5).contains(&r),
          "seed {seed} site {index}: {r} not in {inner}..{outer}"
        );
      }
    }
  }

  #[test]
  fn r529_the_bands_run_from_1280_to_24320() {
    assert_eq!(ring_band(0).0, 1280.0);
    assert_eq!(ring_band(0).1, 2816.0);
    assert_eq!(ring_band(7).1, 24_320.0);
  }

  #[test]
  fn r529_ring_points_are_fixed_by_the_seed() {
    for index in 0..SITE_COUNT {
      assert_eq!(ring_point(9, index), ring_point(9, index));
    }
    assert_ne!(ring_point(9, 5), ring_point(10, 5));
  }

  #[test]
  fn r529_the_sites_of_a_ring_are_spread_around_it() {
    // Six sites of ring 1 spaced by 60 degrees: no two are close.
    let pts: Vec<(i32, i32)> = (3..9).map(|i| ring_point(4, i)).collect();
    for a in 0..pts.len() {
      for b in (a + 1)..pts.len() {
        let d = f64::from(pts[a].0 - pts[b].0)
          .hypot(f64::from(pts[a].1 - pts[b].1));
        assert!(d > 1000.0, "sites {a} and {b} only {d} apart");
      }
    }
  }
}
