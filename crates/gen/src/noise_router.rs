//! NoiseRouter: every seeded noise field of the overworld (Spec 2.2).
//!
//! Each field is our own equivalent built on haiku_core's gradient and
//! octave noise (APPROX, architecture section 1). The spec gives octave
//! counts and first wavelengths but no amplitudes, so each later octave
//! has half the amplitude of the one before it (APPROX).
//!
//! The Large Biomes stretch of the climate wavelengths (L453) is absent
//! with the world presets (decision R43).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{mix64, BlockPos, OctaveNoise, Rng};

use crate::climate_sample::ClimateSample;
use crate::terrain_shaper::SEA_LEVEL;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Horizontal scale of the five climate fields: one quarter (L445).
const CLIMATE_SCALE: f64 = 0.25;

/// Continentalness octave count (L448).
const CONTINENTALNESS_OCTAVES: usize = 9;

/// Continentalness first wavelength in noise units, 2^9 (L448).
const CONTINENTALNESS_WAVELENGTH: f64 = 512.0;

/// Erosion octave count (L449).
const EROSION_OCTAVES: usize = 5;

/// Erosion first wavelength in noise units, 2^9 (L449).
const EROSION_WAVELENGTH: f64 = 512.0;

/// Ridges octave count (L450).
const RIDGES_OCTAVES: usize = 6;

/// Ridges first wavelength in noise units, 2^7 (L450).
const RIDGES_WAVELENGTH: f64 = 128.0;

/// Temperature octave count (L451).
const TEMPERATURE_OCTAVES: usize = 6;

/// Temperature first wavelength in noise units, 2^10 (L451).
const TEMPERATURE_WAVELENGTH: f64 = 1024.0;

/// Humidity (vegetation) octave count (L452).
const HUMIDITY_OCTAVES: usize = 6;

/// Humidity first wavelength in noise units, 2^8 (L452).
const HUMIDITY_WAVELENGTH: f64 = 256.0;

/// Jagged noise octave count (L458).
const JAGGED_OCTAVES: usize = 16;

/// Jagged noise first wavelength in blocks (L458, APPROX reading of
/// "sampled 1500 times wider horizontally").
const JAGGED_WAVELENGTH: f64 = 1500.0;

/// Fine 3D base noise octave count (APPROX, L459 gives no count). Two,
/// not four: the finer octaves made a busy foreground of 1 and 2 block
/// steps (R145).
const BASE_OCTAVES: usize = 2;

/// The largest value of the 3D base noise, up or down: the sum of the
/// amplitudes of its octaves, 1 and 1/2 (R657).
pub(crate) const BASE_NOISE_LIMIT: f64 = 1.5;

/// First-octave wavelength of the 3D base noise, in noise units. With the
/// horizontal scale of 0.25 that is 32 blocks across, and 64 blocks up
/// with the vertical scale of 0.125. At 1.0 (4 blocks across) the noise
/// made the surface jump about 3 blocks per block (R145). APPROX: the
/// spec gives the scales and factors but not this mapping.
const BASE_WAVELENGTH: f64 = 8.0;

/// Horizontal scale of the 3D base noise (L459).
const BASE_SCALE_XZ: f64 = 0.25;

/// Vertical scale of the 3D base noise (L459).
const BASE_SCALE_Y: f64 = 0.125;

/// Octave count of each patch noise (own tunable, R90).
const PATCH_OCTAVES: usize = 2;

/// Wavelength of each patch noise in blocks (own tunable, R90).
const PATCH_WAVELENGTH: f64 = 64.0;

/// Octave count and wavelength of the frozen patch noise (APPROX,
/// L613 names the patches without a size).
const FROZEN_OCTAVES: usize = 2;

/// Wavelength of the frozen patch noise in blocks (own tunable, R90).
const FROZEN_WAVELENGTH: f64 = 64.0;

/// Wavelength of the offset warp noises in blocks (APPROX, L442).
const WARP_WAVELENGTH: f64 = 64.0;

/// Amplitudes of the offset warp octaves, summing to 0.9375 (APPROX,
/// L442 "a shift of up to about a block").
const WARP_AMPLITUDES: [f64; 4] = [0.5, 0.25, 0.125, 0.0625];

/// Stream of the continentalness field (APPROX, architecture section 1).
const STREAM_CONTINENTALNESS: u64 = 1;

/// Stream of the erosion field (APPROX, architecture section 1).
const STREAM_EROSION: u64 = 2;

/// Stream of the ridges field (APPROX, architecture section 1).
const STREAM_RIDGES: u64 = 3;

/// Stream of the temperature field (APPROX, architecture section 1).
const STREAM_TEMPERATURE: u64 = 4;

/// Stream of the humidity field (APPROX, architecture section 1).
const STREAM_HUMIDITY: u64 = 5;

/// Stream of the x offset warp (APPROX, architecture section 1).
const STREAM_WARP_X: u64 = 6;

/// Stream of the z offset warp (APPROX, architecture section 1).
const STREAM_WARP_Z: u64 = 7;

/// Stream of the jagged noise (APPROX, architecture section 1).
const STREAM_JAGGED: u64 = 8;

/// Stream of the 3D base noise (APPROX, architecture section 1).
const STREAM_BASE: u64 = 9;

/// Stream of the frozen patch noise (APPROX, architecture section 1).
const STREAM_FROZEN: u64 = 13;

/// Stream of the grass count noise (APPROX, architecture section 1).
///
/// Spec 2.10.3 names no noise for the Plains grass count, so this patch
/// noise is ours.
const STREAM_GRASS: u64 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every seeded noise field of the overworld (Spec 2.2, APPROX).
///
/// Build one per world seed with `NoiseRouter::new`. Every field reads
/// world coordinates after the offset warp, so the same seed and
/// position always give the same values on any thread.
#[derive(Clone, Debug, PartialEq)]
pub struct NoiseRouter {
  /// Continentalness: ocean versus land (L448).
  continentalness: OctaveNoise,
  /// Erosion: flatness (L449).
  erosion: OctaveNoise,
  /// Ridges: the weirdness noise (L450).
  ridges: OctaveNoise,
  /// Temperature (L451).
  temperature: OctaveNoise,
  /// Humidity, the vegetation noise (L452).
  humidity: OctaveNoise,
  /// Offset warp along x, in blocks (L442).
  warp_x: OctaveNoise,
  /// Offset warp along z, in blocks (L442).
  warp_z: OctaveNoise,
  /// Jagged roughness of mountain tops (L458).
  jagged: OctaveNoise,
  /// Fine 3D base noise (L459).
  base: OctaveNoise,
  /// Frozen patch noise of the frozen temperature modifier (L613).
  frozen: OctaveNoise,
  /// Grass count patches (APPROX, Spec 2.10.3).
  grass: OctaveNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NoiseRouter {
  /// The fields of the world with `seed`.
  pub fn new(seed: i64) -> NoiseRouter {
    NoiseRouter {
      continentalness: octave_field(
        seed,
        STREAM_CONTINENTALNESS,
        CONTINENTALNESS_WAVELENGTH,
        CONTINENTALNESS_OCTAVES,
      ),
      erosion: octave_field(
        seed,
        STREAM_EROSION,
        EROSION_WAVELENGTH,
        EROSION_OCTAVES,
      ),
      ridges: octave_field(
        seed,
        STREAM_RIDGES,
        RIDGES_WAVELENGTH,
        RIDGES_OCTAVES,
      ),
      temperature: octave_field(
        seed,
        STREAM_TEMPERATURE,
        TEMPERATURE_WAVELENGTH,
        TEMPERATURE_OCTAVES,
      ),
      humidity: octave_field(
        seed,
        STREAM_HUMIDITY,
        HUMIDITY_WAVELENGTH,
        HUMIDITY_OCTAVES,
      ),
      warp_x: warp_field(seed, STREAM_WARP_X),
      warp_z: warp_field(seed, STREAM_WARP_Z),
      jagged: octave_field(
        seed,
        STREAM_JAGGED,
        JAGGED_WAVELENGTH,
        JAGGED_OCTAVES,
      ),
      base: octave_field(seed, STREAM_BASE, BASE_WAVELENGTH, BASE_OCTAVES),
      frozen: octave_field(
        seed,
        STREAM_FROZEN,
        FROZEN_WAVELENGTH,
        FROZEN_OCTAVES,
      ),
      grass: patch_field(seed, STREAM_GRASS),
    }
  }

  /// The horizontal position `(x, z)` after the offset warp (L442).
  ///
  /// Each axis moves by at most 0.9375 blocks, the sum of the warp
  /// amplitudes.
  pub fn warped(&self, x: i32, z: i32) -> (f64, f64) {
    let (fx, fz) = (f64::from(x), f64::from(z));
    (
      fx + self.warp_x.sample2(fx, fz),
      fz + self.warp_z.sample2(fx, fz),
    )
  }

  /// The five climate noises and the folded ridges for a column.
  ///
  /// The `depth` field is taken at sea level. Use `with_height` for the
  /// depth of another Y.
  pub fn column_climate(&self, x: i32, z: i32) -> ClimateSample {
    let (wx, wz) = self.warped(x, z);
    let (sx, sz) = (wx * CLIMATE_SCALE, wz * CLIMATE_SCALE);
    // Ridges are clamped to plus or minus one so the folded value
    // stays in its range (APPROX, L450).
    let ridges = self.ridges.sample2(sx, sz).clamp(-1.0, 1.0);
    ClimateSample {
      temperature: self.temperature.sample2(sx, sz),
      humidity: self.humidity.sample2(sx, sz),
      continentalness: self.continentalness.sample2(sx, sz),
      erosion: self.erosion.sample2(sx, sz),
      ridges,
      peaks_valleys: ClimateSample::fold_ridges(ridges),
      depth: 0.0,
    }
    .with_height(SEA_LEVEL)
  }

  /// The climate at a block position (Spec 2.5.1).
  pub fn climate(&self, pos: BlockPos) -> ClimateSample {
    self.column_climate(pos.x, pos.z).with_height(pos.y)
  }

  /// The jagged roughness of a column, in about -1 to 1 (L458).
  pub fn jagged(&self, x: i32, z: i32) -> f64 {
    self.column_value(&self.jagged, x, z)
  }

  /// The fine 3D base noise at a block position (L459), for the tests: the
  /// land reads it by `base_noise_in`, a column at a time.
  #[cfg(test)]
  pub fn base_noise(&self, pos: BlockPos) -> f64 {
    self.base_noise_in(self.warped(pos.x, pos.z), pos.y)
  }

  /// The fine 3D base noise at height `y` of the column whose `warped`
  /// position this is, for whoever reads many heights of one column (R657).
  pub(crate) fn base_noise_in(&self, (wx, wz): (f64, f64), y: i32) -> f64 {
    self.base.sample3(
      wx * BASE_SCALE_XZ,
      f64::from(y) * BASE_SCALE_Y,
      wz * BASE_SCALE_XZ,
    )
  }

  /// The frozen patch noise of a column (L613).
  pub fn frozen(&self, x: i32, z: i32) -> f64 {
    self.column_value(&self.frozen, x, z)
  }

  /// The grass count patch noise of a column (APPROX, Spec 2.10.3).
  pub fn grass(&self, x: i32, z: i32) -> f64 {
    self.column_value(&self.grass, x, z)
  }

  /// A two dimensional field read at the warped column `(x, z)`.
  fn column_value(&self, noise: &OctaveNoise, x: i32, z: i32) -> f64 {
    let (wx, wz) = self.warped(x, z);
    noise.sample2(wx, wz)
  }
}

/// One octave field for `stream` of the world with `seed`.
fn octave_field(
  seed: i64,
  stream: u64,
  wavelength: f64,
  octaves: usize,
) -> OctaveNoise {
  let mut rng = Rng::new(mix64((seed as u64) ^ mix64(stream)));
  OctaveNoise::new(&mut rng, wavelength, &halving(octaves))
}

/// One patch field for `stream` of the world with `seed`.
fn patch_field(seed: i64, stream: u64) -> OctaveNoise {
  octave_field(seed, stream, PATCH_WAVELENGTH, PATCH_OCTAVES)
}

/// One offset warp field for `stream` of the world with `seed`.
fn warp_field(seed: i64, stream: u64) -> OctaveNoise {
  let mut rng = Rng::new(mix64((seed as u64) ^ mix64(stream)));
  OctaveNoise::new(&mut rng, WARP_WAVELENGTH, &WARP_AMPLITUDES)
}

/// Amplitudes 1, 1/2, 1/4, and so on, `count` of them (APPROX).
fn halving(count: usize) -> Vec<f64> {
  (0..count).map(|k| 0.5_f64.powi(k as i32)).collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_2_2_same_seed_gives_the_same_fields() {
    let a = NoiseRouter::new(42);
    let b = NoiseRouter::new(42);
    assert_eq!(a, b);
    let p = BlockPos::new(-130, 70, 905);
    assert_eq!(a.climate(p), b.climate(p));
    assert_eq!(a.base_noise(p), b.base_noise(p));
    assert_eq!(a.jagged(12, -9), b.jagged(12, -9));
  }

  #[test]
  fn r657_the_limit_of_the_base_noise_is_the_sum_of_its_octaves() {
    let sum: f64 = halving(BASE_OCTAVES).iter().sum();
    assert!((sum - BASE_NOISE_LIMIT).abs() < 1e-12, "{sum}");
  }

  #[test]
  fn spec_2_2_other_seed_gives_other_fields() {
    let a = NoiseRouter::new(42);
    let b = NoiseRouter::new(43);
    assert_ne!(a, b);
    assert_ne!(a.column_climate(5, 5), b.column_climate(5, 5));
  }

  #[test]
  fn spec_2_2_1_climate_values_stay_within_their_octave_bounds() {
    let router = NoiseRouter::new(7);
    // Sum of the halving amplitudes is below 2 for every field.
    for x in (-3000..3000).step_by(97) {
      let c = router.column_climate(x, x / 3);
      for v in [c.temperature, c.humidity, c.continentalness] {
        assert!(v.abs() <= 2.0, "value {v}");
      }
      assert!(c.erosion.abs() <= 2.0, "erosion {}", c.erosion);
      assert!(c.ridges.abs() <= 2.0, "ridges {}", c.ridges);
      assert!(c.peaks_valleys >= -1.0 - 1e-9);
      assert!(c.peaks_valleys <= 1.0 + 1e-9);
    }
  }

  #[test]
  fn spec_2_2_1_climate_fields_vary_over_space() {
    let router = NoiseRouter::new(9);
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    for x in (-8000..8000).step_by(211) {
      let v = router.column_climate(x, -x).continentalness;
      lo = lo.min(v);
      hi = hi.max(v);
    }
    assert!(hi - lo > 0.5, "range {lo} to {hi}");
  }

  #[test]
  fn spec_2_2_1_climate_depth_is_taken_at_height() {
    let router = NoiseRouter::new(3);
    let c = router.climate(BlockPos::new(4, -60, 4));
    assert!((c.depth - 1.1).abs() < 0.01);
    assert_eq!(c, router.column_climate(4, 4).with_height(-60));
  }

  #[test]
  fn spec_2_2_warp_moves_each_axis_by_under_a_block() {
    let router = NoiseRouter::new(5);
    for x in (-500..500).step_by(37) {
      let (wx, wz) = router.warped(x, -x);
      assert!((wx - f64::from(x)).abs() <= 0.9375 + 1e-9);
      assert!((wz + f64::from(x)).abs() <= 0.9375 + 1e-9);
    }
  }
}
