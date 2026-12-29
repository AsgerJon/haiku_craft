//! Shade: an Enderman of the island who runs from the dragon
//! (docs/dragon_design.md, 6.7 and 20; R645).
//!
//! They are figures of the scene and no creatures of the entity store: they
//! stand, are afraid, run and leap. 14 of the 24 stand before the eyes of
//! one who arrives and leap over the edge of the two bays left and right of
//! his look, one after the other. The other ten run outward.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{segment_gap, Rng, Turn, Vec3};

use super::fight_event::FightEvent;
use super::foe::Foe;
use super::land::Land;
use super::sky_field::SkyField;
use super::ways::{between, heading, level};
use super::{rise, wrapped};
use crate::shade_pose::ShadePose;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of her coming in which they see her.
pub(crate) const STARTLED: u32 = 60;

/// How many stand close before him, how many of all run for the bays, and
/// how many there are.
const CROWD: (u32, u32, u32) = (4, 14, 24);

/// The middles of the two bays from the middle of the stage, and how far
/// they reach (docs/dragon_design.md, 5 and 19: `BAYS`).
const BAYS: ([(f64, f64); 2], f64) = ([(-52.0, 116.0), (52.0, 116.0)], 28.0);

/// Where the first four stand: how far aside, and how far south of the
/// middle.
const CLOSE: ((f64, f64), (f64, f64)) = ((4.0, 12.0), (98.0, 106.0));

/// Where the ten behind them stand: the first is so far aside, each next
/// one so much farther, in parts between these two, and so far south.
const LOOSE: ((f64, f64), (f64, f64), (f64, f64)) =
  ((4.0, 3.0), (0.4, 0.8), (74.0, 100.0));

/// Where on the shore of his bay each of them leaps, in degrees from the
/// side of the bay that is away from the middle.
const SHORES: ((f64, f64), (f64, f64)) = ((150.0, 195.0), (94.0, 141.0));

/// When they leap at the earliest: the first four, then the ten, each with
/// the ticks between one and the next.
const LEAPS: ((u32, u32), (u32, u32)) = ((90, 12), (110, 17));

/// How long the first four and the ten stand stunned, and how much longer
/// each of the four.
const STUNNED: ((u32, u32), u32) = ((60, 8), 62);

/// Where the last ten stand, from the middle.
const FAR: (f64, f64) = (22.0, 110.0);

/// How long after they are startled the last ten stand at most, in ticks.
const LATE: f64 = 60.0;

/// How far none of them stands from him and from a tower, and how far from
/// the edge.
const ROOM: (f64, f64, f64) = (12.0, 4.0, 3.0);

/// How often a place is drawn before one of them is left out.
const DRAWS: u32 = 40;

/// How far aside of his middle nothing stands at the place of one of them,
/// in blocks (APPROX).
const HALF: f64 = 0.3;

/// From how high over the ground such a place is asked for blocks: over the
/// highest pillar of the way with its rod, 8 blocks (section 19).
const OVER_PILLARS: f64 = 9.0;

/// How near to the ground that question goes, in blocks.
const PROBE: f64 = 0.1;

/// How fast they run, in blocks a tick.
const RUNS: f64 = 0.42;

/// One of so many of the last ten vanishes once on the way, so many ticks
/// after he has begun to run, and stands so far farther out.
const FLICKERS: (f64, (f64, f64), (f64, f64)) =
  (0.25, (15.0, 50.0), (12.0, 20.0));

/// How near one may come to them, and how near he has to be for them to look
/// at him.
const NEAR: (f64, f64) = (3.0, 16.0);

/// How near a blade or an arrow has to come to one of them, in blocks.
const TOUCHED: f64 = 0.6;

/// How high they are.
const HEIGHT: f64 = 3.1;

/// For how long they are seen falling, in ticks.
const FALLS: u32 = 60;

/// What pulls them down in a tick, and what the air leaves of their speed
/// (R626: 0.8 of 0.08).
const WEIGHT: (f64, f64) = (0.064, 0.98);

/// How far a head turns to a side at most, in degrees, and how far it goes
/// in a tick.
const HEADS: (f64, f64) = (80.0, 25.0);

/// How far a stride of one block takes the limbs, in radians.
const STRIDE: f64 = 1.5;

/// How far they bend their way in one go to come past a tower, in degrees,
/// and how often.
const BOWS: (f64, u32) = (10.0, 14);

// Every figure here is our own (APPROX, R645), those of the places worked
// out by the program in section 20 of the design.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shade {
  /// Where he leaps, or `None` for one who runs outward.
  goal: Option<Vec3>,
  /// The tick after which he runs, counted as those of her coming are.
  starts: u32,
  /// The tick in which he vanishes once, and how far he comes by it.
  flickers: Option<(u32, f64)>,
  /// The side on which he comes past a tower: 1 or -1.
  bow: f64,
  /// Whether he screams when he sees her, and has not done so yet.
  screams: bool,
  /// How fast he falls, once he is over the edge, and for how long already.
  falls: Option<(f64, u32)>,
  /// How he was at the beginning of the tick.
  was: ShadePose,
  /// How he is at the end of it.
  is: ShadePose,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Shade {
  /// The crowd that stands on the island, 24 at the most. `him` is where he
  /// stands, if he is there.
  pub(crate) fn crowd(
    field: &SkyField,
    him: Option<Vec3>,
    land: &Land<'_>,
    rng: &mut Rng,
  ) -> Vec<Shade> {
    let (close, runners, all) = CROWD;
    let mut found: Vec<(f64, bool, Shade)> = Vec::new();
    for k in 0..runners {
      let first = k < close;
      let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
      let draw = |rng: &mut Rng| before_him(field, (k, side), rng);
      let Some(feet) = place(field, him, land, rng, draw) else {
        continue;
      };
      let goal = shore(field, side, first, rng);
      let far = (goal - feet).horizontal_length() / RUNS;
      let shade = Shade::new(feet, Some(goal), first, rng);
      found.push((far, first, shade));
    }
    // The first four, then the ten, each of them by the way they have.
    found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.total_cmp(&b.0)));
    let mut crowd: Vec<Shade> = Vec::new();
    let mut seconds = 0;
    for (n, (far, first, mut shade)) in (0..).zip(found) {
      let number = if first { n } else { seconds };
      let leaps = leap(first, number, far);
      shade.starts = leaps.saturating_sub(far.floor() as u32);
      if !first {
        seconds += 1;
      }
      crowd.push(shade);
    }
    for _ in runners..all {
      let draw = |rng: &mut Rng| far_off(field, rng);
      let Some(feet) = place(field, him, land, rng, draw) else {
        continue;
      };
      let mut shade = Shade::new(feet, None, false, rng);
      let stands = between(rng, 0.0, LATE) as u32;
      shade.starts = STARTLED + stands;
      let (part, after, far) = FLICKERS;
      if rng.chance(part) {
        let after = between(rng, after.0, after.1) as u32;
        let far = between(rng, far.0, far.1);
        shade.flickers = Some((shade.starts + after, far));
      }
      crowd.push(shade);
    }
    crowd
  }

  /// One who stands at `feet` and looks somewhere.
  fn new(
    feet: Vec3,
    goal: Option<Vec3>,
    screams: bool,
    rng: &mut Rng,
  ) -> Shade {
    let pose = ShadePose {
      feet,
      yaw: wrapped(between(rng, 0.0, TAU)),
      head: Turn::default(),
      step: 0.0,
      jaw: 0.0,
    };
    Shade {
      goal,
      starts: STARTLED,
      flickers: None,
      bow: if rng.chance(0.5) { 1.0 } else { -1.0 },
      screams,
      falls: None,
      was: pose,
      is: pose,
    }
  }

  /// One tick. `fright` is the tick of her coming, 0 as long as she is not
  /// there, and `her` the place of her heart. False when he is gone.
  pub(crate) fn tick(
    &mut self,
    fright: u32,
    field: &SkyField,
    (foe, her): (Option<&Foe>, Option<Vec3>),
    land: &Land<'_>,
    news: &mut Vec<FightEvent>,
  ) -> bool {
    self.was = self.is;
    if foe.is_some_and(|foe| self.is_touched_by(foe)) {
      return false;
    }
    if let Some((speed, ticks)) = self.falls {
      let speed = (speed + WEIGHT.0) * WEIGHT.1;
      self.falls = Some((speed, ticks + 1));
      let on = self.ahead() * RUNS;
      self.is.feet = self.is.feet + on - Vec3::new(0.0, speed, 0.0);
      self.is.step += STRIDE * RUNS;
      return ticks < FALLS;
    }
    let eyes = self.is.feet + Vec3::new(0.0, HEIGHT - 0.5, 0.0);
    if fright < STARTLED {
      let him = foe
        .map(|foe| foe.eye)
        .filter(|eye| (*eye - eyes).length() < NEAR.1);
      self.look(him.map(|eye| eye - eyes));
      return true;
    }
    if fright == STARTLED && self.screams {
      // The clock of her coming may stand still at this tick, when he has
      // just died or left the stage. Then he screams once all the same.
      self.screams = false;
      news.push(FightEvent::ShadeScreams(eyes));
    }
    self.is.jaw = rise(fright, STARTLED, 5.0);
    if fright < self.starts {
      self.look(her.map(|her| her - eyes));
      return true;
    }
    self.look(None);
    self.run(fright, field, land, news);
    true
  }

  /// How he is `partial` of the way through the last tick.
  pub(crate) fn pose(&self, partial: f64) -> ShadePose {
    let (was, is) = (&self.was, &self.is);
    let part = |a: f64, b: f64| a + (b - a) * partial;
    ShadePose {
      feet: was.feet.lerp(is.feet, partial),
      yaw: was.yaw + wrapped(is.yaw - was.yaw) * partial,
      head: was.head.mix(is.head, partial),
      step: part(was.step, is.step),
      jaw: part(was.jaw, is.jaw),
    }
  }

  /// Whether the way of something that flew from `from` to `to` in the last
  /// tick has met him.
  pub(crate) fn is_met_by(&self, from: Vec3, to: Vec3) -> bool {
    let top = self.is.feet + Vec3::new(0.0, HEIGHT, 0.0);
    segment_gap((from, to), (self.is.feet, top)).0 < TOUCHED
  }

  /// Whether he has come too near, or strikes him.
  fn is_touched_by(&self, foe: &Foe) -> bool {
    (foe.feet - self.is.feet).length() < NEAR.0
      || (foe.swings
        && self.is_met_by(foe.eye, foe.eye + foe.look * foe.reach))
  }

  /// He runs on by one tick, or leaps.
  fn run(
    &mut self,
    fright: u32,
    field: &SkyField,
    land: &Land<'_>,
    news: &mut Vec<FightEvent>,
  ) {
    let feet = self.is.feet;
    if let Some((_, far)) = self.flickers.filter(|at| at.0 == fright) {
      // Once, also when the clock of her coming stands still at this tick.
      self.flickers = None;
      let there = feet + self.outward(field) * far;
      if let Some(y) = land.floor(there).filter(|_| is_clear(field, there)) {
        self.is.feet = Vec3::new(there.x, y, there.z);
        // He is not seen on the way.
        self.was.feet = self.is.feet;
        return;
      }
    }
    let way = match self.goal {
      Some(goal) => level(goal - feet).unwrap_or(self.ahead()),
      None => self.outward(field),
    };
    // One who has come to the shore runs on over it.
    let way = match self.goal {
      Some(goal) if (goal - feet).horizontal_length() < 2.0 * RUNS => {
        self.goal = Some(goal + way * 40.0);
        way
      }
      _ => way,
    };
    self.is.yaw = way.x.atan2(way.z);
    self.is.step += STRIDE * RUNS;
    let to = feet + way * RUNS;
    match land.floor(to) {
      Some(y) => self.is.feet = Vec3::new(to.x, y, to.z),
      None => {
        self.is.feet = to;
        self.falls = Some((0.0, 0));
        news.push(FightEvent::ShadeLeaps(to));
      }
    }
  }

  /// The way out from the middle, round a tower that stands in it.
  fn outward(&self, field: &SkyField) -> Vec3 {
    let feet = self.is.feet;
    let out = feet - field.middle;
    let angle = out.z.atan2(out.x);
    let (bend, times) = BOWS;
    (0..times)
      .map(|k| {
        let turned = self.bow * (bend * f64::from(k)).to_radians();
        heading(angle + turned)
      })
      .find(|way| is_clear(field, feet + *way * RUNS))
      .unwrap_or(heading(angle))
  }

  /// The way he faces, level and 1 long.
  fn ahead(&self) -> Vec3 {
    let (sin, cos) = self.is.yaw.sin_cos();
    Vec3::new(sin, 0.0, cos)
  }

  /// His head turns toward `to`, from his eyes, or ahead.
  fn look(&mut self, to: Option<Vec3>) {
    let most = HEADS.0.to_radians();
    let wanted = to.map_or(Turn::default(), |to| Turn {
      yaw: wrapped(to.x.atan2(to.z) - self.is.yaw).clamp(-most, most),
      pitch: (-to.y).atan2(to.horizontal_length()).clamp(-most, most),
      roll: 0.0,
    });
    let step = HEADS.1.to_radians();
    let head = &mut self.is.head;
    head.yaw += (wanted.yaw - head.yaw).clamp(-step, step);
    head.pitch += (wanted.pitch - head.pitch).clamp(-step, step);
  }
}

/// The tick of her coming in which one leaps who has `far` ticks to run: the
/// `number`th of the first four, or of the ten. They go one after the other.
fn leap(first: bool, number: u32, far: f64) -> u32 {
  let ((from, each), (from_then, each_then)) = LEAPS;
  let ((stunned, longer), stunned_then) = STUNNED;
  let far = far.ceil() as u32;
  if first {
    (stunned + longer * number + far).max(from + each * number)
  } else {
    (stunned_then + far).max(from_then + each_then * number)
  }
}

/// A place before the eyes of one who arrives, for the `k`th of the fourteen
/// on the side `side`: 1 is the east.
fn before_him(
  field: &SkyField,
  (k, side): (u32, f64),
  rng: &mut Rng,
) -> Vec3 {
  let (aside, south) = if k < CROWD.0 {
    let (aside, south) = CLOSE;
    (between(rng, aside.0, aside.1), south)
  } else {
    let ((least, each), parts, south) = LOOSE;
    let part = between(rng, parts.0, parts.1);
    (least + each * f64::from(k) * part, south)
  };
  let south = between(rng, south.0, south.1);
  field.middle + Vec3::new(side * aside, 0.0, south)
}

/// A place farther off for one of the last ten.
fn far_off(field: &SkyField, rng: &mut Rng) -> Vec3 {
  let (least, most) = FAR;
  let far = least + (most - least) * rng.next_f64().sqrt();
  field.middle + heading(between(rng, 0.0, TAU)) * far
}

/// The place on the shore of the bay on the side `side` at which he leaps.
fn shore(field: &SkyField, side: f64, first: bool, rng: &mut Rng) -> Vec3 {
  let ([west, east], reach) = BAYS;
  let (x, z) = if side > 0.0 { east } else { west };
  let (close, loose) = SHORES;
  let (least, most) = if first { close } else { loose };
  let angle = between(rng, least, most).to_radians();
  let (north, out) = angle.sin_cos();
  let at = Vec3::new(x + side * reach * out, 0.0, z - reach * north);
  field.middle + at
}

/// The feet of one who stands at a place that `draw` gives, or `None` when
/// none of many is free.
fn place(
  field: &SkyField,
  him: Option<Vec3>,
  land: &Land<'_>,
  rng: &mut Rng,
  draw: impl Fn(&mut Rng) -> Vec3,
) -> Option<Vec3> {
  let (from_him, _, from_edge) = ROOM;
  (0..DRAWS).find_map(|_| {
    let at = draw(rng);
    let far = him
      .is_none_or(|him| (at - him).horizontal_length() >= from_him);
    let free = far && is_clear(field, at) && land.holds(at, from_edge);
    let floor = land.floor(at).filter(|_| free)?;
    has_air(land, at, floor).then_some(Vec3::new(at.x, floor, at.z))
  })
}

/// Whether nothing stands on the ground `floor` at `at`, such as a pillar of
/// the way or a rod. It is asked from above, since a ray that begins in a
/// block may not meet it.
fn has_air(land: &Land<'_>, at: Vec3, floor: f64) -> bool {
  let half = [-HALF, HALF];
  half.into_iter().all(|x| {
    half.into_iter().all(|z| {
      let over = |up: f64| Vec3::new(at.x + x, floor + up, at.z + z);
      (land.free)(over(OVER_PILLARS), over(PROBE))
    })
  })
}

/// Whether no tower is near `at`.
fn is_clear(field: &SkyField, at: Vec3) -> bool {
  field.towers.iter().all(|tower| {
    let (dx, dz) = (at.x - tower.pit.x, at.z - tower.pit.z);
    dx.abs().max(dz.abs()) >= tower.half + ROOM.1
  })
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

  /// Where he stands who has just arrived, looking north.
  fn arrival() -> Vec3 {
    stage().middle + Vec3::new(0.5, 8.0, 118.5)
  }

  #[test]
  fn r645_they_go_over_the_edge_before_his_eyes() {
    let disc = Disc::of(&[Tower::default(); 4]);
    let him = arrival();
    for seed in 0..60 {
      let mut rng = Rng::new(seed);
      disc.with(|land| {
        let mut crowd =
          Shade::crowd(&stage(), Some(him), land, &mut rng);
        assert_eq!(crowd.len(), 24);
        let near = |shade: &Shade| {
          (shade.is.feet - him).horizontal_length() < 12.0
        };
        assert!(!crowd.iter().any(near), "one stands too near");
        let (mut screams, mut seen) = (0, 0);
        for fright in 1..=560 {
          let mut news = Vec::new();
          let nobody = (None, None);
          crowd.retain_mut(|shade| {
            shade.tick(fright, &stage(), nobody, land, &mut news)
          });
          for event in news {
            match event {
              FightEvent::ShadeScreams(_) => screams += 1,
              FightEvent::ShadeLeaps(at) => {
                let off = at - him;
                let angle = off.x.atan2(-off.z).to_degrees().abs();
                let before_him = off.length() < 70.0 && angle <= 62.0;
                if before_him && (90..=280).contains(&fright) {
                  seen += 1;
                }
              }
              other => panic!("{other:?} is not of theirs"),
            }
          }
        }
        assert_eq!(screams, 4);
        assert!(seen >= 8, "seed {seed}: he sees {seen} of them leap");
        assert!(crowd.is_empty(), "{} are still there", crowd.len());
      });
    }
  }

  #[test]
  fn r645_who_comes_near_or_strikes_finds_one_gone() {
    let disc = Disc::of(&[Tower::default(); 4]);
    let mut rng = Rng::new(3);
    let feet = stage().middle;
    let calm = Shade::new(feet, None, false, &mut rng);
    let stays = |off: Vec3, swings: bool| {
      let mut shade = calm;
      let mut foe = foe_at(feet + off, feet + off);
      foe.swings = swings;
      let who = (Some(&foe), None);
      disc.with(|land| {
        shade.tick(0, &stage(), who, land, &mut Vec::new())
      })
    };
    // He looks north, so he strikes at one who is north of him.
    let south = |far: f64| Vec3::new(0.0, 0.0, far);
    assert!(!stays(south(2.9), false));
    assert!(stays(south(3.3), false));
    assert!(!stays(south(3.3), true));
    assert!(stays(south(5.0), true));
    // An arrow through him.
    let (from, to) = (Vec3::new(-2.0, 1.0, 0.2), Vec3::new(2.0, 1.4, 0.2));
    assert!(calm.is_met_by(feet + from, feet + to));
    let over = Vec3::new(0.0, 4.0, 0.0);
    assert!(!calm.is_met_by(feet + from + over, feet + to + over));
  }

  #[test]
  fn r645_they_look_at_one_who_is_near_and_not_at_one_who_is_far() {
    let disc = Disc::of(&[Tower::default(); 4]);
    let mut shade =
      Shade::new(stage().middle, None, false, &mut Rng::new(3));
    let look = |shade: &mut Shade, off: Vec3| {
      let foe = foe_at(stage().middle + off, stage().middle + off);
      for _ in 0..10 {
        let who = (Some(&foe), None);
        let stays = disc.with(|land| {
          shade.tick(0, &stage(), who, land, &mut Vec::new())
        });
        assert!(stays);
      }
      shade.pose(1.0)
    };
    let (sin, cos) = (shade.is.yaw + 0.8).sin_cos();
    let beside = Vec3::new(sin, 0.0, cos);
    let near = look(&mut shade, beside * 10.0);
    assert!((near.head.yaw - 0.8).abs() < 1e-6, "{:?}", near.head);
    let far = look(&mut shade, beside * 30.0);
    assert_eq!(far.head.yaw, 0.0);
  }

  #[test]
  fn r645_a_clock_that_stands_still_makes_nobody_scream_or_vanish_twice() {
    // He dies in the very tick in which they are startled, or in which one
    // of them vanishes: her clock stands until he is back.
    let disc = Disc::of(&[Tower::default(); 4]);
    let field = stage();
    let ticks = |shade: &mut Shade, fright: u32| {
      let mut news = Vec::new();
      for _ in 0..20 {
        let stays = disc.with(|land| {
          shade.tick(fright, &field, (None, None), land, &mut news)
        });
        assert!(stays);
      }
      news.len()
    };
    let mut rng = Rng::new(645);
    let feet = field.middle;
    let mut screams = Shade::new(feet, None, true, &mut rng);
    screams.starts = STARTLED + 10;
    assert_eq!(ticks(&mut screams, STARTLED), 1);
    let mut vanishes = Shade::new(feet, None, false, &mut rng);
    vanishes.flickers = Some((STARTLED + 20, 15.0));
    assert_eq!(ticks(&mut vanishes, STARTLED + 20), 0);
    let far = (vanishes.is.feet - feet).horizontal_length();
    // Once 15 blocks, and 19 ticks of running.
    assert!((far - 15.0 - 19.0 * RUNS).abs() < 1e-6, "{far} blocks");
  }

  #[test]
  fn r645_one_who_runs_outward_goes_round_a_tower() {
    let disc = Disc::of(&[Tower::default(); 4]);
    let field = stage();
    // Straight before the Garden, which lies in his way.
    let feet = field.middle + Vec3::new(40.0, 0.0, 40.4);
    let mut shade = Shade::new(feet, None, false, &mut Rng::new(5));
    let mut news = Vec::new();
    let mut leapt = false;
    for fright in 60..600 {
      let gone = !disc.with(|land| {
        shade.tick(fright, &field, (None, None), land, &mut news)
      });
      let pit = field.towers[2].pit;
      let off = shade.is.feet - pit;
      assert!(off.x.abs().max(off.z.abs()) >= 15.9, "{off:?}");
      leapt |= !news.is_empty();
      if gone {
        break;
      }
    }
    assert!(leapt, "he is still on the island");
  }
}
