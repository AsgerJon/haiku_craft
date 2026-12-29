//! Where one comes down whom the dragon throws, and the rule that no throw
//! of hers ends near the edge of the stage or near a gate
//! (docs/dragon_design.md, 6.5; R645). Pure: it knows the plan of the stage
//! and no block, so a wall may stop him sooner.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{EndGate, Vec3};
use haiku_gen::StagePlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from the edge and from the portal cells of a gate a throw ends at
/// least, in blocks (docs/dragon_design.md, 12).
const KEEPS: (f64, f64) = (10.0, 6.0);

/// The gates of the stage.
const GATES: [EndGate; 3] =
  [EndGate::Home, EndGate::Old, EndGate::Harbour];

/// The steps in which a throw is turned toward the middle, in degrees
/// (APPROX, R645).
const STEP: f64 = 10.0;

/// In so many directions a throw is tried when none toward the middle will
/// do (APPROX, R645).
const AROUND: u32 = 36;

/// What becomes of his speed in a tick in the air: the part of it that he
/// keeps level, his weight in the End, and the part that he keeps of the
/// fall (Spec 5.3; R626).
const AIR: (f64, f64, f64) = (0.91, 0.064, 0.98);

/// How far he slides when he has come down, in parts of the speed that he
/// has left (APPROX, R645: the ground takes 45 of 100 parts in a tick).
const SLIDES: f64 = 1.2;

/// The most ticks of a throw that are reckoned with (APPROX, R645): after
/// them he goes no farther level.
const MOST: u32 = 120;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far a throw takes him, level, until he lies `down` blocks under the
/// place where he was. `out` is its speed level and `up` that upward, in
/// blocks a tick.
fn reach(out: f64, up: f64, down: f64) -> f64 {
  let (keeps, weight, sinks) = AIR;
  let (mut out, mut up) = (out, up);
  let (mut far, mut high) = (0.0, 0.0);
  for _ in 0..MOST {
    far += out;
    high += up;
    if high <= -down {
      break;
    }
    out *= keeps;
    up = (up - weight) * sinks;
  }
  far + out * SLIDES
}

/// How well the place (`x`, `z`) keeps from the edge and from the gates: 1
/// or more when it does as `KEEPS` says, and less and less the nearer it is.
fn safety(plan: &StagePlan, x: f64, z: f64) -> f64 {
  let (from_edge, from_gate) = KEEPS;
  let gates = GATES.into_iter().flat_map(|gate| plan.gate(gate));
  let away = gates.map(|cell| {
    let at = cell.center();
    (at.x - x).hypot(at.z - z)
  });
  let gate = away.fold(f64::INFINITY, f64::min);
  (plan.to_rim(x, z) / from_edge).min(gate / from_gate)
}

/// The throw `throw` of one whose feet are at `feet`, turned as far toward
/// the middle of the stage as it has to be so that it ends neither near the
/// edge nor near a gate. How far and how high it goes stays as it is.
///
/// One who stands at the edge already may be thrown too little to come away
/// from it. He goes the way that leads him away best.
pub(crate) fn turned_in(feet: Vec3, throw: Vec3, plan: &StagePlan) -> Vec3 {
  let out = throw.horizontal_length();
  if out <= 0.0 {
    return throw;
  }
  let ground = f64::from(StagePlan::TOP + 1);
  let far = reach(out, throw.y, (feet.y - ground).max(0.0));
  let score = |angle: f64| {
    let (sin, cos) = angle.sin_cos();
    safety(plan, feet.x + cos * far, feet.z + sin * far)
  };
  let along = throw.z.atan2(throw.x);
  if score(along) >= 1.0 {
    return throw;
  }
  let middle = plan.middle();
  let (x, z) = (f64::from(middle.x) - feet.x, f64::from(middle.z) - feet.z);
  // The shorter way round to the middle, from minus to plus a half turn.
  let (sin, cos) = (z.atan2(x) - along).sin_cos();
  let turn = sin.atan2(cos);
  let step = STEP.to_radians();
  let steps = (turn.abs() / step).ceil() as u32;
  let mut inward = (1..=steps).map(|k| {
    let turned = (step * f64::from(k)).min(turn.abs());
    along + turned * turn.signum()
  });
  let around =
    (0..AROUND).map(|k| TAU * f64::from(k) / f64::from(AROUND));
  let angle = inward
    .find(|angle| score(*angle) >= 1.0)
    .or_else(|| around.max_by(|a, b| score(*a).total_cmp(&score(*b))))
    .expect("there are 36 directions");
  let (sin, cos) = angle.sin_cos();
  Vec3::new(cos * out, throw.y, sin * out)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{BlockPos, Rng};

  use super::*;

  /// The seed of the stage of these tests.
  const SEED: i64 = 645;

  /// The throws of the fight: the brush, the wind of her wings, a blow at a
  /// ruin and the blow of his own hand, each level and up.
  const THROWS: [(f64, f64); 4] =
    [(2.4, 1.1), (1.4, 0.6), (1.4, 0.6), (1.8, 0.8)];

  /// The place on the ground `x` east and `z` south of the middle.
  fn ground(plan: &StagePlan, x: f64, z: f64) -> Vec3 {
    let BlockPos { x: east, y, z: south } = plan.middle();
    Vec3::new(f64::from(east) + x, f64::from(y), f64::from(south) + z)
  }

  /// Where a throw from `feet` ends.
  fn end(feet: Vec3, throw: Vec3) -> Vec3 {
    let out = throw.horizontal_length();
    let far = reach(out, throw.y, 0.0);
    feet + Vec3::new(throw.x, 0.0, throw.z) * (far / out)
  }

  #[test]
  fn r645_a_brush_throws_him_25_blocks_and_a_gust_one() {
    let brush = reach(2.4, 1.1, 0.0);
    assert!((25.0..26.5).contains(&brush), "{brush}");
    let wind = reach(1.4, 0.6, 0.0);
    assert!((12.0..14.5).contains(&wind), "{wind}");
    let hand = reach(1.8, 0.8, 0.0);
    assert!((17.0..19.5).contains(&hand), "{hand}");
    let gust = reach(0.5, 0.0, 0.0);
    assert!((0.9..1.3).contains(&gust), "{gust}");
    // From high up he comes farther, but not without end.
    let falls = reach(1.4, 0.6, 80.0);
    assert!(falls > wind && falls < 1.4 / 0.09 + 0.1, "{falls}");
  }

  #[test]
  fn r645_a_throw_that_ends_well_is_left_as_it_is() {
    let plan = StagePlan::of_seed(SEED);
    let throw = Vec3::new(-2.4, 1.1, 0.3);
    let feet = ground(&plan, 40.0, -10.0);
    assert_eq!(turned_in(feet, throw, &plan), throw);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let edge = ground(&plan, 0.0, -130.0);
    assert_eq!(turned_in(edge, up, &plan), up);
  }

  #[test]
  fn r645_no_throw_ends_near_the_edge_or_a_gate() {
    let plan = StagePlan::of_seed(SEED);
    let mut rng = Rng::new(645);
    let (mut turned, mut near) = (0, 0);
    let mut places = 0;
    while places < 10_000 {
      let mut one = |far: f64| (2.0 * rng.next_f64() - 1.0) * far;
      let feet = ground(&plan, one(145.0), one(145.0));
      let angle = one(std::f64::consts::PI);
      let (x, z) = (feet.x.floor() as i32, feet.z.floor() as i32);
      if plan.ground(x, z).is_none() {
        continue;
      }
      places += 1;
      let (out, up) = THROWS[places % THROWS.len()];
      let throw = Vec3::new(angle.cos() * out, up, angle.sin() * out);
      let kept = turned_in(feet, throw, &plan);
      assert!((kept.length() - throw.length()).abs() < 1e-9);
      assert_eq!(kept.y, up);
      turned += u32::from(kept != throw);
      let at = end(feet, kept);
      let safe = safety(&plan, at.x, at.z);
      if safe >= 1.0 - 1e-6 {
        continue;
      }
      // It happens to one alone who stands where the shore is narrow.
      near += 1;
      let before = plan.to_rim(feet.x, feet.z);
      assert!(before < KEEPS.0, "{feet:?} is {before} from the edge");
      let after = plan.to_rim(at.x, at.z);
      assert!(after > before && after > 2.0, "{before} to {after}");
    }
    assert!(turned > 500, "{turned} were turned");
    assert!(near < 200, "{near} end too near");
  }

  #[test]
  fn r645_it_is_turned_toward_the_middle_and_past_the_gates() {
    let plan = StagePlan::of_seed(SEED);
    // North of the middle, thrown north: he goes back by the shorter way.
    let feet = ground(&plan, 0.0, -125.0);
    let kept = turned_in(feet, Vec3::new(0.3, 1.1, -2.38), &plan);
    let at = end(feet, kept);
    assert!(plan.to_rim(at.x, at.z) >= 10.0, "{at:?}");
    assert!(kept.x > 0.0, "to the side on which he was going: {kept:?}");
    // Before the stump, thrown south among the gates.
    let feet = ground(&plan, 0.0, 104.0);
    let kept = turned_in(feet, Vec3::new(0.0, 1.1, 2.4), &plan);
    let at = end(feet, kept);
    assert!(safety(&plan, at.x, at.z) >= 1.0, "{at:?}");
    // At the very edge a gust leads him inland, if only by a block.
    let feet = ground(&plan, 0.0, -134.0);
    let kept = turned_in(feet, Vec3::new(0.5, 0.0, 0.0), &plan);
    assert!(kept.z > 0.45, "{kept:?}");
  }
}
