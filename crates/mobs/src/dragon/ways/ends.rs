//! The ways of the dragon at the beginning and at the end of the story
//! (docs/dragon_design.md, 6.3, 8.1, 8.2, 20 and 24.1; R645, R701): her
//! coming, the way over the middle while the lock breaks, the last ascent,
//! and the way she ploughs over the ground when a hand has struck her.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;
use std::ops::Range;

use haiku_core::Vec3;

use super::rings::CRUISE;
use super::{fan, heading, left_of, level};
use crate::dragon::course::Course;
use crate::dragon::flight_leg::FlightLeg;
use crate::dragon::land::Land;
use crate::dragon::limits::Limits;
use crate::dragon::skyline::Skyline;
use crate::dragon_frame::DragonFrame;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// She comes from here, 30 blocks east and 190 north of the middle and 150
/// layers over the ground, out of the dark behind the far towers. Her wings
/// fill the gap between them (R701).
const COMES_FROM: (Vec3, f64) = (Vec3::new(30.0, 150.0, -190.0), 1.4);

/// The way she flies there.
const COMES_DOWN: Vec3 = Vec3::new(-0.1, -0.5, 1.0);

/// Where she passes over the middle: nearly at it, 42 layers over the
/// ground, southward, and how fast.
const COMES_BY: (Vec3, f64) = (Vec3::new(0.0, 42.0, 8.0), 1.7);

/// Where she comes onto her outer circle then: the angle in degrees, and
/// the circle.
const COMES_ONTO: (f64, (f64, f64)) = (72.0, (150.0, 84.0));

/// The ticks of her two legs then: those of `DragonRecord::COMES`, and the
/// score has the first ones (10.6).
const COMES_IN: (u32, u32) = (168, 114);

/// How high over the ground she hangs while the lock breaks, and how fast
/// she still is when she is there.
const HANGS: (f64, f64) = (32.0, 0.12);

/// How fast she goes there, and the least and the most ticks that it takes.
const TO_HANG: (f64, f64, f64) = (1.7, 40.0, 64.0);

/// How many ticks she tumbles when the sixth arrow has struck.
pub(crate) const TUMBLES: u32 = 24;

/// Her speed after it, how many layers she rises in it, and how steep she
/// flies then. She rears up, or she would roll with her wings in the ground
/// (R701; 7 layers before).
const TUMBLED: (f64, f64, f64) = (0.9, 22.0, 0.35);

/// What part of the way at her mean speed she comes in it.
const STAGGERS: f64 = 0.92;

/// What the tumbling holds: the turn, the walls and the ground. A second try
/// asks for less room.
const TUMBLE_LIMITS: [(f64, f64, f64); 2] =
  [(12.0, 8.0, 4.0), (20.0, 3.0, 3.0)];

/// How many ways are tried for it.
const TUMBLE_WAYS: u32 = 19;

/// The ticks of the last ascent.
pub(crate) const ASCENDS: u32 = 126;

/// How high over the ground it ends, and how fast she is then. She drifts
/// on until she hangs 81 layers up: so high that she falls as long as before
/// she had grown until her head is on the ground (R701; 56 before).
const SUMMIT: (f64, f64) = (79.6, 0.35);

/// A single leg of it that turns no more than this in a tick is good enough.
const GENTLE: f64 = 6.0;

/// How many ways of two legs are tried else.
const BOWS: u32 = 64;

/// Where the two legs meet: how far from the middle, how many layers over
/// the ground, and how fast she is there.
const MEETS: ([f64; 2], f64, f64) = ([30.0, 55.0], 44.0, 1.1);

/// The way she flies there: along the circle, toward the middle and up.
const MEETS_WAY: (f64, f64, f64) = (0.8, 0.6, 0.35);

/// How far the ascent keeps from a ruin and from the ground.
const ASCENT_ROOM: f64 = 4.0;

/// How high her heart is over the feet of one who stands where she lies.
pub(crate) const LIES: f64 = DragonFrame::RESTS;

/// How long she ploughs a way of so many blocks at so many blocks a tick,
/// times their quotient, and her speed at the end of it.
const PLOUGHS: (f64, f64) = (1.5, 0.06);

/// The least ticks of it.
const LEAST_PLOUGH: f64 = 6.0;

/// The ways that she may plough, in three goes: first as far as she can by
/// up to 60 degrees, else farther round, else wherever she fits. How many
/// blocks each time.
const FURROWS: [&[f64]; 3] = [
  &[34.0, 28.0, 22.0, 16.0, 10.0],
  &[22.0, 16.0, 10.0, 6.0],
  &[10.0, 6.0],
];

/// How many tens of degrees away from him, in the same goes.
const FURROWS_TURN: [Range<u32>; 3] = [0..7, 7..19, 0..36];

/// How far she keeps from the edge and from a ruin where she comes to lie,
/// and from a ruin on the way, in the same goes. The second is also how far
/// nothing stands before her there. Her wings lie 21 blocks aside of her
/// then (R701).
const FURROWS_ROOM: [(f64, f64, f64); 3] =
  [(14.0, 14.0, 4.0), (14.0, 14.0, 4.0), (4.0, 2.0, 1.0)];

/// How far she comes where she fits nowhere, in blocks.
const AT_LEAST: f64 = 6.0;

/// So far round him her heart goes when the way to the place before his eyes
/// would lead over him, in blocks (own value). Nothing of her comes nearer
/// to his eye than 2.6 blocks on it, by the program (R701; 7 before).
const BOW: f64 = 24.0;

/// Off her way he is thrown by so many degrees, and so many blocks far.
const THROWN: (f64, f64) = (100.0, 27.0);

/// How far from the edge he comes down at least.
const FROM_EDGE: f64 = 10.0;

// Every figure here is our own (APPROX, R645), worked out by the program in
// section 20 of the design or by a run of these very functions.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Her coming: down to the middle in 168 ticks, up to her circle in 114.
pub(crate) fn coming(sky: &Skyline) -> [FlightLeg; 2] {
  let middle = sky.field.middle;
  let place = |off: Vec3| {
    Vec3::new(middle.x + off.x, sky.top() + off.y, middle.z + off.z)
  };
  let (from, fast) = COMES_FROM;
  let from = Course::new(place(from), COMES_DOWN, fast);
  let (by, fast) = COMES_BY;
  let by = Course::new(place(by), Vec3::new(0.0, 0.0, 1.0), fast);
  let (angle, ring) = COMES_ONTO;
  let (at, way) = sky.on_ring(angle.to_radians(), ring, -1.0);
  let to = Course::new(at, way, CRUISE);
  [
    FlightLeg::in_ticks(from, by, COMES_IN.0),
    FlightLeg::in_ticks(by, to, COMES_IN.1),
  ]
}

/// Where she hangs while the lock breaks: over the middle.
pub(crate) fn hanging_place(sky: &Skyline) -> Vec3 {
  let middle = sky.field.middle;
  Vec3::new(middle.x, sky.top() + HANGS.0, middle.z)
}

/// The way there from wherever she is.
pub(crate) fn to_hang(sky: &Skyline, her: Course) -> FlightLeg {
  let to = hanging_place(sky);
  let far = to - her.at;
  let way = level(far).unwrap_or(her.way);
  let (speed, least, most) = TO_HANG;
  let ticks = (far.length() / speed).clamp(least, most).round() as u32;
  FlightLeg::in_ticks(her, Course::new(to, way, HANGS.1), ticks)
}

/// The tumbling after the sixth arrow: on and up, past what stands, the
/// stump of the arrival and the pillars too.
pub(crate) fn tumble(
  sky: &Skyline,
  her: Course,
  land: &Land<'_>,
) -> FlightLeg {
  let (speed, rises, steep) = TUMBLED;
  let far = f64::from(TUMBLES) * 0.5 * (her.speed + speed) * STAGGERS;
  let angle = her.way.z.atan2(her.way.x);
  let leg = |k: u32| {
    let way = heading(angle + fan(k));
    let at = her.at + way * far + Vec3::new(0.0, rises, 0.0);
    let to = Course::new(at, way + Vec3::new(0.0, steep, 0.0), speed);
    FlightLeg::in_ticks(her, to, TUMBLES)
  };
  let free = TUMBLE_LIMITS.into_iter().find_map(|(turn, wall, low)| {
    let limits = roomy(turn, wall, low, land);
    (0..TUMBLE_WAYS).map(leg).find(|leg| {
      limits.admits(leg, sky) && land.bears(leg, 0, TUMBLES)
    })
  });
  free.unwrap_or_else(|| leg(0))
}

/// The last ascent, from the end of the tumbling to over the middle, by the
/// way that turns least: one leg, or two.
pub(crate) fn ascent(
  sky: &Skyline,
  her: Course,
  land: &Land<'_>,
) -> Vec<FlightLeg> {
  let middle = sky.field.middle;
  let up = Vec3::new(0.0, 1.0, 0.0);
  let top = Vec3::new(middle.x, sky.top() + SUMMIT.0, middle.z);
  let end = Course::new(top, up, SUMMIT.1);
  let limits = roomy(180.0, ASCENT_ROOM, ASCENT_ROOM, land);
  let one = FlightLeg::in_ticks(her, end, ASCENDS);
  let mut least = f64::INFINITY;
  let mut best = vec![one];
  if limits.admits(&one, sky) {
    least = one.bends().0;
    if least <= GENTLE {
      return best;
    }
  }
  let (reaches, height, speed) = MEETS;
  let (along, inward, steep) = MEETS_WAY;
  for k in 0..BOWS {
    let angle = TAU * f64::from(k / 4) / f64::from(BOWS / 4);
    let reach = reaches[(k % 2) as usize];
    let sense = if (k / 2).is_multiple_of(2) { -1.0 } else { 1.0 };
    let (at, way) = sky.on_ring(angle, (reach, height), sense);
    let way = way * along - heading(angle) * inward + up * steep;
    let there = Course::new(at, way, speed);
    let first = FlightLeg::in_ticks(her, there, ASCENDS / 2);
    let second = FlightLeg::in_ticks(there, end, ASCENDS / 2);
    let turn = first.bends().0.max(second.bends().0);
    if turn < least && limits.admits(&first, sky) {
      least = turn;
      best = vec![first, second];
    }
  }
  best
}

/// The way that she ploughs when a hand has struck her: on over the place
/// where he stood, turned away from him if that gives her more room. `side`
/// is 1 when he is thrown to her left, else -1. She goes through nothing
/// that stands on the ground: she is beside him, so what is asked for that
/// runs from him outward.
pub(crate) fn plough(
  sky: &Skyline,
  her: Course,
  side: f64,
  land: &Land<'_>,
) -> FlightLeg {
  let on = level(her.way).unwrap_or(Vec3::new(0.0, 0.0, 1.0));
  let angle = on.z.atan2(on.x);
  let leg = |far: f64, tens: u32| {
    // A growing angle turns to her right.
    let turned = side * f64::from(10 * tens).to_radians();
    let way = heading(angle + turned);
    let at = her.at + way * far;
    let floor = land.floor(at).unwrap_or(her.at.y - LIES);
    let at = Vec3::new(at.x, floor + LIES, at.z);
    let ticks = (PLOUGHS.0 * far / her.speed).round_ties_even();
    let ticks = ticks.max(LEAST_PLOUGH) as u32;
    FlightLeg::in_ticks(her, Course::new(at, way, PLOUGHS.1), ticks)
  };
  let mut goes = FURROWS.into_iter().zip(FURROWS_TURN).zip(FURROWS_ROOM);
  let found = goes.find_map(|((fars, turns), room)| {
    let (edge, ruin, wall) = room;
    let limits = Limits {
      turn: 180.0,
      speeds: (0.0, f64::INFINITY),
      wall,
      wings: None,
      floor: None,
      him: None,
    };
    fars.iter().find_map(|&far| {
      turns.clone().map(|tens| leg(far, tens)).find(|leg| {
        let Course { at, way, .. } = leg.end();
        land.holds(at, edge)
          && sky.wall(at) >= ruin
          && limits.admits(leg, sky)
          && land.bears(leg, 0, leg.ticks())
          && (land.free)(at, at + way * ruin)
      })
    })
  });
  found.unwrap_or_else(|| leg(AT_LEAST, 0))
}

/// The way from `her` to `to`, where she lies down before the eye `eye`, in
/// `ticks` ticks: one leg, or two in a bow round him when he stands between
/// them. So she never drags herself over him who has turned his back.
pub(crate) fn round_him(
  her: Course,
  to: Course,
  eye: Vec3,
  ticks: u32,
) -> Vec<FlightLeg> {
  let on = to.at - her.at;
  let far = on.horizontal_length();
  let half = ticks / 2;
  let straight = || vec![FlightLeg::in_ticks(her, to, ticks.max(1))];
  let Some(way) = level(on).filter(|_| half > 0) else {
    return straight();
  };
  // Where the straight way comes nearest to him, and how near.
  let along = (eye - her.at).dot(way);
  let near = her.at + way * along - eye;
  let is_between = along > 0.0 && along < far;
  if !is_between || near.horizontal_length() >= BOW {
    return straight();
  }
  let side = level(near).unwrap_or(left_of(way));
  let beside = eye + side * BOW;
  let at = Vec3::new(beside.x, 0.5 * (her.at.y + to.at.y), beside.z);
  let past = Course::new(at, way, far / f64::from(ticks));
  vec![
    FlightLeg::in_ticks(her, past, half),
    FlightLeg::in_ticks(past, to, ticks - half),
  ]
}

/// Which way he is thrown by the blow of his own hand, level and 1 long, and
/// the side: 1 for her left, else -1. It is that on which he stands, or the
/// other one when he would come down near the edge there and not here.
pub(crate) fn thrown_aside(
  her: Course,
  feet: Vec3,
  land: &Land<'_>,
) -> (Vec3, f64) {
  let on = level(her.way).unwrap_or(Vec3::new(0.0, 0.0, 1.0));
  let left = left_of(on);
  let side = if (feet - her.at).dot(left) >= 0.0 {
    1.0
  } else {
    -1.0
  };
  let (degrees, far) = THROWN;
  let (aside, back) = degrees.to_radians().sin_cos();
  let way = |side: f64| left * (side * aside) + on * back;
  let safe = |side: &f64| land.holds(feet + way(*side) * far, FROM_EDGE);
  let side = [side, -side].into_iter().find(safe).unwrap_or(side);
  (way(side), side)
}

/// Limits of nothing but the turn, the walls and the ground.
fn roomy<'a>(
  turn: f64,
  wall: f64,
  low: f64,
  land: &'a Land<'a>,
) -> Limits<'a> {
  Limits {
    turn,
    speeds: (0.0, f64::INFINITY),
    wall,
    wings: None,
    floor: Some((low, land)),
    him: None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{Aabb, Rng, Tower};

  use super::*;
  use crate::dragon::disc::{stage, Disc};
  use crate::dragon::ways::between;
  use crate::dragon::ways::chase::pass_speed;
  use crate::dragon::ways::rings::WINGS;

  /// The towers at her end.
  const DOWN: [Tower; 4] = [Tower::DOWN; 4];

  /// Where a man may stand when she comes at him, and how she comes: over
  /// him, a little before or behind, at one of her six speeds.
  fn meeting(
    sky: &Skyline,
    land: &Land<'_>,
    rng: &mut Rng,
  ) -> (Vec3, Course) {
    let feet = loop {
      let far = 134.0 * rng.next_f64().sqrt();
      let feet = stage().middle + heading(between(rng, 0.0, TAU)) * far;
      if land.floor(feet).is_some() && sky.wall(feet) > 1.5 {
        break feet;
      }
    };
    let way = heading(between(rng, 0.0, TAU));
    let speed = pass_speed(rng.below(6) as u8);
    let along = between(rng, -3.0, 1.0);
    let at = feet + Vec3::new(0.0, 3.8, 0.0) + way * along;
    (feet, Course::new(at, way, speed))
  }

  #[test]
  fn r645_she_comes_out_of_the_dark_over_the_middle_to_her_circle() {
    let sky = Skyline::of(stage(), &[Tower::default(); 4]);
    let [down, up] = coming(&sky);
    assert_eq!((down.ticks(), up.ticks()), (168, 114));
    // 55 blocks from one who stands at the arrival, and with her wings clear
    // of the towers.
    let him = stage().middle + Vec3::new(0.0, 8.0, 118.0);
    for leg in [&down, &up] {
      for tick in 0..=leg.ticks() {
        let at = leg.at(f64::from(tick));
        assert!((at - him).length() >= 52.0);
        assert!(sky.wall(at) >= 34.0, "{} from a wall", sky.wall(at));
        assert!(sky.clears(at, leg.motion(f64::from(tick)), WINGS));
      }
    }
    let by = down.end().at - stage().middle;
    assert!(by.horizontal_length() <= 10.0 && by.y == 41.0, "{by:?}");
  }

  #[test]
  fn r645_the_last_ascent_ends_over_the_middle_and_no_higher() {
    let sky = Skyline::of(stage(), &DOWN);
    let mut rng = Rng::new(8);
    for _ in 0..150 {
      Disc::of(&DOWN).with(|land| {
        let (_, her) = meeting(&sky, land, &mut rng);
        let first = tumble(&sky, her, land);
        assert_eq!(first.ticks(), TUMBLES);
        let legs = ascent(&sky, first.end(), land);
        let ticks: u32 = legs.iter().map(FlightLeg::ticks).sum();
        assert_eq!(ticks, ASCENDS);
        for leg in &legs {
          assert!(leg.bends().0 <= 18.0, "{} degrees", leg.bends().0);
          for tick in 0..=leg.ticks() {
            let height = leg.at(f64::from(tick)).y - sky.top();
            assert!((4.0..=79.7).contains(&height), "{height}");
          }
        }
        let end = legs[legs.len() - 1].end();
        let off = end.at - hanging_place(&sky);
        assert!(off.horizontal_length() < 1e-9);
        assert!(end.way.y > 0.999, "straight up");
      });
    }
  }

  #[test]
  fn r645_her_plough_and_his_fall_stay_on_the_island() {
    let sky = Skyline::of(stage(), &DOWN);
    let mut rng = Rng::new(11);
    let (mut full, mut falls) = (0, 0);
    for _ in 0..10_000 {
      Disc::of(&DOWN).with(|land| {
        let (feet, her) = meeting(&sky, land, &mut rng);
        let (way, side) = thrown_aside(her, feet, land);
        assert!((way.length() - 1.0).abs() < 1e-9 && way.y == 0.0);
        let left = left_of(level(her.way).expect("she flies level"));
        assert!(way.dot(left) * side > 0.98, "to the side that is told");
        let leg = plough(&sky, her, side, land);
        let end = leg.end().at;
        assert!(land.floor(end).is_some(), "she lies in the air");
        let over = end.y - 200.0 - LIES;
        assert!(over.abs() < 1e-9, "she lies on the ground");
        // She does not turn toward him, and mostly she comes 34 blocks.
        let far = (end - her.at).horizontal_length();
        full += u32::from(far > 33.9);
        falls += u32::from(land.holds(feet + way * 27.0, 10.0));
      });
    }
    assert!(full >= 6_000, "{full} full furrows");
    assert!(falls >= 9_000, "{falls} falls far from the edge");
  }

  #[test]
  fn r645_she_goes_round_him_who_has_turned_his_back() {
    // She lies south of him with her face to his back, and he looks north.
    let eye = stage().middle + Vec3::new(0.0, 1.62, 0.0);
    let north = Vec3::new(0.0, 0.0, -1.0);
    let lies = |way: Vec3| {
      Course::new(eye - way * 26.0, way, 0.05)
    };
    let (her, to) = (lies(north), lies(-north));
    let legs = round_him(her, to, eye, 40);
    let ticks: u32 = legs.iter().map(FlightLeg::ticks).sum();
    assert_eq!((legs.len(), ticks), (2, 40));
    assert_eq!(legs[1].end(), to);
    for leg in &legs {
      for tick in 0..=leg.ticks() {
        let off = leg.at(f64::from(tick)) - eye;
        assert!(off.horizontal_length() > 16.0, "{off:?}");
      }
    }
    // From before him she comes straight, and past him too when there is
    // room enough.
    let far = Course::new(eye - north * 47.0, north, 0.06);
    assert_eq!(round_him(far, lies(north), eye, 26).len(), 1);
    let aside = Course::new(eye + Vec3::new(50.0, 0.0, -24.0), north, 0.06);
    assert_eq!(round_him(aside, lies(-north), eye, 26).len(), 1);
  }

  #[test]
  fn r645_her_furrow_turns_away_from_him() {
    // A ruin lies in her way: she turns to the side that he is not on.
    let sky = Skyline::of(stage(), &DOWN);
    let pit = stage().towers[2].pit;
    let at = Vec3::new(pit.x, 203.8, pit.z - 40.0);
    let her = Course::new(at, Vec3::new(0.0, 0.0, 1.0), 1.55);
    for side in [1.0, -1.0] {
      let leg = Disc::of(&DOWN).with(|land| plough(&sky, her, side, land));
      // Her left is the east when she flies south.
      let aside = (leg.end().at.x - at.x) * side;
      assert!(aside < -2.0, "{aside}");
      assert!(sky.wall(leg.end().at) >= 14.0);
    }
  }

  #[test]
  fn r645_her_furrow_goes_past_the_stump_and_not_into_it() {
    // She comes south over one who stands on the paved way, 29 blocks before
    // the stump of the arrival, which is 9 by 9 and 8 high.
    let sky = Skyline::of(stage(), &DOWN);
    let middle = stage().middle;
    let stump = Aabb::new(
      middle + Vec3::new(-4.0, 0.0, 114.0),
      middle + Vec3::new(5.0, 8.0, 123.0),
    );
    let at = middle + Vec3::new(0.5, 3.8, 85.0);
    let her = Course::new(at, Vec3::new(0.0, 0.0, 1.0), 1.55);
    let open = Disc::of(&DOWN);
    let ahead = open.with(|land| plough(&sky, her, 1.0, land)).end().at;
    assert!(stump.contains(ahead), "without it she would lie there");
    let disc = open.and(stump);
    for side in [1.0, -1.0] {
      let leg = disc.with(|land| plough(&sky, her, side, land));
      let Course { at: end, way, .. } = leg.end();
      // Nearly as far all the same, but turned away from him.
      let far = (end - at).horizontal_length();
      assert!((far - 28.0).abs() < 1e-9, "{far} blocks");
      assert!((end.x - at.x) * side < -4.5, "{end:?}");
      for tick in 0..=leg.ticks() {
        let at = leg.at(f64::from(tick));
        assert!(!stump.contains(at), "{at:?} is in the stump");
      }
      let before = stump.ray(end, end + way * 14.0);
      assert!(before.is_none(), "nor before her");
    }
  }

  #[test]
  fn r645_she_tumbles_past_the_stump() {
    // The sixth arrow strikes her 10 blocks before it.
    let sky = Skyline::of(stage(), &DOWN);
    let middle = stage().middle;
    let stump = Aabb::new(
      middle + Vec3::new(-4.0, 0.0, 114.0),
      middle + Vec3::new(5.0, 8.0, 123.0),
    );
    let at = middle + Vec3::new(0.5, 3.8, 104.0);
    let her = Course::new(at, Vec3::new(0.0, 0.0, 1.0), 2.2);
    let core = stump.inflate(-0.5, -0.5, -0.5);
    let through = |disc: &Disc| {
      let leg = disc.with(|land| tumble(&sky, her, land));
      assert_eq!(leg.ticks(), TUMBLES);
      (0..=TUMBLES).any(|tick| core.contains(leg.at(f64::from(tick))))
    };
    let open = Disc::of(&DOWN);
    assert!(through(&open), "without it she would go there");
    assert!(!through(&open.and(stump)));
  }
}
