//! Fireball: a fireball of the dragon (docs/dragon_design.md, 6.4; R645).
//!
//! It lives in the fight and not in the entity store: it flies 100 blocks
//! over land that may not tick.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{segment_gap, Vec3};

use super::foe::Foe;
use super::land::Land;
use super::meeting::{enters, seen_from};
use crate::ball_pose::BallPose;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How fast it flies, in blocks a tick, straight and without weight (APPROX,
/// docs/dragon_design.md, 6.4; 1.4 before R722).
const SPEED: f64 = 1.8;

/// What part of what he runs until it is there she reckons with, by the
/// chance of the ball (APPROX, the same; R722). Every other ball goes to
/// where he will be, and the others fall behind him and before him. So who
/// stands is struck and who runs straight on is too, and who changes his way
/// goes free. It was 0.6 for each before, and one who kept walking was
/// hardly ever hit.
const LEADS: [f64; 4] = [1.0, 0.5, 1.0, 1.35];

/// How often she works out anew how long the ball will fly to the place at
/// which he will be then (structural).
const GUESSES: u32 = 3;

/// How near it comes to his body when it strikes him straight (APPROX,
/// R645).
const DIRECT: f64 = 0.9;

/// The points of a straight hit, and how far from it the fire of a burst
/// still hurts, less and less (APPROX, docs/dragon_design.md, 6.4).
const BURSTS: (f64, f64) = (6.0, 4.0);

/// The ticks after which it goes out (APPROX, R645: 450 blocks).
const LIVES: u32 = 250;

/// How often the piece of its way in which it has met a block is halved to
/// find the place (structural).
const HALVES: u32 = 6;

/// How high over his feet she aims (APPROX, R645: the middle of his body).
const AIMS: Vec3 = Vec3::new(0.0, 0.9, 0.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of her fireballs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fireball {
  /// Where it was at the beginning of the tick.
  before: Vec3,
  /// Where it is at the end of it.
  at: Vec3,
  /// Its way in blocks a tick.
  velocity: Vec3,
  /// The chance by which it flickers.
  seed: u64,
  /// The ticks that it has flown.
  age: u32,
  /// Whether it breaks blocks.
  pub(crate) breaks: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Fireball {
  /// A ball that leaves her jaw at `from` for where he will be, or nearly.
  pub(crate) fn at_him(
    from: Vec3,
    foe: &Foe,
    breaks: bool,
    seed: u64,
  ) -> Fireball {
    let aim = foe.feet + AIMS;
    let nth = seed % LEADS.len() as u64;
    let run = foe.run() * LEADS[nth as usize];
    let mut goal = aim;
    for _ in 0..GUESSES {
      goal = aim + run * ((goal - from).length() / SPEED);
    }
    let way = goal - from;
    let velocity = if way.length() > DIRECT {
      way.normalized() * SPEED
    } else {
      // He is in her jaws.
      Vec3::new(0.0, -SPEED, 0.0)
    };
    Fireball {
      before: from,
      at: from,
      velocity,
      seed,
      age: 0,
      breaks,
    }
  }

  /// One tick on. Returns the place where it bursts, if it does: at him, or
  /// at the last free place before a block.
  pub(crate) fn tick(
    &mut self,
    foe: Option<&Foe>,
    land: &Land<'_>,
  ) -> Option<Vec3> {
    self.age += 1;
    self.before = self.at;
    let to = self.before + self.velocity;
    let free = |share: f64| {
      (land.free)(self.before, self.before.lerp(to, share))
    };
    let mut end = 1.0;
    let mut stops = !free(1.0);
    if stops {
      let (mut from, mut blocked) = (0.0, 1.0);
      for _ in 0..HALVES {
        let half = 0.5 * (from + blocked);
        if free(half) {
          from = half;
        } else {
          blocked = half;
        }
      }
      end = from;
    }
    if let Some(share) = foe.and_then(|foe| self.strikes(foe, to)) {
      if share <= end {
        end = share;
        stops = true;
      }
    }
    self.at = self.before.lerp(to, end);
    stops.then_some(self.at)
  }

  /// Whether it has gone out.
  pub(crate) fn is_over(&self) -> bool {
    self.age >= LIVES
  }

  /// Where it is `partial` of the way through the last tick.
  pub(crate) fn pose(&self, partial: f64) -> BallPose {
    BallPose {
      at: self.before.lerp(self.at, partial),
      velocity: self.velocity,
      seed: self.seed,
    }
  }

  /// The share of its way to `to` at which it strikes him, if it does.
  fn strikes(&self, foe: &Foe, to: Vec3) -> Option<f64> {
    let his = (foe.before, foe.feet);
    let way = seen_from((self.before, to), his);
    let (low, high) = foe.body();
    let (low, high) = (low - foe.feet, high - foe.feet);
    let (_, _, tall) = segment_gap(way, (low, high));
    enters(way, low.lerp(high, tall), DIRECT)
  }
}

/// The points of a burst at `at` for him, before difficulty and armour: all
/// of them for one whom the ball has struck, then less and less.
pub(crate) fn burst_harm(at: Vec3, foe: &Foe) -> f32 {
  let (most, reach) = BURSTS;
  let far = (segment_gap((at, at), foe.body()).0 - DIRECT).max(0.0);
  (most * (1.0 - far / (reach - DIRECT)).max(0.0)) as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Tower;

  use super::*;
  use crate::dragon::disc::{stage, Disc};
  use crate::dragon::man::foe_at;

  /// Where a ball of the chance `seed` from `from` bursts at one who runs
  /// `run` each tick from the middle on, and `then` from the tick 20 on, and
  /// the points of its fire.
  fn flight(from: Vec3, seed: u64, run: Vec3, then: Vec3) -> (Vec3, f32) {
    let middle = stage().middle;
    let place = |tick: u32| {
      let (first, rest) = (tick.min(20), tick.saturating_sub(20));
      middle + run * f64::from(first) + then * f64::from(rest)
    };
    let foe = foe_at(place(0) - run, place(0));
    let mut ball = Fireball::at_him(from, &foe, false, seed);
    let disc = Disc::of(&[Tower::default(); 4]);
    for tick in 1..300 {
      let foe = foe_at(place(tick - 1), place(tick));
      let at = disc.with(|land| ball.tick(Some(&foe), land));
      if let Some(at) = at {
        return (at, burst_harm(at, &foe));
      }
      assert!(!ball.is_over(), "it flies on for ever");
    }
    panic!("it has met nothing");
  }

  #[test]
  fn r722_who_stands_or_runs_straight_on_is_struck_and_who_turns_is_not() {
    let from = stage().middle + Vec3::new(90.0, 80.0, 20.0);
    for seed in 0..4 {
      let (at, points) = flight(from, seed, Vec3::ZERO, Vec3::ZERO);
      assert!((at - stage().middle).length() < 2.0, "{at:?}");
      assert!((points - 6.0).abs() < 1e-3, "{points}");
    }
    let ways = [
      Vec3::new(0.216, 0.0, 0.0),
      Vec3::new(0.0, 0.0, -0.216),
      Vec3::new(0.2, 0.0, 0.2),
    ];
    for way in ways {
      // Every other ball is where he will be.
      for seed in [0, 2] {
        let (at, points) = flight(from, seed, way, way);
        assert!(points > 5.0, "{way:?}: {points} at {at:?}");
      }
      let aside = Vec3::new(way.z, 0.0, -way.x);
      for then in [way * -1.0, aside] {
        for seed in 0..4 {
          let (at, points) = flight(from, seed, way, then);
          assert_eq!(points, 0.0, "{way:?}, {then:?}, {seed}: {at:?}");
        }
      }
    }
  }

  #[test]
  fn r645_a_tower_catches_a_ball() {
    // From the far side of the Archive, 60 layers up.
    let from = stage().towers[0].pit + Vec3::new(-40.0, 60.0, -40.0);
    let (at, points) = flight(from, 1, Vec3::ZERO, Vec3::ZERO);
    let off = at - stage().towers[0].pit;
    let wall = off.x.abs().max(off.z.abs());
    assert!((11.9..12.2).contains(&wall), "{off:?}");
    assert_eq!(points, 0.0);
  }

  #[test]
  fn r645_the_fire_of_a_burst_fades_with_the_distance() {
    let middle = stage().middle;
    let foe = foe_at(middle, middle);
    let harm =
      |far: f64| burst_harm(middle + Vec3::new(far, 1.0, 0.0), &foe);
    assert_eq!(harm(0.0), 6.0);
    assert_eq!(harm(0.9), 6.0);
    assert!((harm(2.45) - 3.0).abs() < 1e-6);
    assert_eq!(harm(4.0), 0.0);
    assert_eq!(harm(9.0), 0.0);
  }
}
