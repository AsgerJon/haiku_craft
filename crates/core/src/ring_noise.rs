//! RingNoise: smooth noise over a square that joins itself at its edges
//! (R587). The clouds are drawn from it, and by it the world knows where it
//! rains (R710).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The factors of the fade curve `6t^5 - 15t^4 + 10t^3`, the one of
/// `GradientNoise`: flat at both ends, so the noise has no
/// crease (APPROX, R587).
const FADE: (f64, f64, f64) = (6.0, 15.0, 10.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One field of smooth noise that repeats without a seam (APPROX, R587).
///
/// `GradientNoise` repeats after 256 waves, which no map of the clouds can
/// hold. Here the caller picks the count of waves along a side
/// of the square, and the last wave leads back into the first. The values
/// lie in -1 to 1, most of them near 0.
#[derive(Clone, Debug, PartialEq)]
pub struct RingNoise {
  /// The waves along each side of the square.
  waves: usize,
  /// The slope of the field at each corner of the waves, row by row.
  slopes: Vec<(f64, f64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RingNoise {
  /// A field of `waves` by `waves` waves, drawn from `rng`.
  ///
  /// # Panics
  ///
  /// When `waves` is 0.
  pub fn new(rng: &mut Rng, waves: usize) -> RingNoise {
    assert!(waves > 0, "the noise needs at least one wave");
    let slopes = (0..waves * waves)
      .map(|_| {
        let x = rng.next_f64() * 2.0 - 1.0;
        let z = rng.next_f64() * 2.0 - 1.0;
        (x, z)
      })
      .collect();
    RingNoise { waves, slopes }
  }

  /// The field at `(x, z)`, each the share of the way along a side of the
  /// square, from 0 to 1. The field at 1 is the field at 0.
  pub fn sample(&self, x: f64, z: f64) -> f64 {
    let (ix, tx) = self.wave(x);
    let (iz, tz) = self.wave(z);
    let corner = |dx: usize, dz: usize| -> f64 {
      let row = (iz + dz) % self.waves;
      let column = (ix + dx) % self.waves;
      let (sx, sz) = self.slopes[row * self.waves + column];
      sx * (tx - dx as f64) + sz * (tz - dz as f64)
    };
    let (u, w) = (fade(tx), fade(tz));
    let near = lerp(corner(0, 0), corner(1, 0), u);
    let far = lerp(corner(0, 1), corner(1, 1), u);
    lerp(near, far, w)
  }

  /// The wave the share `at` of a side lies in, and how far along it.
  fn wave(&self, at: f64) -> (usize, f64) {
    let along = at * self.waves as f64;
    let whole = along.floor();
    (whole as usize, along - whole)
  }
}

/// The smooth share of the way from one corner to the next at `t`.
fn fade(t: f64) -> f64 {
  let (a, b, c) = FADE;
  t * t * t * (t * (t * a - b) + c)
}

/// The value the share `t` of the way from `a` to `b`.
fn lerp(a: f64, b: f64, t: f64) -> f64 {
  a + t * (b - a)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r587_the_noise_joins_itself_at_the_edges() {
    let noise = RingNoise::new(&mut Rng::new(5), 7);
    for step in 0..50 {
      let at = f64::from(step) / 50.0;
      assert!((noise.sample(0.0, at) - noise.sample(1.0, at)).abs() < 1e-9);
      assert!((noise.sample(at, 0.0) - noise.sample(at, 1.0)).abs() < 1e-9);
      // A step over the edge is as small as a step anywhere.
      let over = noise.sample(1e-5, at);
      let under = noise.sample(0.99999, at);
      assert!((over - under).abs() < 1e-3, "{over} beside {under}");
    }
  }

  #[test]
  fn r587_the_noise_is_smooth_and_stays_in_its_range() {
    let noise = RingNoise::new(&mut Rng::new(6), 5);
    let mut last = noise.sample(0.0, 0.3);
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    for step in 0..=5_000 {
      let here = noise.sample(f64::from(step) / 5_000.0, 0.3);
      assert!((here - last).abs() < 0.01, "a jump at step {step}");
      assert!((-1.0..=1.0).contains(&here), "{here} at step {step}");
      (low, high) = (low.min(here), high.max(here));
      last = here;
    }
    assert!(high - low > 0.2, "the noise is flat: {low} to {high}");
    let other = RingNoise::new(&mut Rng::new(7), 5);
    assert_ne!(noise, other, "another seed gives another field");
  }
}
