//! The circles of phase one (docs/dragon_design.md, 6.3 and 24.1; R645,
//! R701): round the towers, back to them from anywhere, and what she does
//! while the clock of a crystal runs.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Rng, Vec3};

use super::between;
use super::ruin::{in_time, quickest, soonest};
use crate::dragon::course::Course;
use crate::dragon::flight_leg::FlightLeg;
use crate::dragon::limits::Limits;
use crate::dragon::skyline::Skyline;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Her two circles: how far from the middle, and how many layers over the
/// ground. One sees her on them through the windows of the towers. The tips
/// of her wings pass the towers by 6 blocks on the inner one and by 10 on
/// the outer one (R701; 52 and 124 blocks before she had grown).
pub(crate) const RINGS: [(f64, f64); 2] = [(34.0, 70.0), (150.0, 88.0)];

/// Her speed on them, in blocks a tick (R701; 0.95 before).
pub(crate) const CRUISE: f64 = 1.2;

/// How far the tips of her spread wings keep from the wall of a tower, in
/// blocks: the planks reach 2 out of it (APPROX, R701).
pub(crate) const WINGS: f64 = 3.0;

/// How far round the middle one leg goes, in degrees.
const ALONG: (f64, f64) = (35.0, 80.0);

/// How many layers higher or lower than its circle it may end.
const LIFT: f64 = 5.0;

/// How often a leg is drawn by lot. The next one stays on its circle, which
/// is always free.
const DRAWS: u32 = 8;

/// How often a leg to her other circle is drawn first, every second time.
/// Between two towers there is little room for her wings, so most of these
/// are none, and without this she would hardly ever change (APPROX, R701).
const CROSSES: u32 = 16;

/// How much longer a leg from circle to circle takes than a straight one.
const BOW: f64 = 1.12;

/// What a leg that is drawn holds: the turn, the speeds and the walls.
const DRAWN: (f64, (f64, f64), f64) =
  (4.0, (0.6 * CRUISE, 1.6 * CRUISE), 16.0);

/// The same of the leg that stays on its circle.
const KEPT: (f64, (f64, f64), f64) = (6.0, (0.3, 2.4), 15.0);

/// How many ways are tried while a crystal ticks. Every third goes the other
/// way round.
const FLIGHTS: u32 = 24;

/// Beyond this distance from the crystal the way that ends farther away is
/// the better one, up to the second distance.
const FEARS: (f64, f64) = (70.0, 150.0);

/// She sets out for a ruin only when no more ticks are left than this. From
/// 378 of 384 places of her circles she is there in 300 at most, and in 433
/// from the others (R701; 409 before).
const SETS_OUT: i64 = 420;

/// So many ticks she may come late if there is no better way.
const LATE: i64 = 70;

/// When she sets out she tries to be there this many ticks early or late,
/// in this order.
const TRIES: [i64; 10] = [0, -6, -12, -18, 10, 20, 30, 45, 60, 80];

/// With fewer ticks left than this the quickest way is good enough.
const HURRY: i64 = 60;

/// How many places on each circle are tried from anywhere.
const PLACES: u32 = 36;

/// How much longer such a way takes than a straight one.
const WIDE: f64 = 1.2;

/// What a way back to the circles holds, the good ones first: how far it
/// keeps from the walls, and how far it turns in a tick.
const HOMEWARD: [(f64, f64); 3] = [(12.0, 6.0), (6.0, 9.0), (1.0, 20.0)];

// Every figure here is our own (APPROX, R645), most of them worked out by
// the program in section 20 of the design.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The next leg on her circles and the circle on which it ends. She is on
/// the circle `ring` and goes on in the way that she flies already. `him` is
/// he and how far she keeps from him.
pub(crate) fn circling(
  sky: &Skyline,
  her: Course,
  ring: usize,
  him: Option<(Vec3, f64)>,
  rng: &mut Rng,
) -> (FlightLeg, usize) {
  let sense = sky.sense(her);
  let limits = bounds(DRAWN, him);
  let crosses = if rng.chance(0.5) { CROSSES } else { 0 };
  for draw in 0..crosses + DRAWS {
    let stays = draw >= crosses && rng.chance(0.5);
    let to = if stays { ring } else { 1 - ring };
    let leg = drawn(sky, her, to, sense, rng);
    if limits.admits(&leg, sky) {
      return (leg, to);
    }
  }
  let leg = along(sky, her, ring, (sense, ALONG.0), 0.0);
  if bounds(KEPT, None).admits(&leg, sky) {
    (leg, ring)
  } else {
    homeward(sky, her)
  }
}

/// The next leg while the crystal of the tower `tower` ticks: she is afraid
/// of it, and yet she wants to be at its ruin in `left` ticks. The second
/// number is the circle on which the leg ends, and `None` when she sets out
/// and it ends at the ruin. A way there that comes nearer to him than `him`
/// has it is taken only when there is no other.
pub(crate) fn shy(
  sky: &Skyline,
  her: Course,
  ring: usize,
  (tower, left): (usize, i64),
  him: Option<(Vec3, f64)>,
  rng: &mut Rng,
) -> (FlightLeg, Option<usize>) {
  let sense = sky.sense(her);
  let limits = bounds(DRAWN, him);
  let mut ways: Vec<(f64, FlightLeg, usize)> = Vec::new();
  for k in 0..FLIGHTS {
    let turns_back = k.is_multiple_of(3);
    let sense = if turns_back { -sense } else { sense };
    let to = (k % 2) as usize;
    let leg = drawn(sky, her, to, sense, rng);
    if limits.admits(&leg, sky) {
      ways.push((relief(sky, &leg, tower), leg, to));
    }
  }
  ways.sort_by(|a, b| b.0.total_cmp(&a.0));
  // The farthest way from whose end she still gets there in time. If there
  // is none she sets out. If she cannot do that either she comes late.
  let mut late: Option<(FlightLeg, usize)> = None;
  for (_, leg, to) in ways {
    let rest = left - i64::from(leg.ticks());
    let Some(on) = quickest(sky, leg.end(), tower, rest + LATE, None) else {
      continue;
    };
    if i64::from(on.ticks()) <= rest {
      return (leg, Some(to));
    }
    late = late.or(Some((leg, to)));
  }
  if left <= SETS_OUT {
    let there = |him: Option<(Vec3, f64)>| {
      TRIES
        .into_iter()
        .find_map(|early| in_time(sky, her, tower, left + early, him))
    };
    let way = there(him).or_else(|| him.and_then(|_| there(None)));
    if let Some(way) = way {
      return (way, None);
    }
    if left < HURRY {
      if let Some(way) = soonest(sky, her, tower, him) {
        return (way, None);
      }
    }
  }
  let (leg, to) = match late {
    Some(way) => way,
    None => circling(sky, her, ring, him, rng),
  };
  (leg, Some(to))
}

/// The quickest way back to one of her circles from anywhere, round what
/// stands, and the circle on which it ends.
pub(crate) fn homeward(sky: &Skyline, her: Course) -> (FlightLeg, usize) {
  let mut ways: Vec<(FlightLeg, usize)> = Vec::new();
  for ring in [1, 0] {
    for k in 0..PLACES {
      let angle = TAU * f64::from(k) / f64::from(PLACES);
      for sense in [1.0, -1.0] {
        let (at, way) = sky.on_ring(angle, RINGS[ring], sense);
        let to = Course::new(at, way, CRUISE);
        ways.push((FlightLeg::new(her, to, WIDE), ring));
      }
    }
  }
  ways.sort_by_key(|(leg, _)| leg.ticks());
  let speeds = (0.0, 2.2);
  for (choice, (wall, turn)) in HOMEWARD.into_iter().enumerate() {
    let limits = Limits {
      // The last choice asks for her body alone.
      wings: (choice + 1 < HOMEWARD.len()).then_some(WINGS),
      ..bounds((turn, speeds, wall), None)
    };
    let free = ways.iter().find(|(leg, _)| limits.admits(leg, sky));
    if let Some(way) = free {
      return *way;
    }
  }
  *ways.first().expect("the circles have places")
}

/// How well `leg` keeps her away from the crystal on the floor of the tower
/// `tower`: the nearest place counts most, then the last one.
fn relief(sky: &Skyline, leg: &FlightLeg, tower: usize) -> f64 {
  let pit = sky.field.towers[tower].pit;
  let away = |tick: u32| (leg.at(f64::from(tick)) - pit).length();
  let nearest = (0..=leg.ticks()).map(away).fold(f64::INFINITY, f64::min);
  4.0 * nearest.min(FEARS.0) + away(leg.ticks()).min(FEARS.1)
}

/// A leg to the circle `ring` that is drawn by lot.
fn drawn(
  sky: &Skyline,
  her: Course,
  ring: usize,
  sense: f64,
  rng: &mut Rng,
) -> FlightLeg {
  let along_by = between(rng, ALONG.0, ALONG.1);
  let lift = between(rng, -LIFT, LIFT);
  along(sky, her, ring, (sense, along_by), lift)
}

/// The leg to the circle `ring` that goes `degrees` on round the middle and
/// ends `lift` layers over it.
fn along(
  sky: &Skyline,
  her: Course,
  ring: usize,
  (sense, degrees): (f64, f64),
  lift: f64,
) -> FlightLeg {
  let (reach, height) = RINGS[ring];
  let angle = sky.angle(her.at) + sense * degrees.to_radians();
  let (at, way) = sky.on_ring(angle, (reach, height + lift), sense);
  FlightLeg::new(her, Course::new(at, way, CRUISE), BOW)
}

/// The limits of a leg that keeps from him, if he is there, and with her
/// wings from the towers.
fn bounds(
  (turn, speeds, wall): (f64, (f64, f64), f64),
  him: Option<(Vec3, f64)>,
) -> Limits<'static> {
  Limits {
    turn,
    speeds,
    wall,
    wings: Some(WINGS),
    floor: None,
    him,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Tower;

  use super::*;
  use crate::dragon::disc::stage;
  use crate::dragon::ways::heading;

  /// The stage with all of its towers.
  fn whole() -> Skyline {
    Skyline::of(stage(), &[Tower::default(); 4])
  }

  /// She on her circle `ring` at `angle`.
  fn on(sky: &Skyline, ring: usize, angle: f64, sense: f64) -> Course {
    let (at, way) = sky.on_ring(angle, RINGS[ring], sense);
    Course::new(at, way, CRUISE)
  }

  /// The least of `measure` over the ticks of `leg`.
  fn least(leg: &FlightLeg, measure: impl Fn(Vec3) -> f64) -> f64 {
    (0..=leg.ticks())
      .map(|tick| measure(leg.at(f64::from(tick))))
      .fold(f64::INFINITY, f64::min)
  }

  #[test]
  fn r645_her_circles_keep_from_the_walls_and_from_him() {
    // He, how far she tries to keep from him, and how far she does: on the
    // ground, at the foot of a tower, on storey 8, on the crown, and on the
    // outermost plank.
    let places = [
      ([0.0, 0.0, 40.0], 50.0, 60.0),
      ([-50.0, 0.0, -50.0], 50.0, 65.0),
      ([-56.0, 69.0, -64.0], 34.0, 34.0),
      ([-58.0, 110.0, -58.0], 50.0, 50.0),
      ([-76.0, 110.0, -64.0], 50.0, 46.0),
    ];
    let sky = whole();
    for (seed, ([x, y, z], keep, keeps)) in (1..).zip(places) {
      let him = stage().middle + Vec3::new(x, y, z);
      let mut rng = Rng::new(seed);
      let (mut her, mut ring) = (on(&sky, 1, 0.0, 1.0), 1);
      let mut ticks = 0;
      while ticks < 8_000 {
        let (leg, to) =
          circling(&sky, her, ring, Some((him, keep)), &mut rng);
        let (turn, slowest, fastest) = leg.bends();
        assert!(turn <= 4.0, "{turn} degrees");
        assert!(slowest > 0.6 && fastest < 2.0, "{slowest} {fastest}");
        let wall = least(&leg, |at| sky.wall(at));
        assert!(wall >= 15.0, "{wall} from a wall");
        let far = least(&leg, |at| (at - him).length());
        assert!(far >= keeps, "place {seed}: {far} from him");
        ticks += leg.ticks();
        (her, ring) = (leg.end(), to);
      }
    }
  }

  #[test]
  fn r645_ten_thousand_legs_hold_their_bounds() {
    // He stands on the crown of the Archive, where most ways are refused.
    let sky = whole();
    let him = stage().middle + Vec3::new(-58.0, 110.0, -58.0);
    for (seed, him) in [(1, None), (2, Some((him, 40.0)))] {
      let mut rng = Rng::new(seed);
      let (mut her, mut ring) = (on(&sky, 1, 0.0, 1.0), 1);
      for _ in 0..5_000 {
        let (leg, to) = circling(&sky, her, ring, him, &mut rng);
        let (turn, slowest, fastest) = leg.bends();
        assert!(turn <= 6.0 + 1e-6, "{turn} degrees");
        assert!(slowest >= 0.3 && fastest <= 2.4, "{slowest} {fastest}");
        let wall = least(&leg, |at| sky.wall(at));
        assert!(wall >= 15.0, "{wall} from a wall");
        let low = least(&leg, |at| at.y - sky.top());
        assert!(low >= 60.0, "{low} layers up");
        (her, ring) = (leg.end(), to);
      }
    }
  }

  #[test]
  fn r701_her_wings_pass_the_towers_and_she_still_changes_her_circle() {
    let sky = whole();
    let mut rng = Rng::new(701);
    let (mut her, mut ring) = (on(&sky, 1, 0.0, 1.0), 1);
    let mut changes = 0;
    for _ in 0..1_000 {
      let (leg, to) = circling(&sky, her, ring, None, &mut rng);
      for tick in 0..=leg.ticks() {
        let tick = f64::from(tick);
        let (at, way) = (leg.at(tick), leg.motion(tick));
        assert!(sky.clears(at, way, WINGS), "a wing in a wall: {at:?}");
      }
      changes += u32::from(to != ring);
      (her, ring) = (leg.end(), to);
    }
    // Before she had grown it was 3 of 10, by the program.
    assert!(changes >= 250, "{changes} of 1000 legs lead to the other one");
  }

  #[test]
  fn r645_while_a_crystal_ticks_she_keeps_away_and_comes_in_time() {
    let sky = whole();
    for seed in 0..32 {
      let mut rng = Rng::new(seed);
      let tower = (seed % 4) as usize;
      let mut ring = rng.below(2) as usize;
      let sense = if rng.chance(0.5) { 1.0 } else { -1.0 };
      let angle = between(&mut rng, 0.0, TAU);
      let her = on(&sky, ring, angle, sense);
      // The glass breaks anywhere on a leg.
      let (leg, to) = circling(&sky, her, ring, None, &mut rng);
      let mut her = leg.course(rng.below(leg.ticks()));
      ring = to;
      let pit = sky.field.towers[tower].pit;
      let mut clock = 0_i64;
      let mut sets_out = false;
      while !sets_out {
        let first = i64::from(Tower::BLAST) + 60;
        let fear = (tower, first - clock);
        let (leg, to) = shy(&sky, her, ring, fear, None, &mut rng);
        for tick in 0..leg.ticks() {
          let since = clock + i64::from(tick);
          let far = (leg.at(f64::from(tick)) - pit).length();
          // The clock is shorter than her way can be (R703), so now and
          // then she cuts it close: 40 blocks at the least in 80 runs of
          // the program, 45 in all but one.
          let blast = i64::from(Tower::BLAST);
          if (i64::from(Tower::LANDS)..=blast).contains(&since) {
            assert!(far >= 36.0, "seed {seed}, tick {since}: {far}");
          }
        }
        assert!(leg.bends().0 <= 6.0);
        clock += i64::from(leg.ticks());
        her = leg.end();
        match to {
          Some(to) => ring = to,
          None => sets_out = true,
        }
      }
      // 60 after the blast, 18 early or 80 late in the program.
      assert!((340..=480).contains(&clock), "seed {seed}: {clock}");
      let off = her.at - pit;
      assert!((off.horizontal_length() - 40.0).abs() < 1e-9);
    }
  }

  #[test]
  fn r645_she_sets_out_for_a_ruin_by_a_way_that_keeps_from_him() {
    // The crystal of the Archive blows up soon, and he stands on the
    // outermost plank of the Stack.
    let sky = whole();
    let stack = sky.field.towers[3].pit;
    let plank = Vec3::new(stack.x, sky.top() + 110.0, stack.z - 14.0);
    let him = Some((plank, 30.0));
    let left = 120;
    for k in 0..48_u32 {
      let mut rng = Rng::new(u64::from(k));
      let ring = (k % 2) as usize;
      let her = on(&sky, ring, f64::from(k / 2 * 15).to_radians(), 1.0);
      let (leg, to) = shy(&sky, her, ring, (0, left), him, &mut rng);
      let far = least(&leg, |at| (at - plank).length());
      if to.is_some() || far >= 30.0 {
        continue;
      }
      // So near to him she comes only when no other way is in time.
      let other = TRIES
        .into_iter()
        .find_map(|early| in_time(&sky, her, 0, left + early, him));
      assert_eq!(other, None, "from {k}: {far} from him");
    }
  }

  #[test]
  fn r645_from_anywhere_she_finds_back_to_her_circles() {
    let sky = whole();
    let mut rng = Rng::new(9);
    let mut tried = 0;
    while tried < 100 {
      let far = 120.0 * rng.next_f64().sqrt();
      let angle = between(&mut rng, 0.0, TAU);
      let height = between(&mut rng, 5.0, 50.0);
      let at = stage().middle
        + heading(angle) * far
        + Vec3::new(0.0, height, 0.0);
      if sky.wall(at) <= 5.0 {
        continue;
      }
      tried += 1;
      let way = heading(between(&mut rng, 0.0, TAU))
        + Vec3::new(0.0, between(&mut rng, 0.0, 0.5), 0.0);
      let her = Course::new(at, way, between(&mut rng, 0.9, 1.9));
      let (leg, ring) = homeward(&sky, her);
      let wall = least(&leg, |at| sky.wall(at));
      assert!(wall >= 1.0, "{wall} from a wall");
      assert!(leg.ticks() <= 150, "{} ticks", leg.ticks());
      let end = leg.end().at - stage().middle;
      let reach = RINGS[ring].0;
      assert!((end.horizontal_length() - reach).abs() < 1e-9);
    }
  }
}
