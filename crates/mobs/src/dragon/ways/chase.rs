//! The ways of a pass, phase two (docs/dragon_design.md, 6.3, 6.5, 20 and
//! 24.1; R645, R701): the way in, the line, the climb behind him, and what
//! she does when there is none.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Rng, Vec3};

use super::rings::WINGS;
use super::{between, fan, heading, left_of, level};
use crate::dragon::approach::Approach;
use crate::dragon::course::Course;
use crate::dragon::flight_leg::FlightLeg;
use crate::dragon::land::Land;
use crate::dragon::limits::Limits;
use crate::dragon::quarry::Quarry;
use crate::dragon::skyline::Skyline;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks before she is there at which she roars and her line is fixed:
/// the first knob if he dies too often. He has to go two blocks farther to
/// be clear of her brush than before she had grown, so she roars half a
/// second sooner: who runs has 30 ticks left before he must set out to live,
/// and had 22 (R701; 30 before).
pub(crate) const ROARS: f64 = 40.0;

/// Which part of what he runs in that time she reckons with.
const LEAD: f64 = 0.5;

/// The least and the most ticks of a line.
const LINE: (f64, f64) = (32.0, 50.0);

/// How true to her speed a line is flown.
const TRUE: (f64, f64) = (0.95, 1.06);

/// How far she turns in a tick at most, in degrees.
const TURN: f64 = 6.0;

/// A speed beyond all of hers: a way that is held by nothing but its turn.
const ANY: f64 = 100.0;

/// How many layers over the ground she keeps on the way in, and how far from
/// a ruin. That is the room for her body: over the ruin she lifts her wings
/// (`Room`, R701).
const WAY_IN: (f64, f64) = (6.0, 9.0);

/// The same of the line and of the climb behind it: her belly is a third of
/// a block over the ground then.
const LOW: (f64, f64) = (4.3, 8.0);

/// The same of a pass that she breaks off.
const AWAY: (f64, f64) = (4.3, 8.0);

/// How fast she may be on the way in, in parts of her speed.
const RUSH: f64 = 1.7;

/// The line comes down by this many degrees, and she comes onto it steeper.
const SLOPES: (f64, f64) = (7.0, 12.0);

/// How long the line is, in parts of what she flies in `ROARS` ticks.
const LONG: f64 = 0.98;

/// How many ways in are tried when she chooses, one from each side or all of
/// them from where he looks, and beside the one that she has chosen. Twice
/// as many as before she had grown: near a ruin fewer of them hold (R701).
const SIDES: (u32, u32) = (48, 13);

/// How much longer a way in takes than a straight one, when she chooses it
/// and when she lays it anew.
const BOWS: (f64, f64) = (1.16, 1.04);

/// The same of every second one that she tries when she chooses: a wide bow
/// for one who flies away from him (APPROX, R701).
const WIDE_BOW: f64 = 1.5;

/// The least ticks of a way in that she chooses, and the first guess at
/// them.
const WAY_TICKS: (u32, f64) = (30, 70.0);

/// How often the way in is laid until it ends where he will be.
const GUESSES: u32 = 3;

/// The lot by which a longer way may be taken, in ticks.
const LOT: f64 = 30.0;

/// How far beside his look a way in begins that comes from where he looks,
/// in degrees. It holds for her first passes.
const SEEN: f64 = 50.0;

/// The climb: how far and how high it goes, how steep it ends, in what part
/// of her speed, and how much longer it takes than a straight way.
const CLIMB: (f64, f64, f64, f64, f64) = (45.0, 18.0, 0.55, 0.95, 1.03);

/// The same of a pass that she breaks off, with the speed itself.
const BREAK: (f64, f64, f64, f64, f64) = (50.0, 25.0, 0.5, 1.35, 1.1);

/// How many ways are tried to break off.
const BREAKS: u32 = 19;

/// Where she gathers for a pass: how far from the middle and how many layers
/// over the ground.
pub(crate) const GATHERS: (f64, f64) = (108.0, 56.0);

/// Her speed there.
pub(crate) const GATHERS_AT: f64 = 1.2;

/// How much farther round the middle she goes when a way turns too much, in
/// degrees, one after the other.
const WIDER: [f64; 6] = [0.0, 15.0, 30.0, 45.0, 60.0, 75.0];

/// How much longer such a way takes than a straight one.
const WIDE: f64 = 1.2;

/// Slower than this she has stood in the air. Then she sets out at the
/// second speed on the mean, and turns on the spot as she likes: her body
/// follows as fast as it can (`Dragon::hold`).
const SETS_OUT: (f64, f64) = (0.5, 1.5);

// Every figure here is our own (APPROX, R645), worked out by the program in
// section 20 of the design.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The hunt for him in one tick: what stands, the land, her speed in a pass,
/// and how far beside him she shall go by, to her right, which is 0 but for
/// one who practises.
#[derive(Clone, Copy)]
pub(crate) struct Chase<'a> {
  /// The stage.
  pub(crate) sky: &'a Skyline,
  /// The land.
  pub(crate) land: &'a Land<'a>,
  /// Her speed on the line, in blocks a tick.
  pub(crate) speed: f64,
  /// How far beside him the line goes, in blocks.
  pub(crate) aside: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Her speed on the line of a pass when `lost` parts of her heart are gone,
/// in blocks a tick (APPROX, docs/dragon_design.md, 6.5 and 24.1; 1.35 for
/// the first before she had grown).
pub(crate) fn pass_speed(lost: u8) -> f64 {
  1.55 + 0.13 * f64::from(lost)
}

impl Chase<'_> {
  /// The way in that she chooses: the shortest of those that hold, with a
  /// lot, on which nothing stands. With a `look` they all come from there.
  pub(crate) fn choose(
    &self,
    her: Course,
    quarry: &Quarry,
    look: Option<Vec3>,
    rng: &mut Rng,
  ) -> Option<Approach> {
    let (first, wide) = match look.and_then(level) {
      Some(look) => {
        let wide = 2.0 * SEEN.to_radians();
        ((-look.z).atan2(-look.x) - 0.5 * wide, wide)
      }
      None => (0.0, TAU),
    };
    let mut ways: Vec<(f64, Approach, [FlightLeg; 2])> = Vec::new();
    for k in 0..SIDES.0 {
      let part = (f64::from(k) + rng.next_f64()) / f64::from(SIDES.0);
      let side = first + wide * part;
      let lot = between(rng, 0.0, LOT);
      let bow = if k.is_multiple_of(2) { BOWS.0 } else { WIDE_BOW };
      let Some((way, legs)) = self.way_in(her, quarry, side, bow) else {
        continue;
      };
      if way.leg.ticks() < WAY_TICKS.0 {
        continue;
      }
      ways.push((f64::from(way.leg.ticks()) + lot, way, legs));
    }
    ways.sort_by(|a, b| a.0.total_cmp(&b.0));
    let found = ways
      .into_iter()
      .find(|(_, way, legs)| self.is_open(way, legs));
    found.map(|(_, way, _)| way)
  }

  /// The way in from where she is now to where he is now, from the side that
  /// she has chosen or the next free one beside it.
  pub(crate) fn again(
    &self,
    her: Course,
    quarry: &Quarry,
    side: f64,
  ) -> Option<Approach> {
    (0..SIDES.1).find_map(|k| {
      let side = side + fan(k);
      let (way, legs) = self.way_in(her, quarry, side, BOWS.1)?;
      self.is_open(&way, &legs).then_some(way)
    })
  }

  /// The line from where she is to him, which is fixed from now on, and the
  /// climb behind him. `None` when it is too short, too long, too crooked,
  /// or when something stands in one of the two: then she breaks off.
  pub(crate) fn line(
    &self,
    her: Course,
    quarry: &Quarry,
  ) -> Option<[FlightLeg; 2]> {
    let aim = quarry.aim(self.sky, LEAD * ROARS);
    let way = level(aim - her.at)?;
    let aim = aim - left_of(way) * self.aside;
    let legs = self.line_to(her, aim)?;
    self.is_free(&legs).then_some(legs)
  }

  /// She breaks off: up and on, past what stands. `first` is where in the
  /// fan of ways she begins to look: 0 is straight on.
  pub(crate) fn off_again(&self, her: Course, first: u32) -> FlightLeg {
    let limits = self.limits_of((0.0, ANY), AWAY);
    let (far, high, steep, speed, slack) = BREAK;
    let angle = her.way.z.atan2(her.way.x);
    let way = |k: u32| {
      let way = heading(angle + fan(k));
      let up = Vec3::new(0.0, steep, 0.0);
      let at = her.at + way * far + Vec3::new(0.0, high, 0.0);
      FlightLeg::new(her, Course::new(at, way + up, speed), slack)
    };
    (first..first + BREAKS)
      .map(way)
      .find(|leg| {
        limits.admits(leg, self.sky)
          && self.land.bears(leg, 0, leg.ticks())
      })
      .unwrap_or_else(|| way(first))
  }

  /// The way in from `her` to the line that comes at him along `side`, with
  /// that line and the climb behind it, or `None` when one of them does not
  /// hold. What stands on the ground is not asked for yet (`is_open`).
  fn way_in(
    &self,
    her: Course,
    quarry: &Quarry,
    side: f64,
    slack: f64,
  ) -> Option<(Approach, [FlightLeg; 2])> {
    let way = heading(side);
    let (slope, steeper) = SLOPES;
    let down = Vec3::new(0.0, -steeper.to_radians().tan(), 0.0);
    let far = self.speed * ROARS * LONG;
    let (rise, back) = slope.to_radians().sin_cos();
    let before = way * (-far * back) + Vec3::new(0.0, far * rise, 0.0);
    let aside = left_of(way) * -self.aside;
    // Where he will be when she roars, if he goes on as he does.
    let mut ticks = WAY_TICKS.1;
    let mut found = None;
    for _ in 0..GUESSES {
      let aim = quarry.aim(self.sky, ticks + LEAD * ROARS) + aside;
      let to = Course::new(aim + before, way + down, self.speed);
      let leg = FlightLeg::new(her, to, slack);
      ticks = f64::from(leg.ticks());
      found = Some((leg, aim));
    }
    let (leg, aim) = found?;
    let limits = self.limits_of((0.0, RUSH * self.speed), WAY_IN);
    if !limits.admits(&leg, self.sky) {
      return None;
    }
    let legs = self.line_to(leg.end(), aim)?;
    let way = Approach {
      leg,
      side,
      line: legs[0].ticks(),
    };
    Some((way, legs))
  }

  /// The line from `her` to `aim` and the climb behind it, as many ticks
  /// long as her speed needs, if both hold.
  fn line_to(&self, her: Course, aim: Vec3) -> Option<[FlightLeg; 2]> {
    let far = aim - her.at;
    let ticks = (far.length() / self.speed).round_ties_even();
    if ticks < LINE.0 || ticks > LINE.1 {
      return None;
    }
    let way = level(far)?;
    let there = Course::new(aim, way, self.speed);
    let line = FlightLeg::in_ticks(her, there, ticks as u32);
    let speeds = (TRUE.0 * self.speed, TRUE.1 * self.speed);
    if !self.limits_of(speeds, LOW).admits(&line, self.sky) {
      return None;
    }
    let (far, high, steep, part, slack) = CLIMB;
    let up = Vec3::new(0.0, steep, 0.0);
    let at = aim + way * far + Vec3::new(0.0, high, 0.0);
    let to = Course::new(at, way + up, part * self.speed);
    let climb = FlightLeg::new(there, to, slack);
    let holds = self.limits_of((0.0, ANY), LOW).admits(&climb, self.sky);
    holds.then_some([line, climb])
  }

  /// Whether no block stands in the way of a pass: neither on the way in
  /// nor in the line and the climb behind it, which are `legs`.
  fn is_open(&self, way: &Approach, legs: &[FlightLeg; 2]) -> bool {
    self.is_free(legs) && self.land.bears(&way.leg, way.leg.ticks(), 0)
  }

  /// Whether no block stands in the line and in the climb behind it. Rays
  /// run from his place to the beginning of the line, and both legs are
  /// asked along their curves: the line sags under the rays by a block, and
  /// the climb is slow at first. All of it runs from him outward: what lies
  /// beyond the loaded land is free.
  fn is_free(&self, [line, climb]: &[FlightLeg; 2]) -> bool {
    let (aim, begins) = (line.end().at, line.at(0.0));
    self.land.is_wide(aim, begins)
      && self.land.bears(line, line.ticks(), 0)
      && self.land.bears(climb, 0, climb.ticks())
  }

  /// The limits of a leg of the hunt that keeps `low` layers over the ground
  /// and `wall` blocks from a ruin. Only for one who practises while the
  /// towers stand there are any that her wings have to miss.
  fn limits_of(
    &self,
    speeds: (f64, f64),
    (low, wall): (f64, f64),
  ) -> Limits<'_> {
    Limits {
      turn: TURN,
      speeds,
      wall,
      wings: self.sky.has_towers().then_some(WINGS),
      floor: Some((low, self.land)),
      him: None,
    }
  }
}

/// On round the middle, the way she flies already, by `degrees` or as much
/// more as she must: where she gathers for a pass.
pub(crate) fn round_on(
  sky: &Skyline,
  her: Course,
  degrees: f64,
) -> FlightLeg {
  let sense = sky.sense(her);
  let from = sky.angle(her.at);
  let stood = her.speed < SETS_OUT.0;
  let limits = Limits {
    turn: if stood { 180.0 } else { TURN },
    speeds: (0.0, ANY),
    wall: AWAY.1,
    wings: sky.has_towers().then_some(WINGS),
    floor: None,
    him: None,
  };
  let way = |more: f64| {
    let angle = from + sense * (degrees + more).to_radians();
    let (at, way) = sky.on_ring(angle, GATHERS, sense);
    let to = Course::new(at, way, GATHERS_AT);
    if stood {
      let ticks = WIDE * (at - her.at).length() / SETS_OUT.1;
      let ticks = ticks.round_ties_even().max(1.0) as u32;
      FlightLeg::in_ticks(her, to, ticks)
    } else {
      FlightLeg::new(her, to, WIDE)
    }
  };
  WIDER
    .into_iter()
    .map(way)
    .find(|leg| limits.admits(leg, sky))
    .unwrap_or_else(|| way(WIDER[0]))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{Aabb, Tower};

  use super::*;
  use crate::dragon::disc::{stage, Disc};

  /// The towers of phase two.
  const DOWN: [Tower; 4] = [Tower::DOWN; 4];

  /// She gathers for a pass at `angle` round the middle.
  fn gathers(sky: &Skyline, angle: f64, sense: f64) -> Course {
    let (at, way) = sky.on_ring(angle, GATHERS, sense);
    Course::new(at, way, GATHERS_AT)
  }

  /// Checks that `leg` holds what a leg of a pass has to hold.
  fn check(sky: &Skyline, leg: &FlightLeg, low: f64, wall: f64) {
    let (turn, _, _) = leg.bends();
    assert!(turn <= 6.0 + 1e-6, "{turn} degrees");
    for tick in 0..=leg.ticks() {
      let at = leg.at(f64::from(tick));
      let (height, far) = (at.y - sky.top(), sky.wall(at));
      assert!(height >= low, "{height} layers up");
      assert!(far >= wall, "{far} from a ruin");
    }
  }

  #[test]
  fn r645_a_way_in_leads_to_a_line_that_holds() {
    let sky = Skyline::of(stage(), &DOWN);
    let mut rng = Rng::new(7);
    let (mut found, mut broken) = (0, 0);
    for k in 0..240 {
      let angle = between(&mut rng, 0.0, TAU);
      let sense = if rng.chance(0.5) { 1.0 } else { -1.0 };
      let her = gathers(&sky, angle, sense);
      let far = 118.0 * rng.next_f64().sqrt();
      let feet =
        stage().middle + heading(between(&mut rng, 0.0, TAU)) * far;
      let quarry = Quarry {
        feet,
        run: heading(between(&mut rng, 0.0, TAU)) * 0.28,
      };
      let speed = pass_speed(k % 6);
      let laid = Disc::of(&DOWN).with(|land| {
        let chase = Chase {
          sky: &sky,
          land,
          speed,
          aside: 0.0,
        };
        let way = chase.choose(her, &quarry, None, &mut rng)?;
        // He has run on until she roars.
        let ticks = f64::from(way.leg.ticks());
        let there = Quarry {
          feet: quarry.feet + quarry.run * ticks,
          run: quarry.run,
        };
        let legs = chase.line(way.leg.end(), &there);
        Some((way, legs))
      });
      let Some((way, legs)) = laid else {
        continue;
      };
      found += 1;
      assert!(way.leg.ticks() >= 30, "{} ticks", way.leg.ticks());
      assert!((32..=50).contains(&way.line), "{} ticks", way.line);
      check(&sky, &way.leg, 6.0, 9.0);
      let (_, _, fastest) = way.leg.bends();
      assert!(fastest <= 1.7 * speed, "{fastest} at {speed}");
      // She has reckoned with the ticks of her last guess but one, so the
      // line may just miss what the way in has promised.
      let Some([line, climb]) = legs else {
        broken += 1;
        continue;
      };
      let (_, slowest, fastest) = line.bends();
      assert!(slowest >= 0.95 * speed && fastest <= 1.06 * speed);
      check(&sky, &line, 4.3, 8.0);
      check(&sky, &climb, 4.3, 8.0);
    }
    assert!(found >= 170, "{found} of 240");
    assert!(broken * 20 <= found, "{broken} of {found} are broken off");
  }

  #[test]
  fn r645_with_a_look_she_comes_from_where_he_looks() {
    let sky = Skyline::of(stage(), &DOWN);
    let mut rng = Rng::new(645);
    let north = Vec3::new(0.0, -0.4, -1.0);
    let quarry = Quarry {
      feet: stage().middle,
      run: Vec3::ZERO,
    };
    let mut found = 0;
    for k in 0..36 {
      let her = gathers(&sky, f64::from(k * 10).to_radians(), 1.0);
      let way = Disc::of(&DOWN).with(|land| {
        let chase = Chase {
          sky: &sky,
          land,
          speed: 1.55,
          aside: 0.0,
        };
        chase.choose(her, &quarry, Some(north), &mut rng)
      });
      let Some(way) = way else {
        continue;
      };
      found += 1;
      // She flies south, and begins in the north of him.
      assert!(heading(way.side).z > 0.64, "{}", way.side.to_degrees());
      assert!(way.leg.end().at.z < stage().middle.z - 20.0);
    }
    assert!(found >= 25, "{found} of 36");
  }

  #[test]
  fn r645_a_line_is_broken_off_when_it_is_long_short_or_blocked() {
    let sky = Skyline::of(stage(), &DOWN);
    let quarry = Quarry {
      feet: stage().middle,
      run: Vec3::ZERO,
    };
    let aim = quarry.aim(&sky, 0.0);
    let from = |blocks: f64| {
      let at = aim + Vec3::new(0.0, 0.1 * blocks, -blocks);
      Course::new(at, aim - at, 1.55)
    };
    let line = |blocks: f64, aside: f64| {
      Disc::of(&DOWN).with(|land| {
        let chase = Chase {
          sky: &sky,
          land,
          speed: 1.55,
          aside,
        };
        chase.line(from(blocks), &quarry)
      })
    };
    assert!(line(45.0, 0.0).is_none(), "29 ticks are too few");
    assert!(line(82.0, 0.0).is_none(), "53 are too many");
    let [legs, climb] = line(62.0, 0.0).expect("40 are right");
    assert_eq!(legs.ticks(), 40);
    assert!((legs.end().at - aim).length() < 1e-9);
    assert!(climb.end().at.y > aim.y + 17.0);
    // To practise she goes by two blocks to her right, which is the west of
    // one who flies south.
    let [aside, _] = line(62.0, 2.0).expect("40 are right");
    let off = aside.end().at - aim;
    assert!((off.x + 2.0).abs() < 1e-9 && off.z.abs() < 1e-9, "{off:?}");
    // A wall before him, and she cannot see him.
    let blocked = |from: Vec3, to: Vec3| {
      let middle = stage().middle.z - 5.0;
      (from.z - middle) * (to.z - middle) > 0.0
    };
    let land = Land {
      free: &blocked,
      ground: &|_, _| Some(200),
    };
    let chase = Chase {
      sky: &sky,
      land: &land,
      speed: 1.55,
      aside: 0.0,
    };
    assert!(chase.line(from(62.0), &quarry).is_none());
  }

  /// The stump of the arrival, 9 by 9 and 8 high, whose near side is `south`
  /// blocks south of the middle.
  fn stump(south: f64) -> Aabb {
    Aabb::new(
      stage().middle + Vec3::new(-4.5, 0.0, south),
      stage().middle + Vec3::new(4.5, 8.0, south + 9.0),
    )
  }

  #[test]
  fn r645_she_comes_through_no_pillar_and_climbs_through_no_stump() {
    // She comes south, 62 blocks long, at one who stands in the middle.
    let sky = Skyline::of(stage(), &DOWN);
    let quarry = Quarry {
      feet: stage().middle,
      run: Vec3::ZERO,
    };
    let aim = quarry.aim(&sky, 0.0);
    let at = aim + Vec3::new(0.0, 6.0, -62.0);
    let her = Course::new(at, aim - at, 1.55);
    let comes = |block: Aabb| {
      Disc::of(&DOWN).and(block).with(|land| {
        let chase = Chase {
          sky: &sky,
          land,
          speed: 1.55,
          aside: 0.0,
        };
        chase.line(her, &quarry).is_some()
      })
    };
    let pillar = |east: f64, south: f64, high: f64| {
      let low = stage().middle + Vec3::new(east, 0.0, south);
      Aabb::new(low, low + Vec3::new(1.0, high, 1.0))
    };
    // 15 blocks behind him her belly is lower than it, 30 behind him not.
    assert!(!comes(stump(15.0)), "she would climb through the stump");
    assert!(comes(stump(30.0)), "she is over it by then");
    // A pillar beside the middle of her way, one block wide: it may be under
    // her breast and not under her heart alone (R701).
    assert!(!comes(pillar(0.05, -30.0, 8.0)), "it is in her way");
    assert!(!comes(pillar(1.0, -30.0, 8.0)), "it would meet her breast");
    assert!(comes(pillar(3.0, -30.0, 8.0)), "she passes it");
    // Half way her heart is 5.9 blocks over his feet.
    assert!(!comes(pillar(-0.5, -30.5, 4.6)), "she would graze it");
    assert!(comes(pillar(-0.5, -30.5, 3.5)), "she goes over it");
  }

  #[test]
  fn r645_before_the_stump_no_pass_leads_through_it() {
    // He stands 15 blocks before it and looks north, away from it, as he
    // does after every arrival.
    let sky = Skyline::of(stage(), &DOWN);
    let disc = Disc::of(&DOWN).and(stump(15.0));
    let core = stump(15.0).inflate(-0.5, -0.5, -0.5);
    let mut rng = Rng::new(645);
    let north = Vec3::new(0.0, 0.0, -1.0);
    let quarry = Quarry {
      feet: stage().middle,
      run: Vec3::ZERO,
    };
    let mut found = 0;
    for k in 0..72 {
      let her = gathers(&sky, f64::from(k * 5).to_radians(), 1.0);
      let look = (k % 2 == 0).then_some(north);
      let legs = disc.with(|land| {
        let chase = Chase {
          sky: &sky,
          land,
          speed: 1.55,
          aside: 0.0,
        };
        let way = chase.choose(her, &quarry, look, &mut rng)?;
        let legs = chase.line(way.leg.end(), &quarry);
        let [line, climb] = legs.expect("she has chosen it for that");
        Some([way.leg, line, climb])
      });
      found += u32::from(legs.is_some());
      for leg in legs.iter().flatten() {
        for tick in 0..=leg.ticks() {
          let at = leg.at(f64::from(tick));
          assert!(!core.contains(at), "from {k}: {at:?}");
        }
      }
    }
    assert!(found > 0, "she never comes at him");
  }

  #[test]
  fn r645_from_the_air_she_sets_out_in_time() {
    let sky = Skyline::of(stage(), &DOWN);
    let place = stage().middle + Vec3::new(0.0, 31.0, 0.0);
    for k in 0..12 {
      let way = heading(f64::from(30 * k).to_radians());
      let leg = round_on(&sky, Course::new(place, way, 0.1), 40.0);
      assert!((60..=100).contains(&leg.ticks()), "{} ticks", leg.ticks());
      let end = leg.end().at - stage().middle;
      assert!((end.horizontal_length() - GATHERS.0).abs() < 1e-9);
    }
  }
}
