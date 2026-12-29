//! Thrown: one whom the wave out of the well of a tower has pushed off its
//! crown, and what each step of his way down is (docs/dragon_design.md,
//! 24.2; R702).
//!
//! HE FALLS BY THE RULES OF ANY FALL. The pull and the air do to him what
//! they do everywhere in the End, and he moves by `Body::travel`. Only his
//! level speed is given to him anew before each step: it is the one that the
//! air would have left him, had nothing come between. So a parapet that he
//! has to be lifted over does not end his flight, and whichever way he
//! steers, he comes down where the wave has thrown him.
//!
//! It knows no world and no player, so it is tested alone. Every figure is
//! our own (APPROX, R702).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The speed with which the wave lifts him, in blocks a tick: some 5 blocks
/// high, over any parapet (APPROX, R702).
const UP: f64 = 0.8;

/// The share of the way that is left which he goes in a tick, level: what
/// the air takes of a speed in a tick, as `Body::travel` of haiku_player has
/// it. So he flies as one who was given a single push.
const SHARE: f64 = 0.09;

/// So many ticks the wave holds him: whoever comes down on something within
/// them, since a stair over his head has stopped him, is lifted anew
/// (APPROX, R702).
const HOLDS: u32 = 10;

/// The longest flight in ticks (APPROX, R702): twice as long as one from the
/// highest layer of the End takes. After it he falls as anybody does.
const LONGEST: u32 = 200;

/// One who is farther from his last place than this, in blocks, was taken
/// away by something else, an ender pearl say (APPROX, R702). His fastest
/// step is 4 long.
const TORN_AWAY: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The flight of one who is pushed off a tower. Runtime only: after a load
/// he falls straight down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Thrown {
  /// Over which place he comes down. Its height does not matter.
  goal: Vec3,
  /// The steps that he has made.
  steps: u32,
  /// Where his feet were before the last of them.
  last: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Thrown {
  /// The flight to `goal` of one whose feet are at `at`.
  pub(crate) fn new(at: Vec3, goal: Vec3) -> Thrown {
    Thrown {
      goal,
      steps: 0,
      last: at,
    }
  }

  /// Whether the wave still holds him (`HOLDS`). So long not even water in
  /// which he stands up there keeps him from it.
  pub(crate) fn is_held(&self) -> bool {
    self.steps < HOLDS
  }

  /// The velocity of his next step, or `None` when his flight is over. His
  /// feet are at `at`, `up` is the upright speed that he has, and `rests`
  /// says whether he has come down on something.
  pub(crate) fn step(
    &mut self,
    at: Vec3,
    up: f64,
    rests: bool,
  ) -> Option<Vec3> {
    let torn_away = (at - self.last).length() > TORN_AWAY;
    let lands = rests && !self.is_held();
    if torn_away || lands || self.steps >= LONGEST {
      return None;
    }
    let up = if self.steps == 0 || rests { UP } else { up };
    self.steps += 1;
    self.last = at;
    let way = self.goal - at;
    Some(Vec3::new(way.x * SHARE, up, way.z * SHARE))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::skyfall::after_air;

  /// The pull of the End on a player.
  const PULL: f64 = 0.064;

  /// Lets one fly from the origin, `high` blocks over the ground, to a goal
  /// 20 blocks to the east, who is pushed by `aside` in each step. Returns
  /// the ticks, where he came down, and how high he was at the most.
  fn fly(high: f64, aside: Vec3) -> (u32, Vec3, f64) {
    let mut at = Vec3::new(0.0, high, 0.0);
    let mut thrown = Thrown::new(at, Vec3::new(20.0, 0.0, 0.0));
    let (mut up, mut top, mut ticks) = (0.0, at.y, 0);
    while let Some(step) = thrown.step(at, up, at.y <= 0.0) {
      at = at + step + aside;
      top = top.max(at.y);
      up = after_air(step.y, PULL);
      ticks += 1;
    }
    (ticks, at, top)
  }

  #[test]
  fn r702_he_comes_down_where_the_wave_throws_him_however_he_steers() {
    let (ticks, at, top) = fly(100.0, Vec3::ZERO);
    assert_eq!(ticks, 83, "from the gallery");
    assert!((at.x - 20.0).abs() < 0.02 && at.z == 0.0, "{at:?}");
    assert!((104.0..105.0).contains(&top), "{top}");
    assert_eq!(fly(116.0, Vec3::ZERO).0, 90, "from the rim of the glass");
    // What he steers by in the air in a tick, `AIR_ACCEL` of haiku_player.
    for (x, z) in [(0.02, 0.0), (-0.02, 0.0), (0.0, 0.02)] {
      let (_, steered, _) = fly(100.0, Vec3::new(x, 0.0, z));
      let beside = (steered - at).horizontal_length();
      assert!(beside < 0.3, "{beside} beside it");
    }
  }

  #[test]
  fn r702_the_wave_lifts_anew_whom_a_ceiling_has_stopped() {
    let at = Vec3::new(0.0, 300.0, 0.0);
    let mut thrown = Thrown::new(at, Vec3::new(20.0, 0.0, 0.0));
    let first = thrown.step(at, 0.0, true).expect("it takes him");
    let wanted = Vec3::new(1.8, 0.8, 0.0);
    assert!((first - wanted).length() < 1e-9, "{first:?}");
    for _ in 1..HOLDS {
      assert!(thrown.is_held());
      let again = thrown.step(at, -0.06, true).expect("it holds him");
      assert_eq!(again.y, UP);
    }
    assert!(!thrown.is_held());
    assert_eq!(thrown.step(at, -0.06, true), None, "he has come down");
  }

  #[test]
  fn r702_who_is_taken_elsewhere_is_let_go() {
    let at = Vec3::new(0.0, 300.0, 0.0);
    let mut thrown = Thrown::new(at, Vec3::new(20.0, 0.0, 0.0));
    let step = thrown.step(at, 0.0, false).expect("it takes him");
    let next = at + step;
    let falls = thrown.step(next, -3.1, false).expect("he flies on");
    assert_eq!(falls.y, -3.1);
    let pearl = next + Vec3::new(0.0, 9.0, 0.0);
    assert_eq!(thrown.step(pearl, 0.0, false), None);
    let mut long = Thrown::new(at, at);
    let flies = |_: &u32| long.step(at, 0.0, false).is_some();
    let steps = (0..1_000_u32).take_while(flies).count();
    assert_eq!(steps, LONGEST as usize);
  }
}
