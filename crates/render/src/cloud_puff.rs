//! CloudPuff: one rounded bump of a cumulus cloud (R587).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of the tallest cumulus over its underside, in blocks
/// (APPROX, R587).
pub(crate) const MOST_RISE: f64 = 20.0;

/// The lowest strength the map keeps: no weather makes cloud of it
/// (APPROX, R587).
pub(crate) const STRENGTH_FLOOR: f64 = -0.7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One rounded bump, of which a cumulus cloud has some 10 to 18 (APPROX,
/// R587).
///
/// A puff gives each place a strength: `crown` over its middle, less the
/// further away the place is, and 0 at the rim of the bump. The square
/// root of the strength is the height of the cloud there as a share of
/// `MOST_RISE`, so a puff is the upper half of a flattened ball: steep at
/// the rim and round on top. Past the rim the strength goes on below 0,
/// and the cloud reaches there when it rains.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CloudPuff {
  /// The middle of the puff, west to east, in blocks.
  pub(crate) x: f64,
  /// The middle of the puff, north to south, in blocks.
  pub(crate) z: f64,
  /// The strength over the middle.
  crown: f64,
  /// The square of the distance over which the strength falls by 1.
  spread: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CloudPuff {
  /// A puff with its middle at `middle`, which reaches `reach` blocks to
  /// its rim and stands `height` blocks high.
  ///
  /// # Panics
  ///
  /// When `reach` or `height` is not positive, or `height` is over
  /// `MOST_RISE`.
  pub(crate) fn new(
    middle: (f64, f64),
    reach: f64,
    height: f64,
  ) -> CloudPuff {
    assert!(reach > 0.0, "a puff needs a reach, got {reach}");
    assert!(
      height > 0.0 && height <= MOST_RISE,
      "a puff is 0 to {MOST_RISE} blocks high, got {height}"
    );
    let share = height / MOST_RISE;
    let crown = share * share;
    CloudPuff {
      x: middle.0,
      z: middle.1,
      crown,
      spread: reach * reach / crown,
    }
  }

  /// The strength at a place `dx` blocks east and `dz` blocks south of
  /// the middle.
  pub(crate) fn strength(&self, dx: f64, dz: f64) -> f64 {
    self.crown - (dx * dx + dz * dz) / self.spread
  }

  /// The distance from the middle in blocks at which the strength has
  /// fallen to `STRENGTH_FLOOR`.
  pub(crate) fn far_reach(&self) -> f64 {
    ((self.crown - STRENGTH_FLOOR) * self.spread).sqrt()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r587_a_puff_is_a_flattened_half_ball() {
    let puff = CloudPuff::new((100.0, 40.0), 30.0, 10.0);
    // The height is the root of the strength: 10 of 20 blocks over the
    // middle, and nothing at the rim.
    let height = |dx: f64| puff.strength(dx, 0.0).sqrt() * MOST_RISE;
    assert!((height(0.0) - 10.0).abs() < 1e-9);
    assert!(puff.strength(30.0, 0.0).abs() < 1e-9);
    assert!(puff.strength(0.0, 31.0) < 0.0);
    // Half way out it still has 87 percent of its height, where a cone
    // has half: 10 x the root of 0.75.
    assert!((height(15.0) - 8.660_254).abs() < 1e-5);
    let far = puff.far_reach();
    assert!((puff.strength(0.0, far) - STRENGTH_FLOOR).abs() < 1e-9);
  }

  #[test]
  #[should_panic(expected = "0 to 20 blocks high")]
  fn r587_a_puff_over_the_tallest_cloud_is_refused() {
    CloudPuff::new((0.0, 0.0), 10.0, 21.0);
  }
}
