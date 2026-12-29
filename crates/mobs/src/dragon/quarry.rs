//! Quarry: him whom the dragon flies at (docs/dragon_design.md, 6.3; R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use super::skyline::Skyline;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How high her heart comes over his feet in a pass, in blocks (APPROX,
/// docs/dragon_design.md, 12): so her belly, which is 3 blocks under it,
/// meets his breast as it did before she had grown (R701; 2 before).
const OVER: f64 = 3.8;

/// The least height of it over the ground, in layers, and how much lower the
/// place over him may be to be raised to it: a hole of one block does not
/// hide him (APPROX, R645).
const LOWEST: (f64, f64) = (4.4, 1.1);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where he is and what he runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Quarry {
  /// His feet.
  pub(crate) feet: Vec3,
  /// What he runs in a tick, level (`Foe::run`).
  pub(crate) run: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Quarry {
  /// Where her heart shall be when it is over him, if he runs on as he does
  /// for `ticks`.
  pub(crate) fn aim(&self, sky: &Skyline, ticks: f64) -> Vec3 {
    let at = self.feet + self.run * ticks;
    let (least, raised) = LOWEST;
    let lowest = sky.top() + least;
    let mut y = at.y + OVER;
    if y > lowest - raised {
      y = y.max(lowest);
    }
    Vec3::new(at.x, y, at.z)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Tower;

  use super::*;
  use crate::dragon::disc::stage;

  #[test]
  fn r645_she_aims_over_where_he_will_be() {
    let sky = Skyline::of(stage(), &[Tower::DOWN; 4]);
    let middle = stage().middle;
    let mut quarry = Quarry {
      feet: middle,
      run: Vec3::new(0.25, 0.0, 0.0),
    };
    let there = quarry.aim(&sky, 40.0) - middle;
    assert!((there - Vec3::new(10.0, OVER, 0.0)).length() < 1e-9);
    // A hole of one block does not hide him, one of two blocks does: the
    // line would lie in the ground.
    let height = |quarry: &Quarry| quarry.aim(&sky, 0.0).y - middle.y;
    quarry.feet.y -= 1.0;
    assert!((height(&quarry) - 3.4).abs() < 1e-9);
    quarry.feet.y -= 1.0;
    assert!((height(&quarry) - 1.8).abs() < 1e-9);
  }
}
