//! The arithmetic of the fall off the stage of the dragon
//! (docs/dragon_design.md, 8.4 and 8.5; R644): how fast he may fall, how
//! long it takes, and what brings him over the cloth at the harbour.
//!
//! HE FALLS BY THE RULES OF ANY FALL. The pull and the air do to him what
//! they do everywhere in the End, and he moves by `Body::travel`. Before
//! each of his steps this only takes the speed off that is too much for one
//! who shall look round and land well, and turns him gently to his goal.
//!
//! It knows no world and no player, so it is tested alone. Every figure is
//! our own (APPROX, R644).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of his upright speed that the air leaves him in a tick, as
/// `Body::travel` of haiku_player has it.
const AIR_LEAVES: f64 = 0.98;

/// The most that he falls in a tick, in blocks (APPROX, R644).
const FASTEST: f64 = 0.8;

/// The most that he falls in a tick shortly before he lands, in blocks, and
/// from how high over the goal on (APPROX, R644).
const SLOWEST: (f64, f64) = (0.5, 24.0);

/// The most that he goes across in a tick, in blocks (APPROX, R644).
const ACROSS: f64 = 0.8;

/// The share of the way to the wanted speed that his speed across goes in a
/// tick (APPROX, R644).
const TURNS_BY: f64 = 1.0 / 7.0;

/// So many ticks before he lands he is over the goal, and comes straight
/// down (APPROX, R644).
const STRAIGHT_DOWN: u32 = 10;

/// The longest fall that is counted, in ticks (APPROX, R644): far more than
/// one from the highest layer of the End takes.
const LONGEST: u32 = 2_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The upright speed `up` of one who is `high` blocks over his goal, held to
/// what he may fall there.
fn held(up: f64, high: f64) -> f64 {
  let (slowest, from) = SLOWEST;
  let most = if high <= from { slowest } else { FASTEST };
  up.max(-most)
}

/// The upright speed that the air and the pull `pull` leave to one who moved
/// by `up` in the last tick.
pub(crate) fn after_air(up: f64, pull: f64) -> f64 {
  (up - pull) * AIR_LEAVES
}

/// The ticks until one who is `high` blocks over his goal, and moves up by
/// `up` in the coming tick, comes down to it, with the pull `pull` on him.
/// 0 for one who is there, and `LONGEST` at the most.
pub(crate) fn ticks_down(high: f64, up: f64, pull: f64) -> u32 {
  let (mut high, mut up) = (high, up);
  let mut ticks = 0;
  while high > 0.0 && ticks < LONGEST {
    up = held(up, high);
    high += up;
    up = after_air(up, pull);
    ticks += 1;
  }
  ticks
}

/// The velocity with which he makes his next step: `goal` is the way from
/// his feet to where they shall come down, `last` the step of the last tick,
/// `up` the upright speed that he has now, and `pull` the pull on him.
///
/// Across he goes toward the speed that brings him over the goal
/// `STRAIGHT_DOWN` ticks before he lands. That speed is worked out anew in
/// every tick, so whatever turns him aside is made good.
pub(crate) fn led(goal: Vec3, last: Vec3, up: f64, pull: f64) -> Vec3 {
  let high = -goal.y;
  let left = ticks_down(high, up, pull);
  let ticks = left.saturating_sub(STRAIGHT_DOWN).max(1);
  let level = Vec3::new(goal.x, 0.0, goal.z);
  let mut wanted = level * (1.0 / f64::from(ticks));
  let speed = wanted.length();
  if speed > ACROSS {
    wanted = wanted * (ACROSS / speed);
  }
  let before = Vec3::new(last.x, 0.0, last.z);
  let across = before.lerp(wanted, TURNS_BY);
  Vec3::new(across.x, held(up, high), across.z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::f64::consts::TAU;

  use super::*;

  /// The pull of the End on a player.
  const PULL: f64 = 0.064;

  /// The speed with which the explosion throws him up.
  const THROWN: f64 = 3.6;

  /// Lets one fall from `from` to the goal at the origin, thrown up by `up`.
  /// Returns the ticks that it took, where he came down, how high he was at
  /// the most, and his fastest step across.
  fn fall(from: Vec3, up: f64) -> (u32, Vec3, f64, f64) {
    let (mut at, mut last, mut up) = (from, Vec3::ZERO, up);
    let (mut ticks, mut top, mut fastest) = (0, from.y, 0.0_f64);
    while at.y > 0.0 {
      let step = led(-at, last, up, PULL);
      at = at + step;
      top = top.max(at.y);
      fastest = fastest.max(step.horizontal_length());
      up = after_air(step.y, PULL);
      last = step;
      ticks += 1;
      assert!(ticks < 1_200, "he never comes down: {at:?}");
    }
    (ticks, at, top, fastest)
  }

  #[test]
  fn r644_from_everywhere_on_the_stage_he_comes_down_on_the_cloth() {
    // The cloth lies 127 blocks under the ground of the stage, and up to 60
    // blocks beside its middle.
    let from = |far: f64, turn: f64| {
      let turn = turn * TAU / 12.0;
      Vec3::new(24.0 + far * turn.cos(), 127.0, 52.0 + far * turn.sin())
    };
    for far in [0.0, 30.0, 70.0, 110.0, 145.0] {
      for turn in 0..12 {
        let begins = from(far, f64::from(turn));
        let (ticks, at, top, fastest) = fall(begins, THROWN);
        assert!((280..=310).contains(&ticks), "{begins:?}: {ticks}");
        let beside = at.horizontal_length();
        assert!(beside < 2.0, "{begins:?}: {beside} beside it");
        assert!((60.0..63.0).contains(&(top - 127.0)), "{top}");
        assert!(fastest <= 0.8 + 1e-9, "{fastest}");
      }
    }
  }

  #[test]
  fn r644_the_ticks_that_are_left_run_down_one_by_one() {
    let (mut at, mut last, mut up) =
      (Vec3::new(90.0, 127.0, -30.0), Vec3::ZERO, THROWN);
    let mut left = ticks_down(at.y, up, PULL);
    assert_eq!(left, 299, "thrown up for 38 ticks and down from there");
    while at.y > 0.0 {
      assert_eq!(ticks_down(at.y, up, PULL), left);
      let step = led(-at, last, up, PULL);
      let most = if at.y <= 24.0 { 0.5 } else { 0.8 };
      assert!(step.y >= -most, "{step:?} at {at:?}");
      at = at + step;
      up = after_air(step.y, PULL);
      last = step;
      left -= 1;
    }
    assert_eq!(left, 0);
    assert_eq!(ticks_down(0.0, -0.5, PULL), 0, "he is there");
    assert_eq!(ticks_down(1.0e9, 0.0, PULL), LONGEST);
  }

  #[test]
  fn r644_who_missed_it_is_brought_back_as_far_as_the_time_goes() {
    // His wings failed him 300 blocks away, 100 over the quays.
    let (_, at, _, fastest) = fall(Vec3::new(300.0, 100.0, 0.0), -1.0);
    assert!(at.x > 100.0 && at.x < 250.0, "{at:?}");
    assert!(fastest <= 0.8 + 1e-9);
    assert_eq!(led(Vec3::ZERO, Vec3::ZERO, 0.0, PULL), Vec3::ZERO);
  }
}
