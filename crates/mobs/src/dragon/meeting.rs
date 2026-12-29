//! What meets the dragon, and what she meets, within a tick
//! (docs/dragon_design.md, 6.5; R645).
//!
//! Two points that move in one tick are asked as one that moves and one that
//! rests, so nothing is stepped over however fast both are.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{segment_gap, Vec3};

use super::foe::{BREAST, SHINS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The way of `one` as it is seen from `other`, both of them from the
/// beginning of the tick to its end.
pub(crate) fn seen_from(
  one: (Vec3, Vec3),
  other: (Vec3, Vec3),
) -> (Vec3, Vec3) {
  (one.0 - other.0, one.1 - other.1)
}

/// The share of `way` at which a point on it first comes within `reach` of
/// `at`, or `None` when it stays farther away. One that is there already
/// gives 0.
pub(crate) fn enters(
  way: (Vec3, Vec3),
  at: Vec3,
  reach: f64,
) -> Option<f64> {
  let (motion, from) = (way.1 - way.0, way.0 - at);
  let outside = from.length_sq() - reach * reach;
  if outside <= 0.0 {
    return Some(0.0);
  }
  let (long, near) = (motion.length_sq(), from.dot(motion));
  let root = near * near - long * outside;
  if near >= 0.0 || root < 0.0 {
    return None;
  }
  let share = (-near - root.sqrt()) / long;
  (share <= 1.0).then_some(share)
}

/// How near her heart comes to his body in the tick, both of them given from
/// its beginning to its end: her heart, and his feet.
pub(crate) fn body_gap(heart: (Vec3, Vec3), feet: (Vec3, Vec3)) -> f64 {
  segment_gap(seen_from(heart, feet), (SHINS, BREAST)).0
}

/// How near his look comes to her heart in the tick, and how far from his
/// eye that is. `look` is as long as his hand reaches.
pub(crate) fn blade_gap(
  heart: (Vec3, Vec3),
  eye: (Vec3, Vec3),
  look: Vec3,
) -> (f64, f64) {
  let hand = (Vec3::ZERO, look);
  let (gap, _, share) = segment_gap(seen_from(heart, eye), hand);
  (gap, share * look.length())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Rng;

  use super::*;
  use crate::dragon::ways::between;

  /// The steps in which a tick is walked through.
  const STEPS: u32 = 1_000;

  #[test]
  fn r645_no_arrow_steps_through_the_heart() {
    // She at 2 blocks a tick, the arrow at 3, against 1,000 steps a tick.
    let mut rng = Rng::new(645);
    let heart = (Vec3::ZERO, Vec3::new(0.0, 0.0, 2.0));
    let (mut hits, mut misses) = (0, 0);
    for _ in 0..10_000 {
      let mut one = |far: f64| between(&mut rng, -far, far);
      let from = Vec3::new(one(3.0), one(3.0), one(5.0));
      let toward = Vec3::new(one(1.5), one(1.5), 1.0 + one(1.5)) - from;
      if toward.length() < 0.1 {
        continue;
      }
      let to = from + toward.normalized() * 3.0;
      let way = seen_from((from, to), heart);
      let far = |share: f64| way.0.lerp(way.1, share).length();
      let near = (0..=STEPS)
        .map(|k| far(f64::from(k) / f64::from(STEPS)))
        .fold(f64::INFINITY, f64::min);
      match enters(way, Vec3::ZERO, 1.1) {
        Some(share) => {
          hits += 1;
          // A step is at most 5 thousandths of a block long.
          assert!(near <= 1.1 + 0.005, "{near}");
          let there = far(share);
          assert!(share == 0.0 || (there - 1.1).abs() < 1e-6, "{there}");
        }
        None => {
          misses += 1;
          assert!(near > 1.1 - 1e-9, "{near}");
        }
      }
      let gap = segment_gap(way, (Vec3::ZERO, Vec3::ZERO)).0;
      assert!(gap <= near + 1e-9 && near <= gap + 0.005, "{gap} {near}");
    }
    assert!(hits > 2_000 && misses > 1_000, "{hits} {misses}");
  }

  #[test]
  fn r645_his_body_is_met_from_the_shins_to_the_breast() {
    let feet = (Vec3::ZERO, Vec3::ZERO);
    let by = |x: f64, y: f64| {
      let at = |z: f64| Vec3::new(x, y, z);
      body_gap((at(-1.0), at(1.0)), feet)
    };
    assert!((by(1.5, 1.0) - 1.5).abs() < 1e-9);
    assert!((by(0.0, 2.0) - 0.5).abs() < 1e-9);
    assert!((by(1.2, 2.0) - 1.3).abs() < 1e-9);
    // He runs beside her: she comes no nearer.
    let runs = (Vec3::new(4.0, 0.0, -1.0), Vec3::new(4.0, 0.0, 1.0));
    let heart = (Vec3::new(0.0, 1.0, -1.0), Vec3::new(0.0, 1.0, 1.0));
    assert!((body_gap(heart, runs) - 4.0).abs() < 1e-9);
  }

  #[test]
  fn r645_a_blade_reaches_three_blocks() {
    let eye = (Vec3::ZERO, Vec3::ZERO);
    let look = Vec3::new(0.0, 0.0, -3.0);
    let rests = |z: f64| (Vec3::new(0.5, 0.0, z), Vec3::new(0.5, 0.0, z));
    let (gap, far) = blade_gap(rests(-2.0), eye, look);
    assert!((gap - 0.5).abs() < 1e-9 && (far - 2.0).abs() < 1e-9);
    let (gap, far) = blade_gap(rests(-5.0), eye, look);
    assert!(gap > 2.0 && (far - 3.0).abs() < 1e-9);
    // She comes at him 2 blocks in the tick: at its end she is near enough.
    let comes = (Vec3::new(0.0, 0.4, -5.7), Vec3::new(0.0, 0.4, -3.7));
    assert!(blade_gap(comes, eye, look).0 < 1.0);
  }
}
