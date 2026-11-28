//! GradientNoise: one seeded noise octave (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_1_SQRT_2;

use crate::{Rng, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lattice cells before the gradient pattern repeats, per axis.
///
/// Own value under the APPROX rule of architecture section 1 (Spec
/// 2.2 noise is our own equivalent, recorded in the crate README): a
/// period of 256 cells.
const LATTICE: usize = 256;

/// Mask taking a lattice coordinate into 0..LATTICE.
///
/// Follows from `LATTICE` (APPROX, architecture section 1).
const LATTICE_MASK: i64 = LATTICE as i64 - 1;

/// Length of the doubled permutation table, so `p[p[x] + y]` never
/// needs a wrap.
///
/// Follows from `LATTICE` (APPROX, architecture section 1).
const PERM_LEN: usize = 2 * LATTICE;

/// Unit gradients of the 2D field, eight compass directions.
///
/// Own choice under the APPROX rule of architecture section 1.
const GRADIENTS_2: [(f64, f64); 8] = [
  (1.0, 0.0),
  (-1.0, 0.0),
  (0.0, 1.0),
  (0.0, -1.0),
  (FRAC_1_SQRT_2, FRAC_1_SQRT_2),
  (FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
  (-FRAC_1_SQRT_2, FRAC_1_SQRT_2),
  (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
];

/// Unit gradients of the 3D field: the twelve cube edge directions,
/// with four repeated so a 4-bit hash picks one without bias.
///
/// Own choice under the APPROX rule of architecture section 1.
const GRADIENTS_3: [(f64, f64, f64); 16] = [
  (FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0),
  (-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0),
  (FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0),
  (-FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0),
  (FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2),
  (-FRAC_1_SQRT_2, 0.0, FRAC_1_SQRT_2),
  (FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2),
  (-FRAC_1_SQRT_2, 0.0, -FRAC_1_SQRT_2),
  (0.0, FRAC_1_SQRT_2, FRAC_1_SQRT_2),
  (0.0, -FRAC_1_SQRT_2, FRAC_1_SQRT_2),
  (0.0, FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
  (0.0, -FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
  (FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0),
  (-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0),
  (0.0, -FRAC_1_SQRT_2, FRAC_1_SQRT_2),
  (0.0, -FRAC_1_SQRT_2, -FRAC_1_SQRT_2),
];

/// The largest raw value of the 2D field, sqrt(2) / 2.
///
/// With unit gradients and fade weights summing to 1, the raw value
/// never exceeds the weighted distance to the cell corners, which
/// peaks at the cell centre; dividing by it maps the field into
/// [-1, 1] (APPROX, architecture section 1).
const RAW_MAX_2: f64 = FRAC_1_SQRT_2;

/// The largest raw value of the 3D field, sqrt(3) / 2 (see RAW_MAX_2).
///
/// APPROX, architecture section 1.
const RAW_MAX_3: f64 = 0.866_025_403_784_438_6;

/// Coefficient of t^5 in the quintic fade `6t^5 - 15t^4 + 10t^3`.
///
/// Own choice under the APPROX rule of architecture section 1: the
/// fade has zero first and second derivatives at 0 and 1, so the
/// blended field is smooth (Spec 2.2 asks for smooth noise).
const FADE_T5: f64 = 6.0;

/// Coefficient of t^4 in the quintic fade (see FADE_T5).
///
/// APPROX, architecture section 1.
const FADE_T4: f64 = 15.0;

/// Coefficient of t^3 in the quintic fade (see FADE_T5).
///
/// APPROX, architecture section 1.
const FADE_T3: f64 = 10.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A seeded gradient noise field in 2D and 3D, values in [-1, 1].
///
/// Our own equivalent of the spec's noise machinery (Spec 2.2, APPROX
/// under architecture section 1): gradients on an integer lattice,
/// blended with the quintic fade `6t^5 - 15t^4 + 10t^3`, so the field
/// is smooth. A random origin offset keeps the lattice off the
/// integer grid. One unit of input is one lattice cell; `OctaveNoise`
/// sets the scale.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientNoise {
  /// A permutation of 0..256, stored twice in a row.
  perm: [u8; PERM_LEN],
  /// Offset added to every input before lattice lookup.
  origin: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GradientNoise {
  /// A field drawn from `rng`: a shuffled lattice and a random origin.
  ///
  /// # Panics
  ///
  /// Never. The `u32` conversion of `i + 1` cannot fail, since that
  /// value is at most `LATTICE`, and `Rng::below(n)` returns a value
  /// below `n`, so every swap index stays inside the table.
  pub fn new(rng: &mut Rng) -> GradientNoise {
    let mut table = [0_u8; LATTICE];
    for (i, v) in table.iter_mut().enumerate() {
      *v = i as u8;
    }
    for i in (1..LATTICE).rev() {
      let bound = u32::try_from(i + 1).expect("LATTICE fits in u32");
      table.swap(i, rng.below(bound) as usize);
    }
    let mut perm = [0_u8; PERM_LEN];
    for (i, v) in perm.iter_mut().enumerate() {
      *v = table[i % LATTICE];
    }
    let span = LATTICE as f64;
    let origin = Vec3::new(
      rng.next_f64() * span,
      rng.next_f64() * span,
      rng.next_f64() * span,
    );
    GradientNoise { perm, origin }
  }

  /// The 2D field at `(x, z)`, in [-1, 1].
  ///
  /// # Panics
  ///
  /// When a coordinate is not finite.
  pub fn sample2(&self, x: f64, z: f64) -> f64 {
    let (ix, tx) = cell(x + self.origin.x);
    let (iz, tz) = cell(z + self.origin.z);
    let corner = |dx: usize, dz: usize| -> f64 {
      let h = self.perm[self.perm[ix + dx] as usize + iz + dz];
      let (gx, gz) = GRADIENTS_2[h as usize % GRADIENTS_2.len()];
      gx * (tx - dx as f64) + gz * (tz - dz as f64)
    };
    let u = fade(tx);
    let w = fade(tz);
    let near = lerp(u, corner(0, 0), corner(1, 0));
    let far = lerp(u, corner(0, 1), corner(1, 1));
    lerp(w, near, far) / RAW_MAX_2
  }

  /// The 3D field at `(x, y, z)`, in [-1, 1].
  ///
  /// # Panics
  ///
  /// When a coordinate is not finite.
  pub fn sample3(&self, x: f64, y: f64, z: f64) -> f64 {
    let (ix, tx) = cell(x + self.origin.x);
    let (iy, ty) = cell(y + self.origin.y);
    let (iz, tz) = cell(z + self.origin.z);
    let p = &self.perm;
    let corner = |dx: usize, dy: usize, dz: usize| -> f64 {
      let a = p[ix + dx] as usize + iy + dy;
      let h = p[p[a] as usize + iz + dz];
      let (gx, gy, gz) = GRADIENTS_3[h as usize % GRADIENTS_3.len()];
      gx * (tx - dx as f64) + gy * (ty - dy as f64) + gz * (tz - dz as f64)
    };
    let u = fade(tx);
    let v = fade(ty);
    let w = fade(tz);
    let low = lerp(
      v,
      lerp(u, corner(0, 0, 0), corner(1, 0, 0)),
      lerp(u, corner(0, 1, 0), corner(1, 1, 0)),
    );
    let high = lerp(
      v,
      lerp(u, corner(0, 0, 1), corner(1, 0, 1)),
      lerp(u, corner(0, 1, 1), corner(1, 1, 1)),
    );
    lerp(w, low, high) / RAW_MAX_3
  }
}

/// The lattice cell index (masked into 0..256) and the fraction.
fn cell(c: f64) -> (usize, f64) {
  assert!(c.is_finite(), "noise coordinate {c} is not finite");
  let floor = c.floor();
  ((floor as i64 & LATTICE_MASK) as usize, c - floor)
}

/// The quintic fade curve `6t^5 - 15t^4 + 10t^3`.
fn fade(t: f64) -> f64 {
  t * t * t * (t * (t * FADE_T5 - FADE_T4) + FADE_T3)
}

/// Linear blend from `a` (t 0) to `b` (t 1).
fn lerp(t: f64, a: f64, b: f64) -> f64 {
  a + t * (b - a)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Sample points per statistical test.
  const SAMPLES: usize = 40_000;

  fn field(seed: u64) -> GradientNoise {
    GradientNoise::new(&mut Rng::new(seed))
  }

  #[test]
  fn same_seed_same_field_other_seed_other_field() {
    assert_eq!(field(1), field(1));
    assert_ne!(field(1), field(2));
    let (a, b) = (field(1), field(2));
    assert_eq!(a.sample2(3.3, -7.1), field(1).sample2(3.3, -7.1));
    assert_ne!(a.sample3(3.3, 1.2, -7.1), b.sample3(3.3, 1.2, -7.1));
  }

  #[test]
  fn permutation_holds_every_value_once_per_half() {
    let n = field(3);
    let mut seen = [false; LATTICE];
    for i in 0..LATTICE {
      seen[n.perm[i] as usize] = true;
      assert_eq!(n.perm[i], n.perm[i + LATTICE]);
    }
    assert!(seen.into_iter().all(|s| s));
  }

  #[test]
  fn values_stay_in_minus_1_to_1_and_vary() {
    let n = field(4);
    let mut r = Rng::new(5);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for _ in 0..SAMPLES {
      let x = r.next_f64() * 1_000.0 - 500.0;
      let y = r.next_f64() * 1_000.0 - 500.0;
      let z = r.next_f64() * 1_000.0 - 500.0;
      for v in [n.sample2(x, z), n.sample3(x, y, z)] {
        assert!((-1.0..=1.0).contains(&v), "value {v}");
        lo = lo.min(v);
        hi = hi.max(v);
      }
    }
    assert!(lo < -0.5 && hi > 0.5, "range {lo} to {hi}");
  }

  #[test]
  fn field_is_zero_on_its_lattice() {
    let n = field(6);
    let (x, z) = (17.0 - n.origin.x, -3.0 - n.origin.z);
    assert!(n.sample2(x, z).abs() < 1.0e-9);
    let y = 40.0 - n.origin.y;
    assert!(n.sample3(x, y, z).abs() < 1.0e-9);
  }

  #[test]
  fn field_is_continuous() {
    let n = field(7);
    let mut r = Rng::new(8);
    for _ in 0..1_000 {
      let x = r.next_f64() * 100.0;
      let z = r.next_f64() * 100.0;
      let step = 1.0e-4;
      assert!((n.sample2(x, z) - n.sample2(x + step, z)).abs() < 1.0e-3);
      let (a, b) = (n.sample3(x, z, x), n.sample3(x, z + step, x));
      assert!((a - b).abs() < 1.0e-3);
    }
  }

  #[test]
  fn far_coordinates_still_sample() {
    let n = field(9);
    let v = n.sample3(29_999_999.5, -64.0, -29_999_999.5);
    assert!((-1.0..=1.0).contains(&v));
  }

  #[test]
  #[should_panic(expected = "not finite")]
  fn sample_panics_on_nan() {
    field(10).sample2(f64::NAN, 0.0);
  }
}
