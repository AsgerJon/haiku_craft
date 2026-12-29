//! The ways of the dragon (docs/dragon_design.md, 6.3, 8.1, 8.2 and 20;
//! R645): `rings` of phase one, `ruin` for what is left of a tower, `chase`
//! for the passes of phase two, and `ends` for her two ends. All of it is
//! pure: it gets the stage, the land and a chance, and gives legs.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rng, Vec3};

pub(crate) mod chase;
pub(crate) mod ends;
pub(crate) mod rings;
pub(crate) mod ruin;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The length below which the level part of a way has no direction
/// (structural).
const STEEP: f64 = 1e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The level way at `angle`, 1 long: 0 is east, a quarter turn is south.
pub(crate) fn heading(angle: f64) -> Vec3 {
  let (sin, cos) = angle.sin_cos();
  Vec3::new(cos, 0.0, sin)
}

/// The level part of `way`, 1 long, or `None` when it goes straight up or
/// down.
pub(crate) fn level(way: Vec3) -> Option<Vec3> {
  let flat = Vec3::new(way.x, 0.0, way.z);
  (flat.length() > STEEP).then(|| flat.normalized())
}

/// The level way to the left of `way`, which is level and 1 long.
pub(crate) fn left_of(way: Vec3) -> Vec3 {
  Vec3::new(way.z, 0.0, -way.x)
}

/// A number between `low` and `high`, each as likely as the others.
pub(crate) fn between(rng: &mut Rng, low: f64, high: f64) -> f64 {
  low + (high - low) * rng.next_f64()
}

/// The angles that are tried one after the other beside a chosen one, in
/// radians: 0, 10 degrees, -10, 20, -20 and so on.
pub(crate) fn fan(k: u32) -> f64 {
  let steps = f64::from(k.div_ceil(2));
  let aside = if k % 2 == 1 { steps } else { -steps };
  (10.0 * aside).to_radians()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r645_a_fan_opens_to_both_sides() {
    let degrees: Vec<i32> =
      (0..7).map(|k| fan(k).to_degrees().round() as i32).collect();
    assert_eq!(degrees, [0, 10, -10, 20, -20, 30, -30]);
  }

  #[test]
  fn r645_her_left_is_where_the_model_has_it() {
    let south = Vec3::new(0.0, 0.0, 1.0);
    assert_eq!(left_of(south), Vec3::new(1.0, 0.0, 0.0));
    let up = Vec3::new(0.0, 3.0, 0.0);
    assert_eq!(level(up), None);
    let steep = Vec3::new(0.0, 3.0, -0.5);
    assert_eq!(level(steep), Some(Vec3::new(0.0, 0.0, -1.0)));
  }
}
