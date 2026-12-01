//! Spread: how a random-spread candidate is offset inside its region.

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

/// How a candidate is spread over the free span of its region (Spec
/// 3.1.2, L964).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spread {
  /// Every offset is equally likely (Spec 3.1.2, L964).
  Uniform,
  /// Offsets cluster toward the middle of the span (Spec 3.1.2, L964).
  ///
  /// APPROX: the spec names the shape, not the formula. The mean of two
  /// uniform draws is a triangle peaked at the middle of the span.
  Triangular,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Spread {
  /// A draw from `0..span` with this spread, taken from `rng`.
  ///
  /// Uniform takes one draw. Triangular takes two and averages them, which
  /// keeps the result below `span` too.
  ///
  /// # Panics
  ///
  /// When `span` is 0, which `Rng::below` rejects.
  pub(crate) fn draw(self, rng: &mut Rng, span: u32) -> u32 {
    match self {
      Spread::Uniform => rng.below(span),
      Spread::Triangular => (rng.below(span) + rng.below(span)) / 2,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::Spread;
  use haiku_core::Rng;

  /// Draws `count` offsets over `span` with `spread`, from `seed`.
  fn draws(spread: Spread, span: u32, count: u32) -> Vec<u32> {
    let mut rng = Rng::new(3);
    (0..count).map(|_| spread.draw(&mut rng, span)).collect()
  }

  #[test]
  fn r351_draws_stay_below_the_span() {
    for spread in [Spread::Uniform, Spread::Triangular] {
      for d in draws(spread, 17, 5_000) {
        assert!(d < 17, "{spread:?} drew {d} from 0..17");
      }
    }
  }

  #[test]
  fn r351_triangular_draws_cluster_toward_the_middle() {
    let outer = |spread: Spread| {
      draws(spread, 100, 10_000)
        .into_iter()
        .filter(|&d| !(25..75).contains(&d))
        .count()
    };
    let uniform = outer(Spread::Uniform);
    let triangular = outer(Spread::Triangular);
    assert!(
      triangular * 4 < uniform * 3,
      "outer quarters: triangular {triangular}, uniform {uniform}"
    );
  }
}
