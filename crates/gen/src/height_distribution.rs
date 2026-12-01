//! HeightDistribution: uniform or triangular ore heights (Spec 2.8.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The shape of a height range from the ore table (Spec 2.8.2).
///
/// Both bounds are included. A triangular range peaks at its midpoint
/// (L717).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum HeightDistribution {
  /// Every height from `lo` to `hi` is equally likely.
  Uniform {
    /// The lowest height drawn.
    lo: i32,
    /// The highest height drawn.
    hi: i32,
  },
  /// Heights from `lo` to `hi`, most likely at the midpoint.
  Triangular {
    /// The lowest height drawn.
    lo: i32,
    /// The highest height drawn.
    hi: i32,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HeightDistribution {
  /// A height drawn from this range with `rng`.
  ///
  /// # Panics
  ///
  /// When `lo` exceeds `hi`, which the ore table never does.
  pub(crate) fn sample(self, rng: &mut Rng) -> i32 {
    match self {
      HeightDistribution::Uniform { lo, hi } => rng.range_i32(lo, hi),
      HeightDistribution::Triangular { lo, hi } => rng.triangular(lo, hi),
    }
  }

  /// The lowest and the highest height of the range, both included.
  pub(crate) fn bounds(self) -> (i32, i32) {
    match self {
      HeightDistribution::Uniform { lo, hi }
      | HeightDistribution::Triangular { lo, hi } => (lo, hi),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::HeightDistribution;
  use haiku_core::Rng;

  #[test]
  fn uniform_draws_stay_inside_the_range() {
    let mut rng = Rng::new(7);
    let d = HeightDistribution::Uniform { lo: -3, hi: 5 };
    for _ in 0..2000 {
      let h = d.sample(&mut rng);
      assert!((-3..=5).contains(&h), "height {h} is outside -3..=5");
    }
  }

  #[test]
  fn triangular_draws_stay_inside_the_range() {
    let mut rng = Rng::new(9);
    let d = HeightDistribution::Triangular { lo: -144, hi: 16 };
    for _ in 0..2000 {
      let h = d.sample(&mut rng);
      assert!((-144..=16).contains(&h), "height {h} is outside range");
    }
  }

  #[test]
  fn triangular_peaks_at_the_midpoint() {
    let mut rng = Rng::new(11);
    let d = HeightDistribution::Triangular { lo: 0, hi: 100 };
    let (mut middle, mut edge) = (0_u32, 0_u32);
    for _ in 0..20_000 {
      let h = d.sample(&mut rng);
      if (40..=60).contains(&h) {
        middle += 1;
      }
      if h <= 20 || h >= 80 {
        edge += 1;
      }
    }
    assert!(middle > edge, "middle {middle} against edges {edge}");
  }

  #[test]
  fn r370_bounds_are_the_range_ends() {
    let uniform = HeightDistribution::Uniform { lo: -3, hi: 5 };
    let tri = HeightDistribution::Triangular { lo: -144, hi: 16 };
    assert_eq!(uniform.bounds(), (-3, 5));
    assert_eq!(tri.bounds(), (-144, 16));
  }
}
