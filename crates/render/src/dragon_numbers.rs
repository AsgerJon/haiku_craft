//! The curves and the noise that the mesh of the dragon is worked out with
//! (docs/dragon_design.md, 23; R649). `look/mesh.py` has the same ones, and
//! `shaders/dragon.wgsl` the same noise.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What the three whole numbers of `hashed` and its seed are multiplied by:
/// odd numbers of which about half the bits are set (own tunable, R649).
const SPREAD: [u32; 4] =
  [0x8DA6_B343, 0xD816_3841, 0xCB1A_B31F, 0x9E37_79B9];

/// The two multipliers with which `hashed` stirs its bits (own tunable,
/// R649).
const STIR: [u32; 2] = [0x2C1B_3C6D, 0x297A_2D39];

/// The number of values that `hashed` can give, 2 to the 24 (structural).
const STEPS: f64 = 16_777_216.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far `x` has come on a soft way from `from` to `to`, 0 to 1.
pub(crate) fn soft(from: f64, to: f64, x: f64) -> f64 {
  let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
  t * t * (3.0 - 2.0 * t)
}

/// A bell of height 1 over `at`, `wide` broad.
pub(crate) fn bell(x: f64, at: f64, wide: f64) -> f64 {
  let far = (x - at) / wide;
  (-far * far).exp()
}

/// The value at the share `share` of the way from `a` to `b`.
pub(crate) fn between(a: f64, b: f64, share: f64) -> f64 {
  a + (b - a) * share
}

/// The place `k` of `count` places that are evenly spread from `from` to
/// `to`.
pub(crate) fn spread(from: f64, to: f64, k: usize, count: usize) -> f64 {
  between(from, to, k as f64 / (count - 1) as f64)
}

/// `v` made 1 long, or as it is when it has no length.
pub(crate) fn unit(v: Vec3) -> Vec3 {
  let long = v.length();
  if long > 1e-12 {
    v * (1.0 / long)
  } else {
    v
  }
}

/// The height at `x` of a soft curve through the points of the places `xs`
/// and the heights `ys`, which goes over none of them. Before the first and
/// after the last one it is level.
///
/// # Panics
///
/// When there are fewer than two points, or not a height for each place.
pub(crate) fn table(xs: &[f64], ys: &[f64], x: f64) -> f64 {
  assert!(xs.len() > 1 && xs.len() == ys.len(), "a height for each place");
  let last = xs.len() - 2;
  let step = |k: usize| (ys[k + 1] - ys[k]) / (xs[k + 1] - xs[k]);
  // How steep it is at a point: between the steps on both sides, and level
  // where they go opposite ways.
  let slope = |k: usize| {
    if k == 0 {
      return step(0);
    }
    if k > last {
      return step(last);
    }
    let (a, b) = (step(k - 1), step(k));
    if a * b <= 0.0 {
      0.0
    } else {
      2.0 * a * b / (a + b)
    }
  };
  let above = xs.iter().take_while(|place| **place <= x).count();
  let k = above.saturating_sub(1).min(last);
  let wide = xs[k + 1] - xs[k];
  let t = ((x - xs[k]) / wide).clamp(0.0, 1.0);
  let (t2, t3) = (t * t, t * t * t);
  (2.0 * t3 - 3.0 * t2 + 1.0) * ys[k]
    + (t3 - 2.0 * t2 + t) * wide * slope(k)
    + (3.0 * t2 - 2.0 * t3) * ys[k + 1]
    + (t3 - t2) * wide * slope(k + 1)
}

/// The point at the share `share` of a smooth curve through all of `points`,
/// which are evenly spread over it.
///
/// # Panics
///
/// When there are fewer than two points.
pub(crate) fn curve(points: &[(f64, f64)], share: f64) -> (f64, f64) {
  assert!(points.len() > 1, "a curve needs two points");
  let last = points.len() - 1;
  let x = share.clamp(0.0, 1.0) * last as f64;
  let k = (x as usize).min(last - 1);
  let f = x - k as f64;
  let (from, to) = (points[k], points[k + 1]);
  // Beyond its ends the curve goes straight on.
  let before = if k == 0 {
    (2.0 * from.0 - to.0, 2.0 * from.1 - to.1)
  } else {
    points[k - 1]
  };
  let after = if k + 2 > last {
    (2.0 * to.0 - from.0, 2.0 * to.1 - from.1)
  } else {
    points[k + 2]
  };
  let part = |a: f64, b: f64, c: f64, d: f64| {
    0.5
      * (2.0 * b
        + (c - a) * f
        + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f
        + (3.0 * b - a - 3.0 * c + d) * f * f * f)
  };
  (
    part(before.0, from.0, to.0, after.0),
    part(before.1, from.1, to.1, after.1),
  )
}

/// A number from 0 to 1 for three whole numbers, the same for the same ones.
pub(crate) fn hashed(at: [i32; 3], seed: u32) -> f64 {
  let mut bits = seed.wrapping_mul(SPREAD[3]);
  for (part, by) in at.into_iter().zip(SPREAD) {
    bits ^= (part as u32).wrapping_mul(by);
  }
  bits = (bits ^ (bits >> 15)).wrapping_mul(STIR[0]);
  bits = (bits ^ (bits >> 12)).wrapping_mul(STIR[1]);
  bits ^= bits >> 15;
  f64::from(bits >> 8) / STEPS
}

/// Soft noise from 0 to 1 over a plane, with a hill or a hollow each unit.
pub(crate) fn noise(x: f64, y: f64, seed: u32) -> f64 {
  let (i, j) = (x.floor(), y.floor());
  let ease = |f: f64| f * f * (3.0 - 2.0 * f);
  let (f, g) = (ease(x - i), ease(y - j));
  let at = |a: i32, b: i32| hashed([i as i32 + a, j as i32 + b, 0], seed);
  let low = between(at(0, 0), at(1, 0), f);
  let high = between(at(0, 1), at(1, 1), f);
  between(low, high, g)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r649_the_noise_is_that_of_the_model() {
    // Worked out by `look/figures.py`.
    for (at, seed, want) in [
      ([0, 0, 0], 0, 0.0),
      ([1, 2, 3], 4, 0.148_189_545),
      ([-5, 7, -11], 21, 0.874_138_713),
      ([170, -3, 0], 2, 0.605_646_133),
    ] {
      let got = hashed(at, seed);
      assert!((got - want).abs() < 1e-8, "{at:?}: {got}");
    }
    for (x, y, seed, want) in [
      (0.25, 0.5, 1, 0.283_584_662),
      (-3.7, 12.1, 4, 0.251_117_015),
      (40.5, 9.25, 7, 0.717_015_129),
    ] {
      let got = noise(x, y, seed);
      assert!((got - want).abs() < 1e-8, "{x}, {y}: {got}");
    }
  }

  #[test]
  fn r649_a_curve_goes_through_its_points_and_a_table_over_none() {
    let points = [(0.0, 1.0), (2.0, 3.0), (3.0, 0.0), (7.0, 1.0)];
    for (k, point) in points.iter().enumerate() {
      let got = curve(&points, k as f64 / 3.0);
      let off = (got.0 - point.0).abs() + (got.1 - point.1).abs();
      assert!(off < 1e-9, "{got:?} is not {point:?}");
    }
    let (xs, ys) = ([0.0, 1.0, 3.0, 4.0], [1.0, 2.0, 2.0, 0.5]);
    for (x, y) in xs.iter().zip(&ys) {
      assert!((table(&xs, &ys, *x) - y).abs() < 1e-12);
    }
    for k in 0..=100 {
      let y = table(&xs, &ys, f64::from(k) * 0.05 - 0.5);
      assert!((0.5..=2.0).contains(&y), "{y}");
    }
    assert!((table(&xs, &ys, 2.0) - 2.0).abs() < 1e-12, "level");
  }
}
