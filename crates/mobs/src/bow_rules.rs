//! The numbers of a creature's shot with a bow (the owner's document on the
//! skeleton's bow, 5 to 8; R689, R690).
//!
//! Everything here is a pure function of its arguments and of the stream of
//! chance. The cycle of the shots is `Archer`, the steps and the shot are in
//! `mob/archery.rs`, and the flight is that of every arrow (`arrow.rs`).
//! "r1 - r2" is two numbers from 0 to 1, drawn anew each time, so small
//! errors are the most common.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rng, Vec3};
use haiku_world::Difficulty;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks of the full draw before every shot, one second (bow document, 4).
pub(crate) const DRAW_TICKS: u32 = 20;

/// Ticks for which a target may be out of sight before the bow is lowered
/// and the target forgotten (bow document, 4.1, steps 1 and 5).
pub(crate) const PATIENCE_TICKS: u32 = 60;

/// Ticks for which the target must be in sight without a break before the
/// archer circles it. Until then it walks to it (bow document, 5).
pub(crate) const SETTLE_TICKS: u32 = 20;

/// The distance beyond which it walks to its target, in blocks (bow
/// document, 5).
pub(crate) const APPROACH_RANGE: f64 = 15.0;

/// The distance beyond which it circles closer, in blocks (bow document, 5).
pub(crate) const FAR_RANGE: f64 = 13.0;

/// The distance within which it circles away, in blocks (bow document, 5,
/// and its open point 2: the public page has 4).
pub(crate) const NEAR_RANGE: f64 = 7.5;

/// Ticks between two times that it may change the way it circles (bow
/// document, 5).
pub(crate) const TURN_TICKS: u32 = 20;

/// The chance for each of the two changes at such a time (bow document, 5).
pub(crate) const TURN_CHANCE: f64 = 0.3;

/// The share of its walking speed at which it circles (bow document, 5).
pub(crate) const CIRCLING_SHARE: f64 = 0.5;

/// How far under the eyes the arrow starts, in blocks (bow document, 6.1).
pub(crate) const BELOW_EYES: f64 = 0.1;

/// The share of the target's height at which the shot is aimed (bow
/// document, 6.1): 0.6 blocks over the feet of a standing player.
pub(crate) const AIM_SHARE: f64 = 1.0 / 3.0;

/// How much the aim is raised for each block of level distance, where all of
/// the gravity is there (bow document, 6.1).
pub(crate) const LIFT: f64 = 0.2;

/// The largest error of each part of the direction, for each point of the
/// spread of the difficulty (bow document, 6.2).
const SPREAD_UNIT: f64 = 0.0172275;

/// The speed of a creature's arrow at the start, in blocks per tick (bow
/// document, 7; L4764).
pub(crate) const SHOT_SPEED: f64 = 1.6;

/// The base of the damage before the difficulty and the luck (bow document,
/// 8).
const BASE: f64 = 2.0;

/// What each step of the difficulty adds to the base (bow document, 8).
const BASE_PER_STEP: f64 = 0.11;

/// The most that luck adds to the base or takes from it (bow document, 8).
const BASE_LUCK: f64 = 0.57425;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The direction of a shot from `from` at the point `at`, of length 1: the
/// way there, raised by `lift` blocks for each block of level distance (bow
/// document, 6.1). `None` when the two are the same point.
pub(crate) fn aim(from: Vec3, at: Vec3, lift: f64) -> Option<Vec3> {
  let way = at - from;
  let raised = way + Vec3::new(0.0, lift * way.horizontal_length(), 0.0);
  (raised.length_sq() > 0.0).then(|| raised.normalized())
}

/// The direction `way` with the error of a shot on `difficulty` in each of
/// its three parts (bow document, 6.2). It is not scaled back to length 1.
///
/// # Panics
///
/// On Peaceful, where nobody shoots.
pub(crate) fn strayed(
  way: Vec3,
  difficulty: Difficulty,
  rng: &mut Rng,
) -> Vec3 {
  let most = SPREAD_UNIT * spread_of(difficulty);
  let x = most * luck(rng);
  let y = most * luck(rng);
  let z = most * luck(rng);
  way + Vec3::new(x, y, z)
}

/// The base damage of a shot on `difficulty`, which the speed at the hit
/// multiplies (bow document, 8, step 1).
///
/// # Panics
///
/// On Peaceful, where nobody shoots.
pub(crate) fn base_damage(difficulty: Difficulty, rng: &mut Rng) -> f64 {
  BASE + BASE_PER_STEP * step_of(difficulty) + BASE_LUCK * luck(rng)
}

/// A number from -1 to 1 that is near 0 more often than not: r1 - r2.
fn luck(rng: &mut Rng) -> f64 {
  let first = rng.next_f64();
  first - rng.next_f64()
}

/// The spread S of a shot (bow document, 6.2).
///
/// # Panics
///
/// On Peaceful, where nobody shoots.
fn spread_of(difficulty: Difficulty) -> f64 {
  match difficulty {
    Difficulty::Easy => 10.0,
    Difficulty::Normal => 6.0,
    Difficulty::Hard => 2.0,
    Difficulty::Peaceful => panic!("no creature shoots on Peaceful"),
  }
}

/// The step D of the difficulty (bow document, 8).
///
/// # Panics
///
/// On Peaceful, where nobody shoots.
fn step_of(difficulty: Difficulty) -> f64 {
  match difficulty {
    Difficulty::Easy => 1.0,
    Difficulty::Normal => 2.0,
    Difficulty::Hard => 3.0,
    Difficulty::Peaceful => panic!("no creature shoots on Peaceful"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r690_the_aim_is_the_way_there_with_a_fifth_of_it_on_top() {
    let from = Vec3::new(1.0, 64.0, 1.0);
    let at = from + Vec3::new(6.0, -1.0, 8.0);
    let way = aim(from, at, LIFT).expect("a distance");
    // 10 blocks on the level, so 2 blocks higher: 6, 1 and 8.
    let want = Vec3::new(6.0, 1.0, 8.0).normalized();
    assert!((way - want).length() < 1e-12, "{way:?}");
    assert_eq!(aim(from, from, LIFT), None);
  }

  #[test]
  fn r690_the_error_of_each_part_is_as_large_as_the_table_has_it() {
    // Bow document, 6.2: the largest error is 0.172, 0.103 and 0.034.
    let mut rng = Rng::new(690);
    let way = Vec3::new(1.0, 0.0, 0.0);
    for (difficulty, most) in [
      (Difficulty::Easy, 0.172275),
      (Difficulty::Normal, 0.103365),
      (Difficulty::Hard, 0.034455),
    ] {
      let mut widest = [0.0_f64; 3];
      for _ in 0..20_000 {
        let off = strayed(way, difficulty, &mut rng) - way;
        for (wide, part) in widest.iter_mut().zip([off.x, off.y, off.z]) {
          assert!(part.abs() <= most, "{difficulty:?}: {part}");
          *wide = wide.max(part.abs());
        }
      }
      assert!(widest.iter().all(|w| *w > 0.9 * most), "{widest:?}");
    }
  }

  #[test]
  fn r690_the_base_lies_round_2_and_a_little_more_on_each_step() {
    let mut rng = Rng::new(691);
    for (difficulty, middle) in [
      (Difficulty::Easy, 2.11),
      (Difficulty::Normal, 2.22),
      (Difficulty::Hard, 2.33),
    ] {
      let n = 20_000_u32;
      let mut sum = 0.0_f64;
      for _ in 0..n {
        let base = base_damage(difficulty, &mut rng);
        assert!((base - middle).abs() <= BASE_LUCK, "{base}");
        sum += base;
      }
      let mean = sum / f64::from(n);
      assert!((mean - middle).abs() < 0.01, "{difficulty:?}: {mean}");
    }
  }

  #[test]
  #[should_panic(expected = "no creature shoots on Peaceful")]
  fn r690_there_is_no_shot_on_peaceful() {
    base_damage(Difficulty::Peaceful, &mut Rng::new(1));
  }
}
