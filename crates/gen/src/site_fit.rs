//! The fit of a stronghold site to the land (design 7.2 and 8.5, R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_core::DimensionHeights;

use crate::site_ring::ring_point;
use crate::stronghold_site::{StrongholdSite, TOP_RISE};
use crate::terrain_shaper::SEA_LEVEL;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the side of the plaza: it is 53 cells wide (design 7.1).
pub(crate) const PLAZA_HALF: i32 = 26;

/// The distance between two offsets of the search and between two
/// samples under a plaza, in cells (APPROX: the spec gives only the
/// reach of 96 cells; a coarse grid keeps the search affordable).
const GRID_STEP: i32 = 8;

/// The farthest the search moves a site, in cells (design 7.2).
const REACH: i32 = 96;

/// The largest difference between the highest and the lowest sample of
/// a plaza that still counts as fairly level (APPROX: the spec gives no
/// figure).
pub(crate) const MAX_RELIEF: i32 = 6;

/// How far above the sea surface the plaza stands on piers (design 7.2).
pub(crate) const PIER_RISE: i32 = 3;

/// The extra cells of height a site needs beyond its box (APPROX).
///
/// The spec says five levels need 97 cells between the surface and the
/// bottom of the world. The box built here needs 93 (from the plaza
/// layer down to the lowest bedrock layer), so the other 4 are kept as a
/// margin, and the rule of 8.5 reads: levels fit when the plaza level
/// minus the need is not below the bottom of the world.
const FIT_MARGIN: i32 = 4;

/// The need of five levels, in cells below the plaza level (design 8.5).
const NEED_FIVE: i32 = 93 + FIT_MARGIN;

/// The least number of levels a stronghold has (design 8.5).
const LEVELS_MIN: u8 = 3;

/// The most levels a stronghold has (design 8.1: five levels).
const LEVELS_MAX: u8 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The largest number of levels, 3 to 5, that fits with the plaza at
/// level `g` above the world's bottom layer `min_y` (design 8.5).
///
/// The levels left out are the upper ones, so each level drops 12 cells
/// from the need of five.
///
/// # Panics
///
/// When not even three levels fit.
pub(crate) fn levels_that_fit(g: i32, min_y: i32) -> u8 {
  for n in (LEVELS_MIN..=LEVELS_MAX).rev() {
    let need = NEED_FIVE - 12 * i32::from(LEVELS_MAX - n);
    if g - need >= min_y {
      return n;
    }
  }
  panic!("a plaza at {g} leaves no room for three levels above {min_y}");
}

/// The offsets of the search, nearest first, as `(dx, dz)`.
///
/// Every multiple of the grid step within the reach, ordered by
/// distance, then by `dz`, then by `dx`, so the order is fixed.
pub(crate) fn search_offsets() -> Vec<(i32, i32)> {
  let n = REACH / GRID_STEP;
  let mut out = Vec::new();
  for j in -n..=n {
    for i in -n..=n {
      let (dx, dz) = (i * GRID_STEP, j * GRID_STEP);
      if dx * dx + dz * dz <= REACH * REACH {
        out.push((dx, dz));
      }
    }
  }
  out.sort_by_key(|&(dx, dz)| (dx * dx + dz * dz, dz, dx));
  out
}

/// The sample columns of a plaza centred at `(cx, cz)`: every multiple
/// of the grid step that lies under it, as `(x, z)`.
fn sample_columns(cx: i32, cz: i32) -> Vec<(i32, i32)> {
  let first = |c: i32| (c - PLAZA_HALF).div_euclid(GRID_STEP) * GRID_STEP;
  let mut out = Vec::new();
  let mut z = first(cz);
  while z <= cz + PLAZA_HALF {
    let mut x = first(cx);
    while x <= cx + PLAZA_HALF {
      if x >= cx - PLAZA_HALF && z >= cz - PLAZA_HALF {
        out.push((x, z));
      }
      x += GRID_STEP;
    }
    z += GRID_STEP;
  }
  out
}

/// The stronghold site `index` of the world with `seed`, fitted to the
/// land read through `surface` (design 7.2).
///
/// From the ring point the search runs outward through `search_offsets`
/// and takes the first centre where every sample under the 53 by 53
/// plaza lies above sea level and the samples differ by at most
/// `MAX_RELIEF`; G is the median sample plus one. APPROX: when no centre
/// is fairly level, a second search takes the first centre that is dry
/// only, since the spec says the ground under the plaza is levelled by
/// cutting and filling and says piers only for water. The second search
/// puts no cap on the relief: the spec gives none, and the samples under
/// one plaza of a world's terrain differ by well under 100 cells. The
/// writer cuts the high ground away down to G and fills the low ground
/// up to it, so a very rough site becomes a deep pit or a tall mound;
/// the lead may add a cap (a spread of at most about 40, then piers or
/// the least rough centre) if that looks wrong. A centre whose least tower
/// would rise above the top of the world (`g + TOP_RISE` over the
/// Overworld's highest cell) passes neither search; the tower of every other
/// one fills the height that is left (R627). When no centre is
/// dry either, the plaza stands on piers at the ring point itself, three
/// cells above the sea surface.
///
/// Cost: each sample is one call of `surface` (a column of density
/// evaluations). Samples are shared between centres, so a site costs at
/// most about 1,000 columns, usually far fewer since a centre is dropped
/// at its first bad sample.
///
/// # Panics
///
/// When `index` is not a site index, or no level count fits.
pub(crate) fn fit_site(
  seed: i64,
  index: usize,
  surface: &dyn Fn(i32, i32) -> i32,
) -> StrongholdSite {
  let ring = ring_point(seed, index);
  let site_index = u32::try_from(index).expect("a site index fits u32");
  let mut memo: HashMap<(i32, i32), i32> = HashMap::new();
  let mut sample = |x: i32, z: i32| -> i32 {
    *memo.entry((x, z)).or_insert_with(|| surface(x, z))
  };
  let min_y = DimensionHeights::OVERWORLD.min_y;
  let max_y = DimensionHeights::OVERWORLD.max_y();
  for level_only in [true, false] {
    for (dx, dz) in search_offsets() {
      let (cx, cz) = (ring.0 + dx, ring.1 + dz);
      let mut heights = Vec::new();
      let (mut low, mut high) = (i32::MAX, i32::MIN);
      let mut ok = true;
      for (x, z) in sample_columns(cx, cz) {
        let h = sample(x, z);
        low = low.min(h);
        high = high.max(h);
        if h <= SEA_LEVEL || (level_only && high - low > MAX_RELIEF) {
          ok = false;
          break;
        }
        heights.push(h);
      }
      if !ok {
        continue;
      }
      heights.sort_unstable();
      let g = heights[heights.len() / 2] + 1;
      if g + TOP_RISE > max_y {
        continue;
      }
      return StrongholdSite {
        seed,
        index: site_index,
        ring_point: ring,
        axis: (cx, cz),
        g,
        on_piers: false,
        levels: levels_that_fit(g, min_y),
        ground_low: low,
        ground_high: high,
      };
    }
  }
  let g = SEA_LEVEL + PIER_RISE;
  let (mut low, mut high) = (i32::MAX, i32::MIN);
  for (x, z) in sample_columns(ring.0, ring.1) {
    let h = sample(x, z);
    low = low.min(h);
    high = high.max(h);
  }
  StrongholdSite {
    seed,
    index: site_index,
    ring_point: ring,
    axis: ring,
    g,
    on_piers: true,
    levels: levels_that_fit(g, min_y),
    ground_low: low,
    ground_high: high,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    fit_site, levels_that_fit, sample_columns, search_offsets, MAX_RELIEF,
    PIER_RISE, PLAZA_HALF, TOP_RISE,
  };
  use haiku_core::DimensionHeights;
  use crate::noise_router::NoiseRouter;
  use crate::site_ring::ring_point;
  use crate::terrain_shaper::{TerrainShaper, SEA_LEVEL};

  /// The axis and the plaza level that the fit gave while the tower was 24
  /// high (R529), written out with the figures of that day, or `None` where
  /// it put the plaza on piers.
  fn fit_before(
    seed: i64,
    index: usize,
    surface: &dyn Fn(i32, i32) -> i32,
  ) -> Option<((i32, i32), i32)> {
    let ring = ring_point(seed, index);
    for level_only in [true, false] {
      for (dx, dz) in search_offsets() {
        let (cx, cz) = (ring.0 + dx, ring.1 + dz);
        let mut heights: Vec<i32> = sample_columns(cx, cz)
          .into_iter()
          .map(|(x, z)| surface(x, z))
          .collect();
        heights.sort_unstable();
        let (low, high) = (heights[0], heights[heights.len() - 1]);
        let g = heights[heights.len() / 2] + 1;
        let rough = level_only && high - low > 6;
        if low > 63 && !rough && g + 24 <= 319 {
          return Some(((cx, cz), g));
        }
      }
    }
    None
  }

  #[test]
  fn r627_no_site_has_moved_since_the_tower_was_24_high() {
    assert_eq!(TOP_RISE, 24, "the least height of the tower");
    let shaper = TerrainShaper::new();
    for seed in [5, 11, 404] {
      let router = NoiseRouter::new(seed);
      let land = |x: i32, z: i32| shaper.preliminary_surface(&router, x, z);
      // A land so high that the top of the world decides.
      let peaks = |x: i32, z: i32| {
        286 + (x.div_euclid(40) * 7 + z.div_euclid(40) * 5).rem_euclid(24)
      };
      let fields: [&dyn Fn(i32, i32) -> i32; 2] = [&land, &peaks];
      for (index, field) in (0..6).flat_map(|i| fields.map(|f| (i, f))) {
        let site = fit_site(seed, index, field);
        match fit_before(seed, index, field) {
          Some(before) => assert_eq!((site.axis, site.g), before),
          None => assert!(site.on_piers, "seed {seed} site {index}"),
        }
        assert_eq!(site.levels, levels_that_fit(site.g, -64));
      }
    }
  }

  #[test]
  fn r529_the_search_starts_at_the_ring_point_and_stays_in_reach() {
    let offsets = search_offsets();
    assert_eq!(offsets[0], (0, 0));
    assert!(offsets.iter().all(|&(x, z)| x * x + z * z <= 96 * 96));
    assert!(offsets.windows(2).all(|w| {
      let d = |o: (i32, i32)| o.0 * o.0 + o.1 * o.1;
      d(w[0]) <= d(w[1])
    }));
    assert!(offsets.contains(&(96, 0)));
    assert!(offsets.len() > 400);
  }

  #[test]
  fn r529_the_samples_lie_under_the_plaza() {
    for (cx, cz) in [(0, 0), (-13, 7), (1001, -3)] {
      let cols = sample_columns(cx, cz);
      assert!(cols.len() >= 36);
      for (x, z) in cols {
        assert!((x - cx).abs() <= PLAZA_HALF);
        assert!((z - cz).abs() <= PLAZA_HALF);
        assert_eq!((x.rem_euclid(8), z.rem_euclid(8)), (0, 0));
      }
    }
  }

  #[test]
  fn r529_flat_dry_land_keeps_the_ring_point() {
    let site = fit_site(3, 10, &|_, _| 80);
    assert_eq!(site.axis, ring_point(3, 10));
    assert_eq!(site.g, 81);
    assert!(!site.on_piers);
    assert_eq!(site.levels, 5);
  }

  #[test]
  fn r529_a_bump_moves_the_site_to_the_nearest_level_ground() {
    // Land is flat except a spike of 20 at the ring point's column.
    let ring = ring_point(4, 20);
    let site = fit_site(4, 20, &|x, z| {
      if (x - ring.0).abs() < 40 && (z - ring.1).abs() < 40 {
        80 + (x + z).rem_euclid(30)
      } else {
        90
      }
    });
    assert!(!site.on_piers);
    assert_ne!(site.axis, ring);
    let d = f64::from(site.axis.0 - ring.0)
      .hypot(f64::from(site.axis.1 - ring.1));
    assert!(d <= 96.0, "moved {d}");
    assert_eq!(site.g, 91);
    assert!(site.ground_high - site.ground_low <= MAX_RELIEF);
  }

  #[test]
  fn r529_rough_dry_land_is_levelled_and_not_put_on_piers() {
    // Dry everywhere, but a steep slope: no centre is fairly level.
    let site = fit_site(6, 40, &|x, z| 90 + (x.rem_euclid(24) * 3) + z % 5);
    assert!(!site.on_piers);
    assert_eq!(site.axis, ring_point(6, 40), "the ring point is dry");
    assert!(site.ground_high - site.ground_low > MAX_RELIEF);
    assert!(site.g > SEA_LEVEL);
  }

  #[test]
  fn r529_a_tower_that_would_pierce_the_sky_is_not_built_there() {
    let top = DimensionHeights::OVERWORLD.max_y();
    // Dry land so high that every plaza's tower would stand over the
    // top of the world: no centre passes, so the plaza stands on piers.
    let high = fit_site(7, 12, &|_, _| top);
    assert!(high.on_piers);
    // Just low enough: the tower's crown fires reach the top cell.
    let ok = fit_site(7, 12, &|_, _| top - TOP_RISE - 1);
    assert!(!ok.on_piers);
    assert_eq!(ok.g + TOP_RISE, top);
  }

  #[test]
  fn r529_very_rough_dry_land_keeps_the_median_and_wide_relief() {
    // A steep land that differs by 90 cells under one plaza: the second
    // search takes it (no cap on relief, APPROX) and G is the median.
    let site = fit_site(6, 41, &|x, _| 70 + (x.rem_euclid(48) * 2));
    assert!(!site.on_piers);
    assert!(site.ground_high - site.ground_low >= 60);
    assert!(site.g > site.ground_low && site.g <= site.ground_high + 1);
  }

  #[test]
  fn r529_water_everywhere_puts_the_plaza_on_piers() {
    let site = fit_site(5, 30, &|_, _| SEA_LEVEL - 20);
    assert!(site.on_piers);
    assert_eq!(site.axis, ring_point(5, 30));
    assert_eq!(site.g, SEA_LEVEL + PIER_RISE);
    assert_eq!(site.ground_high, SEA_LEVEL - 20);
  }

  #[test]
  fn r529_a_site_reads_at_most_1000_columns() {
    use std::cell::RefCell;
    use std::collections::HashSet;
    // The worst land for the search: water everywhere, so that every
    // centre fails at its first sample, then dry but never level.
    let fields: [fn(i32, i32) -> i32; 3] = [
      |_, _| SEA_LEVEL - 10,
      |x, z| {
        90 + (x.div_euclid(8) * 7 + z.div_euclid(8) * 13).rem_euclid(30)
      },
      |x, z| {
        if (x.div_euclid(8) + z.div_euclid(8)) % 5 == 0 {
          SEA_LEVEL - 3
        } else {
          80
        }
      },
    ];
    for field in fields {
      let seen = RefCell::new(HashSet::new());
      fit_site(8, 70, &|x, z| {
        seen.borrow_mut().insert((x, z));
        field(x, z)
      });
      let columns = seen.borrow().len();
      assert!(columns <= 1000, "{columns} columns");
    }
  }

  #[test]
  fn r529_levels_follow_the_height_that_is_left() {
    assert_eq!(levels_that_fit(70, -64), 5);
    assert_eq!(levels_that_fit(33, -64), 5);
    assert_eq!(levels_that_fit(32, -64), 4);
    assert_eq!(levels_that_fit(21, -64), 4);
    assert_eq!(levels_that_fit(20, -64), 3);
    assert_eq!(levels_that_fit(9, -64), 3);
  }

  #[test]
  #[should_panic(expected = "no room for three levels")]
  fn r529_too_little_height_is_refused() {
    levels_that_fit(8, -64);
  }
}
