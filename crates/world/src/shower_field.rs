//! ShowerField: which clouds of the map turn to rain first (R710;
//! docs/sky_design.md, 5.1).
//!
//! Each cell of the map of the clouds has a number that says how ready it is
//! to rain. The world works it out where it is asked, from four samples of
//! noise, and never knows the map of the clouds. The renderer writes the
//! same numbers into a table for the picture (`CloudMap` in haiku_render).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{mix64, RingNoise, Rng};

use crate::cloud_layer::{CLOUD_MAP_CELLS, CLOUD_SALT, CLOUD_WIDE_WAVES};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What sets the showers of a world apart from everything else that its seed
/// decides (own value, R710).
const SHOWER_SALT: u64 = 0x5348_4F57_4552_5331;

/// The waves of the broad noise along a side of the map, some 590 blocks
/// each: where showers lie at all (APPROX, R710).
const BROAD_WAVES: usize = 7;

/// The waves of the fine noise, some 160 blocks each, which gives a shower
/// its outline (APPROX, R710).
const FINE_WAVES: usize = 26;

/// The waves of the ragged noise, some 70 blocks each, which frays the edge
/// of it (APPROX, R710).
const RAGGED_WAVES: usize = 61;

/// The share of the wide noise of the clouds beside the broad one (APPROX,
/// R710).
const WIDE_SHARE: f64 = 0.7;

/// The share of the fine noise (APPROX, R710).
const FINE_SHARE: f64 = 0.2;

/// The share of the ragged noise (APPROX, R710).
const RAGGED_SHARE: f64 = 0.16;

/// The noise that gives 0, and the noise that gives the most. Between them
/// the smooth step spreads the numbers evenly: about a tenth of the map is
/// over nine tenths of 255, and so on, so showers over three tenths of the
/// land wet three tenths of it (APPROX, R710).
const EVEN_RAMP: (f64, f64) = (-0.46, 0.46);

/// The most a cell can be ready, a full byte (structural, R123).
const READY_MOST: f64 = 255.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How ready each cell of the map of the clouds is to rain, for one world
/// (R710).
#[derive(Clone, Debug, PartialEq)]
pub struct ShowerField {
  /// The noise by which the clouds of the world lie in groups: the very
  /// first that the map of the clouds draws.
  wide: RingNoise,
  /// The noise that says where showers lie.
  broad: RingNoise,
  /// The noise of their outlines.
  fine: RingNoise,
  /// The noise of their edges.
  ragged: RingNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShowerField {
  /// The field of the world with the seed `seed`. It draws some 9,000
  /// numbers, so whoever asks often keeps it.
  pub fn of(seed: i64) -> ShowerField {
    let mut clouds = Rng::new(mix64(seed as u64 ^ CLOUD_SALT));
    let mut own = Rng::new(mix64(seed as u64 ^ SHOWER_SALT));
    ShowerField {
      wide: RingNoise::new(&mut clouds, CLOUD_WIDE_WAVES),
      broad: RingNoise::new(&mut own, BROAD_WAVES),
      fine: RingNoise::new(&mut own, FINE_WAVES),
      ragged: RingNoise::new(&mut own, RAGGED_WAVES),
    }
  }

  /// How ready the cell `(ix, iz)` of the map is to rain, `ix` counted to
  /// the east and `iz` to the south, from 0 for the last to 255 for the
  /// first. Any cell may be asked for, since the map repeats.
  pub fn ready(&self, ix: i64, iz: i64) -> u8 {
    let mask = CLOUD_MAP_CELLS as i64 - 1;
    let share =
      |cell: i64| ((cell & mask) as f64 + 0.5) / CLOUD_MAP_CELLS as f64;
    let (x, z) = (share(ix), share(iz));
    let noise = self.broad.sample(x, z)
      + WIDE_SHARE * self.wide.sample(x, z)
      + FINE_SHARE * self.fine.sample(x, z)
      + RAGGED_SHARE * self.ragged.sample(x, z);
    let (from, to) = EVEN_RAMP;
    let t = ((noise - from) / (to - from)).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t) * READY_MOST).round() as u8
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_readiness_is_that_of_the_drawing_tool() {
    let cells = [
      (0, 0),
      (1, 0),
      (0, 1),
      (100, 200),
      (511, 37),
      (1_023, 1_023),
      (-1, 5),
    ];
    for (seed, want) in [
      (2_026, [124, 118, 122, 0, 20, 131, 127]),
      (1, [132, 137, 136, 7, 8, 123, 150]),
      (-7, [125, 123, 122, 138, 81, 130, 108]),
      (587, [126, 126, 123, 222, 177, 129, 116]),
    ] {
      let field = ShowerField::of(seed);
      let got = cells.map(|(ix, iz)| field.ready(ix, iz));
      assert_eq!(got, want, "the seed {seed}");
    }
  }

  #[test]
  fn r710_the_field_repeats_with_the_map() {
    let field = ShowerField::of(99);
    let side = CLOUD_MAP_CELLS as i64;
    for (ix, iz) in [(0, 0), (17, 900), (1_023, 4)] {
      let own = field.ready(ix, iz);
      assert_eq!(field.ready(ix - side, iz + 5 * side), own);
      assert_eq!(field.ready(ix + 3 * side, iz - side), own);
    }
  }

  #[test]
  fn r710_the_readiness_is_spread_evenly_over_the_land() {
    // Every 8th cell each way, over six worlds.
    let mut tenths = [0_u32; 10];
    let mut cells = 0;
    for seed in 0..6 {
      let field = ShowerField::of(seed);
      for iz in (0..CLOUD_MAP_CELLS as i64).step_by(8) {
        for ix in (0..CLOUD_MAP_CELLS as i64).step_by(8) {
          let tenth = usize::from(field.ready(ix, iz)) * 10 / 256;
          tenths[tenth] += 1;
          cells += 1;
        }
      }
    }
    for (tenth, count) in tenths.into_iter().enumerate() {
      let share = f64::from(count) / f64::from(cells);
      assert!((0.04..0.20).contains(&share), "{share} in tenth {tenth}");
    }
  }
}
