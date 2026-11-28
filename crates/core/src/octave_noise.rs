//! OctaveNoise: a sum of GradientNoise octaves.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{GradientNoise, Rng};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Each octave has half the wavelength of the one before it.
///
/// Spec 2.2 (spec line 442): each later octave is half as wide.
/// Architecture section 3.1: octave k has wavelength first / 2^k.
const WAVELENGTH_RATIO: f64 = 2.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Several `GradientNoise` octaves summed (Spec 2.2, APPROX).
///
/// Octave k has wavelength `first_wavelength / 2^k` in blocks and
/// weight `amplitudes[k]`, so the value lies within plus or minus the
/// sum of the absolute amplitudes.
#[derive(Clone, Debug, PartialEq)]
pub struct OctaveNoise {
  /// Per octave: its field, its frequency (1 / wavelength), and its
  /// amplitude, from the longest wavelength down.
  octaves: Vec<(GradientNoise, f64, f64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OctaveNoise {
  /// One octave per amplitude, each field drawn from `rng` in order.
  ///
  /// Octave 0 has wavelength `first_wavelength` blocks; a zero
  /// amplitude keeps its octave (and its draws) but adds nothing.
  ///
  /// # Panics
  ///
  /// When `first_wavelength` is not finite and positive, `amplitudes`
  /// is empty, or an amplitude is not finite.
  pub fn new(
    rng: &mut Rng,
    first_wavelength: f64,
    amplitudes: &[f64],
  ) -> OctaveNoise {
    assert!(
      first_wavelength.is_finite() && first_wavelength > 0.0,
      "OctaveNoise wavelength {first_wavelength} is not positive"
    );
    assert!(
      !amplitudes.is_empty(),
      "OctaveNoise needs at least one amplitude"
    );
    assert!(
      amplitudes.iter().all(|a| a.is_finite()),
      "OctaveNoise amplitudes {amplitudes:?} are not all finite"
    );
    let mut wavelength = first_wavelength;
    let mut octaves = Vec::with_capacity(amplitudes.len());
    for &amplitude in amplitudes {
      octaves.push((GradientNoise::new(rng), 1.0 / wavelength, amplitude));
      wavelength /= WAVELENGTH_RATIO;
    }
    OctaveNoise { octaves }
  }

  /// The 2D sum at block coordinates `(x, z)`.
  ///
  /// # Panics
  ///
  /// When a coordinate is not finite.
  pub fn sample2(&self, x: f64, z: f64) -> f64 {
    self
      .octaves
      .iter()
      .map(|(noise, f, a)| a * noise.sample2(x * f, z * f))
      .sum()
  }

  /// The 3D sum at block coordinates `(x, y, z)`.
  ///
  /// # Panics
  ///
  /// When a coordinate is not finite.
  pub fn sample3(&self, x: f64, y: f64, z: f64) -> f64 {
    self
      .octaves
      .iter()
      .map(|(noise, f, a)| a * noise.sample3(x * f, y * f, z * f))
      .sum()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn one_octave_is_the_field_at_its_wavelength() {
    let mut a = Rng::new(11);
    let mut b = a.clone();
    let o = OctaveNoise::new(&mut a, 64.0, &[1.0]);
    let g = GradientNoise::new(&mut b);
    assert_eq!(o.sample2(10.0, -20.0), g.sample2(10.0 / 64.0, -20.0 / 64.0));
    assert_eq!(
      o.sample3(10.0, 70.0, -20.0),
      g.sample3(10.0 / 64.0, 70.0 / 64.0, -20.0 / 64.0)
    );
    assert_eq!(a, b);
  }

  #[test]
  fn octave_k_has_wavelength_first_over_2_to_the_k() {
    let mut a = Rng::new(12);
    let mut b = a.clone();
    let o = OctaveNoise::new(&mut a, 64.0, &[0.0, 0.0, 0.5]);
    GradientNoise::new(&mut b);
    GradientNoise::new(&mut b);
    let third = GradientNoise::new(&mut b);
    let want = 0.5 * third.sample2(5.0 / 16.0, 9.0 / 16.0);
    assert_eq!(o.sample2(5.0, 9.0), want);
  }

  #[test]
  fn sum_stays_within_the_amplitude_total() {
    let amplitudes = [1.0, 0.5, -0.25, 0.125];
    let total: f64 = amplitudes.iter().map(|a: &f64| a.abs()).sum();
    let o = OctaveNoise::new(&mut Rng::new(13), 200.0, &amplitudes);
    let mut r = Rng::new(14);
    for _ in 0..5_000 {
      let x = r.next_f64() * 10_000.0 - 5_000.0;
      let z = r.next_f64() * 10_000.0 - 5_000.0;
      assert!(o.sample2(x, z).abs() <= total);
      assert!(o.sample3(x, 64.0, z).abs() <= total);
    }
  }

  #[test]
  fn same_seed_same_sum() {
    let a = OctaveNoise::new(&mut Rng::new(15), 32.0, &[1.0, 0.5]);
    let b = OctaveNoise::new(&mut Rng::new(15), 32.0, &[1.0, 0.5]);
    assert_eq!(a, b);
    assert_eq!(a.sample3(1.5, 2.5, 3.5), b.sample3(1.5, 2.5, 3.5));
  }

  #[test]
  #[should_panic(expected = "at least one amplitude")]
  fn new_panics_without_amplitudes() {
    OctaveNoise::new(&mut Rng::new(16), 32.0, &[]);
  }

  #[test]
  #[should_panic(expected = "is not positive")]
  fn new_panics_on_zero_wavelength() {
    OctaveNoise::new(&mut Rng::new(17), 0.0, &[1.0]);
  }
}
