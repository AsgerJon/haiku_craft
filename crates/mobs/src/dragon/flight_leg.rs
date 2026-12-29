//! FlightLeg: a piece of the flight of the dragon (docs/dragon_design.md,
//! 6.3 and 20; R645).
//!
//! It is a curve of the third degree in time, `Leg` of the program in
//! section 20: at both ends place, way and speed are given, so two legs that
//! share a `Course` go over into each other without a jerk. It is known
//! before she flies it, and is looked at in each of its ticks (`Limits`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use super::course::Course;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The least ticks of a leg whose time follows from its length (APPROX,
/// R645, as in the program).
const SHORTEST: f64 = 6.0;

/// The speed below which her way is not that of her motion any more
/// (structural).
const STILL: f64 = 1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The way from one course to another in a number of ticks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightLeg {
  /// Where and how it begins.
  from: Course,
  /// Where and how it ends.
  to: Course,
  /// How far she would come in the time of the leg if she flew on as she
  /// begins.
  out: Vec3,
  /// The same as she ends.
  home: Vec3,
  /// How long it lasts.
  ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FlightLeg {
  /// The leg whose ticks are those of a straight way at the mean of both
  /// speeds, times `slack`: a little over 1 when it is nearly straight, 1.2
  /// for a wide turn.
  ///
  /// # Panics
  ///
  /// When she stands at both ends.
  pub fn new(from: Course, to: Course, slack: f64) -> FlightLeg {
    let mean = 0.5 * (from.speed + to.speed);
    assert!(mean > 0.0, "a leg from rest to rest has no time of its own");
    let ticks = slack * (to.at - from.at).length() / mean;
    let ticks = ticks.round_ties_even().max(SHORTEST) as u32;
    FlightLeg::in_ticks(from, to, ticks)
  }

  /// The leg that lasts `ticks`.
  ///
  /// # Panics
  ///
  /// When `ticks` is 0.
  pub fn in_ticks(from: Course, to: Course, ticks: u32) -> FlightLeg {
    assert!(ticks > 0, "a leg lasts one tick at least");
    let time = f64::from(ticks);
    FlightLeg {
      from,
      to,
      out: from.way * (from.speed * time),
      home: to.way * (to.speed * time),
      ticks,
    }
  }

  /// How long it lasts.
  pub fn ticks(&self) -> u32 {
    self.ticks
  }

  /// Her place after `tick` ticks. Before the beginning and after the end it
  /// is that of the end in question.
  pub fn at(&self, tick: f64) -> Vec3 {
    let u = self.share(tick);
    let (uu, uuu) = (u * u, u * u * u);
    self.from.at * (2.0 * uuu - 3.0 * uu + 1.0)
      + self.out * (uuu - 2.0 * uu + u)
      + self.to.at * (3.0 * uu - 2.0 * uuu)
      + self.home * (uuu - uu)
  }

  /// Her motion after `tick` ticks, in blocks a tick.
  pub fn motion(&self, tick: f64) -> Vec3 {
    let u = self.share(tick);
    let uu = u * u;
    let gone = (self.to.at - self.from.at) * (6.0 * u - 6.0 * uu)
      + self.out * (3.0 * uu - 4.0 * u + 1.0)
      + self.home * (3.0 * uu - 2.0 * u);
    gone * (1.0 / f64::from(self.ticks))
  }

  /// Where she is and how she flies after `tick` ticks.
  pub fn course(&self, tick: u32) -> Course {
    let tick = f64::from(tick);
    let motion = self.motion(tick);
    let speed = motion.length();
    let way = if speed > STILL {
      motion * (1.0 / speed)
    } else {
      self.to.way
    };
    Course {
      at: self.at(tick),
      way,
      speed,
    }
  }

  /// How it ends.
  pub fn end(&self) -> Course {
    self.to
  }

  /// The greatest turn from one tick to the next, in degrees, and the least
  /// and the greatest speed.
  pub fn bends(&self) -> (f64, f64, f64) {
    let mut before = self.motion(0.0);
    let mut turn = 0.0_f64;
    let (mut least, mut most) = (before.length(), before.length());
    for tick in 1..=self.ticks {
      let motion = self.motion(f64::from(tick));
      let both = before.length() * motion.length();
      let straight = if both > STILL {
        (before.dot(motion) / both).clamp(-1.0, 1.0)
      } else {
        -1.0
      };
      turn = turn.max(straight.acos().to_degrees());
      least = least.min(motion.length());
      most = most.max(motion.length());
      before = motion;
    }
    (turn, least, most)
  }

  /// Which share of its time has gone after `tick` ticks.
  fn share(&self, tick: f64) -> f64 {
    (tick / f64::from(self.ticks)).clamp(0.0, 1.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The first leg of her coming, about a middle at x 0 and z 0 with the
  /// ground at layer 199, and the second one behind it.
  fn coming() -> [FlightLeg; 2] {
    let south = Vec3::new(0.0, 0.0, 1.0);
    let from = Course::new(
      Vec3::new(50.0, 349.0, -170.0),
      Vec3::new(-0.15, -0.55, 1.0),
      1.2,
    );
    let by = Course::new(Vec3::new(6.0, 234.0, 8.0), south, 1.5);
    let (sin, cos) = 72.0_f64.to_radians().sin_cos();
    let at = Vec3::new(124.0 * cos, 283.0, 124.0 * sin);
    let to = Course::new(at, Vec3::new(sin, 0.0, -cos), 0.95);
    [
      FlightLeg::new(from, by, 1.05),
      FlightLeg::new(by, to, 1.12),
    ]
  }

  /// Checks that two points are the same but for the places that the program
  /// has printed.
  fn same(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-5, "{a:?} is not {b:?}");
  }

  #[test]
  fn r645_a_leg_is_that_of_the_program() {
    // Worked out by the program of section 20 of docs/dragon_design.md.
    let [down, up] = coming();
    assert_eq!((down.ticks(), up.ticks()), (168, 114));
    let (turn, least, most) = down.bends();
    assert!((turn - 0.744_228).abs() < 1e-5, "{turn}");
    assert!((least - 1.2).abs() < 1e-9 && (most - 1.5).abs() < 1e-9);
    let (turn, least, most) = up.bends();
    assert!((turn - 2.889_028).abs() < 1e-5, "{turn}");
    assert!((least - 0.755_237).abs() < 1e-5, "{least}");
    assert!((most - 1.544_669).abs() < 1e-5, "{most}");
    same(down.at(84.0), Vec3::new(24.716_146, 279.459_201, -90.607_639));
    same(up.at(57.0), Vec3::new(9.284_126, 258.5, 88.523_822));
    same(up.motion(57.0), Vec3::new(0.199_362, 0.644_737, 1.144_852));
  }

  #[test]
  fn r645_two_legs_join_in_place_way_and_speed() {
    let [down, up] = coming();
    let (end, begins) = (down.course(168), up.course(0));
    same(end.at, begins.at);
    same(end.way, begins.way);
    assert!((end.speed - 1.5).abs() < 1e-9);
    assert!((begins.speed - 1.5).abs() < 1e-9);
    assert_eq!(down.end().at, end.at);
    // Before the beginning and after the end she is at the ends.
    assert_eq!(up.at(-3.0), up.at(0.0));
    assert_eq!(up.at(400.0), up.at(114.0));
    let timed = FlightLeg::in_ticks(down.course(0), down.end(), 90);
    assert_eq!(timed.ticks(), 90);
    same(timed.at(90.0), end.at);
  }

  #[test]
  fn r645_one_who_hovers_still_has_a_way() {
    let east = Vec3::new(1.0, 0.0, 0.0);
    let here = Course {
      at: Vec3::ZERO,
      way: east,
      speed: 0.0,
    };
    let still = FlightLeg::in_ticks(here, here, 20);
    assert_eq!(still.course(10).way, east);
    assert_eq!(still.course(10).speed, 0.0);
  }
}
