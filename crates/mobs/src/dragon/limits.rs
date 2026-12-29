//! Limits: what a leg of the flight of the dragon has to hold
//! (docs/dragon_design.md, 6.3 and 24.1; R645, R701).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use super::flight_leg::FlightLeg;
use super::land::Land;
use super::skyline::Skyline;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The hills of the island are lower than this many layers. Higher up she
/// does not ask for the ground (docs/dragon_design.md, 5: up to 12).
const HILLS: f64 = 13.0;

// Every figure here that is not marked as structural is our own (APPROX,
// R645), as docs/dragon_design.md has it in the places that are named.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The bounds of a leg. It is flown only when it holds them in each of its
/// ticks.
#[derive(Clone, Copy)]
pub(crate) struct Limits<'a> {
  /// The greatest turn from one tick to the next, in degrees.
  pub(crate) turn: f64,
  /// The least and the greatest speed, in blocks a tick.
  pub(crate) speeds: (f64, f64),
  /// How far she keeps from the walls of what stands (`Skyline::wall`).
  pub(crate) wall: f64,
  /// How far the tips of her spread wings keep from them
  /// (`Skyline::clears`). Without it they are not asked for: over what is
  /// low she lifts them (`Room`).
  pub(crate) wings: Option<f64>,
  /// How many layers her heart keeps over the ground, and the land that says
  /// where that is. Without it she may fly as low as the leg does.
  pub(crate) floor: Option<(f64, &'a Land<'a>)>,
  /// Him, and how far she keeps from him.
  pub(crate) him: Option<(Vec3, f64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Limits<'_> {
  /// Whether `leg` holds all of them. It stops at the first tick that does
  /// not.
  pub(crate) fn admits(&self, leg: &FlightLeg, sky: &Skyline) -> bool {
    let bend = self.turn.to_radians().cos();
    let (least, most) = self.speeds;
    let mut before: Option<(Vec3, f64)> = None;
    for tick in 0..=leg.ticks() {
      let tick = f64::from(tick);
      let motion = leg.motion(tick);
      let speed = motion.length();
      if speed < least || speed > most {
        return false;
      }
      if let Some((way, fast)) = before {
        if motion.dot(way) < bend * speed * fast {
          return false;
        }
      }
      let at = leg.at(tick);
      if !self.admits_place(at, sky) {
        return false;
      }
      if self.wings.is_some_and(|keep| !sky.clears(at, motion, keep)) {
        return false;
      }
      before = Some((motion, speed));
    }
    true
  }

  /// Whether she may be at `at`.
  fn admits_place(&self, at: Vec3, sky: &Skyline) -> bool {
    if sky.wall(at) < self.wall {
      return false;
    }
    if self.him.is_some_and(|(him, keep)| (at - him).length() < keep) {
      return false;
    }
    let Some((low, land)) = self.floor else {
      return true;
    };
    let height = at.y - sky.top();
    if height < low {
      return false;
    }
    // The feet of one who stands there are one layer over the ground.
    height >= low + HILLS
      || land.floor(at).is_none_or(|floor| at.y - floor + 1.0 >= low)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
