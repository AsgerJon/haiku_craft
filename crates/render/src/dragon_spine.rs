//! The spine of the dragon in the rest pose: how long it is, and how thick
//! she is along it (docs/dragon_design.md, 23.1; R649).
//!
//! A place on the spine is given by the knots of its curve
//! (`DragonJoints`): 1 is the back of the head, 6 the root of the neck, 10
//! that of the tail and 22 its tip. Every length is in blocks of the model
//! (`DragonJoints`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_mobs::DragonFrame;

use crate::dragon_joints::weights;
use crate::dragon_numbers::{bell, table};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many knots the spine has, with one beyond each end.
const KNOTS: usize = 24;

/// How far the first eleven knots lie behind the back of the head, in units:
/// the place within the head, the links of the neck, and the trunk. Each of
/// the others is a link of the tail farther (`DragonFrame`).
const BEHIND: [f64; 11] = [
  -14.0, 0.0, 14.0, 28.0, 42.0, 56.0, 70.0, 87.0, 107.0, 127.0, 146.0,
];

/// The last place on the spine, the tip of the tail.
pub(crate) const TAIL_TIP: f64 = 22.0;

/// How far behind the back of the head her heart is, in blocks.
pub(crate) const HEART_LONG: f64 = 84.0 * DragonFrame::DRAWN;

/// The steps in which `spine_at` halves what is left (structural).
const HALVINGS: usize = 40;

/// The places at which the three measures below are given (APPROX, R649).
const PLACES: [f64; 13] = [
  1.0, 2.0, 3.15, 4.4, 5.85, 7.0, 8.1, 9.15, 10.45, 13.2, 16.4, 19.6, 22.0,
];

/// How far she reaches to each side there, in blocks (APPROX, R649).
const WIDE: [f64; 13] = [
  0.42, 0.40, 0.46, 0.66, 1.02, 1.24, 1.04, 0.86, 0.55, 0.36, 0.24, 0.13,
  0.02,
];

/// How far up from the spine (APPROX, R649).
const HIGH: [f64; 13] = [
  0.42, 0.40, 0.42, 0.56, 0.92, 1.12, 0.92, 0.84, 0.58, 0.40, 0.28, 0.16,
  0.02,
];

/// How far down from it (APPROX, R649).
const DEEP: [f64; 13] = [
  0.42, 0.44, 0.54, 0.78, 1.12, 1.42, 1.04, 0.88, 0.52, 0.34, 0.22, 0.12,
  0.02,
];

/// The swellings of shoulder blade, hip and breast bone: where on the spine
/// and how long, at how many degrees from the ridge and how broad, and how
/// high in blocks (APPROX, R649).
const SWELLS: [(f64, f64, f64, f64, f64); 3] = [
  (7.0, 0.50, 58.0, 26.0, 0.18),
  (8.95, 0.45, 78.0, 30.0, 0.18),
  (6.6, 0.70, 180.0, 16.0, 0.12),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far the knot `n` lies behind the back of the head, in blocks.
fn knot(n: usize) -> f64 {
  let last = BEHIND.len() - 1;
  let links = n.saturating_sub(last) as f64;
  let units = BEHIND[n.min(last)] + links * DragonFrame::TAIL_LINK;
  units * DragonFrame::DRAWN
}

/// How far the place `x` of the spine lies behind the back of the head, in
/// blocks.
///
/// # Panics
///
/// When `x` lies before the first place, 1.
pub(crate) fn long_at(x: f64) -> f64 {
  assert!(x >= 1.0, "the spine begins at 1, not at {x}");
  let first = (x as usize).min(KNOTS - 3);
  let (by, _) = weights(x - first as f64);
  (0..4).map(|n| by[n] * knot(first - 1 + n)).sum()
}

/// The place of the spine that lies `long` blocks behind the back of the
/// head, or the nearest one.
pub(crate) fn spine_at(long: f64) -> f64 {
  let (mut low, mut high) = (1.0, TAIL_TIP);
  for _ in 0..HALVINGS {
    let middle = 0.5 * (low + high);
    if long_at(middle) < long {
      low = middle;
    } else {
      high = middle;
    }
  }
  0.5 * (low + high)
}

/// How far she reaches to each side at the place `x`, in blocks.
pub(crate) fn wide_at(x: f64) -> f64 {
  table(&PLACES, &WIDE, x)
}

/// How far she reaches up from the spine there.
pub(crate) fn high_at(x: f64) -> f64 {
  table(&PLACES, &HIGH, x)
}

/// How far she reaches down from the spine there.
pub(crate) fn deep_at(x: f64) -> f64 {
  table(&PLACES, &DEEP, x)
}

/// A point of the skin at the place `x`, `angle` radians from the ridge of
/// the back toward her left: to the left of the spine, up from it, and as
/// far ahead of the back of the head as it lies there, which is less than 0.
pub(crate) fn skin_at(x: f64, angle: f64) -> Vec3 {
  let (sin, cos) = angle.sin_cos();
  let degrees = angle.to_degrees().abs();
  let out: f64 = SWELLS
    .iter()
    .map(|(at, long, around, broad, high)| {
      high * bell(x, *at, *long) * bell(degrees, *around, *broad)
    })
    .sum();
  let left = sin.signum() * sin.abs().powf(0.92) * wide_at(x);
  let up = cos * if cos > 0.0 { high_at(x) } else { deep_at(x) };
  let far = left.hypot(up).max(1e-9);
  let larger = 1.0 + out / far;
  Vec3::new(left * larger, up * larger, -long_at(x))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dragon_joints::{DragonJoints, SPINE_STEPS};
  use haiku_mobs::DragonPose;

  #[test]
  fn r649_the_spine_is_as_long_as_the_joints_make_it() {
    // Straight, she has the length of her links.
    let mut pose = DragonPose::GLIDE;
    pose.neck = Default::default();
    pose.tail = Default::default();
    let joints = DragonJoints::of(&pose);
    let at = |x: f64| {
      let joint = (x - 1.0) * SPINE_STEPS as f64;
      let place = joints.between(joint as usize, joint.fract());
      place.origin.z / DragonFrame::GROWN
    };
    let head = at(1.0);
    for x in [2.0, 5.0, 7.0, 9.0, 12.0, 17.0, 22.0] {
      let long = head - at(x);
      assert!((long - long_at(x)).abs() < 1e-6, "{x}: {long}");
      assert!((spine_at(long) - x).abs() < 1e-6, "{x}");
    }
    assert!((head - HEART_LONG - pose.heart.z).abs() < 1e-6);
  }

  #[test]
  fn r649_she_is_thickest_at_the_breast_and_ends_in_a_tip() {
    let round = |x: f64| skin_at(x, 0.0).y - skin_at(x, 3.1).y;
    assert!(round(7.0) > round(4.0) && round(7.0) > round(10.0));
    assert!(round(TAIL_TIP) < 0.05);
    let (left, right) = (skin_at(6.0, 1.0), skin_at(6.0, -1.0));
    assert_eq!((left.x, left.y), (-right.x, right.y));
  }
}
