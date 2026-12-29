//! The ways of the dragon to what is left of a tower and round it
//! (docs/dragon_design.md, 6.3, 7.2, 7.3, 20 and 24.1; R645, R701).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::{PI, TAU};

use haiku_core::Vec3;

use crate::dragon::course::Course;
use crate::dragon::flight_leg::FlightLeg;
use crate::dragon::limits::Limits;
use crate::dragon::skyline::{around, sense_about, Skyline};
use crate::dragon::ways::rings::WINGS;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sides of a ruin, one blow each.
pub(crate) const SIDES: u8 = 6;

/// The ticks from blow to blow.
pub(crate) const EACH: u32 = 30;

/// The radius of the circle on which she goes round a ruin, in blocks: she
/// banks into it, and the tip of her inner wing comes to the wall. So she
/// rakes it with her wing and does not fly through it (R701; 15 before, on
/// which half of her went through the crown of the ruin).
const REACH: f64 = 40.0;

/// How many layers over the ground she comes to it.
const HEIGHT: f64 = 47.0;

/// How many layers she sinks from blow to blow, and how low.
const SINKS: (f64, f64) = (2.0, 30.0);

/// Her speed on that circle: from side to side in the time between two
/// blows.
const ROUND: f64 = REACH * TAU / SIDES as f64 / EACH as f64;

/// How many places of the circle are tried, from either side.
const PLACES: u32 = 24;

/// How much longer a way there takes than a straight one.
const BOW: f64 = 1.15;

/// A way there of fewer ticks than this is none.
const SHORTEST: i64 = 6;

/// What a way there holds: the turn in degrees, the speeds, and how far she
/// keeps from the other towers.
const LIMITS: Limits<'static> = Limits {
  turn: 6.0,
  speeds: (0.3, 2.2),
  wall: 14.0,
  wings: Some(WINGS),
  floor: None,
  him: None,
};

// Every figure here is our own (APPROX, R645), worked out by the program in
// section 20 of the design.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The quickest way to the ruin `tower` that lasts `limit` ticks at most.
/// `him` is he and how far she keeps from him.
pub(crate) fn quickest(
  sky: &Skyline,
  her: Course,
  tower: usize,
  limit: i64,
  him: Option<(Vec3, f64)>,
) -> Option<FlightLeg> {
  let sky = sky.without(tower);
  let limits = Limits { him, ..LIMITS };
  let mut ways: Vec<FlightLeg> = ends(&sky, tower)
    .map(|to| FlightLeg::new(her, to, BOW))
    .filter(|leg| i64::from(leg.ticks()) <= limit)
    .collect();
  ways.sort_by_key(FlightLeg::ticks);
  ways.into_iter().find(|leg| limits.admits(leg, &sky))
}

/// The quickest way to the ruin `tower`, however long it is. One that comes
/// nearer to him than `him` has it is taken only when there is no other.
pub(crate) fn soonest(
  sky: &Skyline,
  her: Course,
  tower: usize,
  him: Option<(Vec3, f64)>,
) -> Option<FlightLeg> {
  let way =
    |him: Option<(Vec3, f64)>| quickest(sky, her, tower, i64::MAX, him);
  way(him).or_else(|| him.and_then(|_| way(None)))
}

/// The way to the ruin `tower` that lasts `ticks`, keeps from him as `him`
/// has it, and turns least.
pub(crate) fn in_time(
  sky: &Skyline,
  her: Course,
  tower: usize,
  ticks: i64,
  him: Option<(Vec3, f64)>,
) -> Option<FlightLeg> {
  let ticks = u32::try_from(ticks.max(0)).expect("a way lasts some ticks");
  if i64::from(ticks) < SHORTEST {
    return None;
  }
  let sky = sky.without(tower);
  let limits = Limits { him, ..LIMITS };
  ends(&sky, tower)
    .map(|to| FlightLeg::in_ticks(her, to, ticks))
    .filter(|leg| limits.admits(leg, &sky))
    .min_by(|a, b| a.bends().0.total_cmp(&b.bends().0))
}

/// The leg from her place at the ruin `tower` to where the next side is
/// under her.
pub(crate) fn round_ruin(
  sky: &Skyline,
  her: Course,
  tower: usize,
) -> FlightLeg {
  let pit = sky.field.towers[tower].pit;
  let (sinks, lowest) = SINKS;
  let y = (her.at.y - sinks).max(sky.top() + lowest);
  let sense = sense_about(pit, her);
  let from = her.at - pit;
  let angle = from.z.atan2(from.x) + sense * TAU / f64::from(SIDES);
  let (at, way) = around(pit, y, angle, REACH, sense);
  FlightLeg::in_ticks(her, Course::new(at, way, ROUND), EACH)
}

/// The side of the tower round `pit` on which `at` is, 0 to 5, as the record
/// and the stones count them (docs/dragon_design.md, 7.3).
pub(crate) fn side_of(pit: Vec3, at: Vec3) -> u8 {
  let angle = (at.z - pit.z).atan2(at.x - pit.x);
  let side = (angle + PI) / TAU * f64::from(SIDES);
  (side as u8).min(SIDES - 1)
}

/// The ends of the ways to the ruin `tower`: places on the circle round it,
/// each of them from both sides. None lies between two sides of the ruin.
fn ends(sky: &Skyline, tower: usize) -> impl Iterator<Item = Course> {
  let pit = sky.field.towers[tower].pit;
  let y = sky.top() + HEIGHT;
  (0..PLACES).flat_map(move |k| {
    let angle = TAU * (f64::from(k) + 0.5) / f64::from(PLACES);
    [1.0, -1.0].map(|sense| {
      let (at, way) = around(pit, y, angle, REACH, sense);
      Course::new(at, way, ROUND)
    })
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{Tower, TowerStage};

  use super::*;
  use crate::dragon::disc::stage;
  use crate::dragon::ways::rings::{homeward, CRUISE, RINGS};

  /// The stage on which the tower `torn` has just blown up.
  fn ruined(torn: usize) -> Skyline {
    let mut towers = [Tower::default(); 4];
    towers[torn].stage = TowerStage::Torn;
    Skyline::of(stage(), &towers)
  }

  #[test]
  fn r645_she_strikes_each_side_of_a_ruin_once() {
    let mut found = 0;
    for tower in 0..4 {
      let sky = ruined(tower);
      let pit = stage().towers[tower].pit;
      for k in 0..24 {
        let angle = f64::from(k * 15).to_radians();
        let ring = RINGS[(k % 2) as usize];
        let sense = if k % 3 == 0 { -1.0 } else { 1.0 };
        let (at, way) = sky.on_ring(angle, ring, sense);
        let her = Course::new(at, way, CRUISE);
        let Some(way) = soonest(&sky, her, tower, None) else {
          continue;
        };
        found += 1;
        assert!(way.ticks() <= 409, "{} ticks", way.ticks());
        let mut her = way.end();
        let mut struck = 1_u8 << side_of(pit, her.at);
        for _ in 1..SIDES {
          let leg = round_ruin(&sky, her, tower);
          assert_eq!(leg.ticks(), 30);
          assert!(leg.bends().0 <= 6.0);
          her = leg.end();
          struck |= 1 << side_of(pit, her.at);
        }
        assert_eq!(struck, 63, "tower {tower}, from {k}");
        // 47 layers up at the first blow, 37 at the last, and off again.
        assert!((her.at.y - sky.top() - 37.0).abs() < 1e-9);
        let (off, _) = homeward(&sky.without(tower), her);
        assert!(off.ticks() <= 130, "{} ticks", off.ticks());
      }
    }
    // From here and there she has to go on round first.
    assert!(found >= 70, "{found} of 96");
  }

  #[test]
  fn r645_a_way_there_lasts_as_long_as_it_is_asked_to() {
    let sky = ruined(1);
    let (at, way) = sky.on_ring(3.0, RINGS[1], 1.0);
    let her = Course::new(at, way, CRUISE);
    let way = in_time(&sky, her, 1, 200, None).expect("there is one");
    assert_eq!(way.ticks(), 200);
    assert!(way.bends().0 <= 6.0);
    assert_eq!(in_time(&sky, her, 1, 5, None), None);
    assert_eq!(in_time(&sky, her, 1, -40, None), None);
    assert_eq!(quickest(&sky, her, 1, 30, None), None);
  }

  #[test]
  fn r645_a_way_to_a_ruin_near_him_is_taken_only_when_there_is_no_other() {
    let sky = ruined(0);
    let pit = stage().towers[0].pit;
    // He hangs in the middle of her circle round the ruin: each of its
    // places is 40 blocks from him, so no way there keeps 42 from him.
    let within = Vec3::new(pit.x, sky.top() + HEIGHT, pit.z);
    // He stands on the outermost plank of the Stack, 14 from its middle.
    let stack = stage().towers[3].pit;
    let plank = Vec3::new(stack.x, sky.top() + 110.0, stack.z - 14.0);
    for k in 0..24 {
      let ring = RINGS[(k % 2) as usize];
      let angle = f64::from(k * 15).to_radians();
      let (at, way) = sky.on_ring(angle, ring, 1.0);
      let her = Course::new(at, way, CRUISE);
      let near = Some((within, 42.0));
      assert_eq!(quickest(&sky, her, 0, i64::MAX, near), None);
      assert_eq!(in_time(&sky, her, 0, 200, near), None);
      let any = soonest(&sky, her, 0, None);
      assert_eq!(soonest(&sky, her, 0, near), any, "from {k}");
      let him = Some((plank, 30.0));
      let Some(way) = soonest(&sky, her, 0, him) else {
        continue;
      };
      let far = (0..=way.ticks())
        .map(|tick| (way.at(f64::from(tick)) - plank).length())
        .fold(f64::INFINITY, f64::min);
      let only = quickest(&sky, her, 0, i64::MAX, him).is_none();
      assert!(far >= 30.0 || only, "from {k}: {far} from him");
    }
  }

  #[test]
  fn r645_the_sides_are_those_of_the_stones() {
    let pit = stage().towers[2].pit;
    let side = |degrees: f64| {
      let (z, x) = degrees.to_radians().sin_cos();
      side_of(pit, pit + Vec3::new(15.0 * x, 30.0, 15.0 * z))
    };
    assert_eq!(side(-179.0), 0, "the west, going north");
    assert_eq!(side(-90.0), 1);
    assert_eq!(side(-1.0), 2);
    assert_eq!(side(1.0), 3);
    assert_eq!(side(90.0), 4);
    assert_eq!(side(179.0), 5);
    assert_eq!(side(180.0), 5);
  }
}
