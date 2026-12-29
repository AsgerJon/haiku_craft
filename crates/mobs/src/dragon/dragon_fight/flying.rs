//! Where the dragon goes in a tick (docs/dragon_design.md, 6.3, 7.2, 8.1 and
//! 8.2; R645, R701).
//!
//! The acts of the record lead. In phase one and in phase two she decides
//! at the end of each leg what comes next (`Hunt`); in her coming and in
//! her two ends she is where the clock of the act has her.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use haiku_core::{DragonAct, DragonRecord, Tower, TowerStage, Vec3};

use super::{DragonFight, GROWLS};
use crate::dragon::breath::Breath;
use crate::dragon::course::Course;
use crate::dragon::fight_event::FightEvent;
use crate::dragon::flight_leg::FlightLeg;
use crate::dragon::foe::Foe;
use crate::dragon::hunt::Hunt;
use crate::dragon::now::Now;
use crate::dragon::pass::Pass;
use crate::dragon::quarry::Quarry;
use crate::dragon::road::Road;
use crate::dragon::ways::chase::round_on;
use crate::dragon::ways::ends::{
  ascent, coming, hanging_place, plough, to_hang, tumble, ASCENDS, TUMBLES,
};
use crate::dragon::ways::level;
use crate::dragon::ways::rings::{circling, homeward, shy};
use crate::dragon::ways::ruin::{round_ruin, side_of, soonest, EACH};
use crate::dragon::{rise, Dragon, HER_DEATH};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks from the glass to her first blow at the ruin: 60 after the
/// blast (docs/dragon_design.md, 7.2 and 24.2).
const FIRST_BLOW: u32 = Tower::BLAST + AFTER_BLAST;

/// The ticks from the blast to it.
const AFTER_BLAST: u32 = 60;

/// How far she keeps from him on her circles, and from one in a tower
/// (docs/dragon_design.md, 12). The second holds while a crystal ticks too.
/// Her wings reach 32 blocks from her heart (R701).
const KEEPS: (f64, f64) = (50.0, 34.0);

/// How far a glass that breaks throws her out of her circle, in blocks, for
/// how many ticks in all, and in how many of them outward (APPROX, 7.2).
const JOLT: (f64, u32, f64) = (9.0, 40, 6.0);

/// How much of that goes up for each block outward: outward there is a tower
/// (APPROX, R701).
const JOLTS_UP: f64 = 2.0;

/// The ticks for which he must have been there before she flies at him, when
/// he was away or the fight was settled anew (APPROX, R645).
const WAITS: u32 = 60;

/// How far beside the island she still follows him, in blocks (APPROX,
/// R645).
const FOLLOWS: f64 = 40.0;

/// Every so many ticks she lays the way in anew, while more than this are
/// left of it (docs/dragon_design.md, 6.3).
const RELAY: (u32, u32) = (10, 5);

/// How many of her first passes come from where he looks, and how often she
/// goes on round for that before she comes from anywhere (the same). These
/// rounds do not say that he hides.
const FROM_HIS_LOOK: (u32, u32) = (2, 3);

/// How far round the middle she goes when she has found no way, and to
/// gather after a pass, in degrees (APPROX, the program).
const ROUNDS: (f64, f64) = (40.0, 30.0);

/// With fewer parts lost than this she gathers after each pass, then after
/// every other one (APPROX, the program; 4 before R722, now she has hardly
/// any patience left).
const PATIENT: u8 = 1;

/// He hides when she has found no way from any side so often in a row, or
/// has broken off so many lines (docs/dragon_design.md, 6.3).
const HIDES: (u32, u32) = (4, 3);

/// How high over him she stands then (`over_him`), how fast she comes there,
/// and the least and the most ticks of it (the same; the rest APPROX, R645).
const VOLLEY: (f64, f64, f64, f64) = (40.0, 1.6, 20.0, 90.0);

/// The ticks from ball to ball, how many there are, and how far she goes
/// after him in that time.
const VOLLEYS: (u32, u32, f64) = (12, 3, 5.0);

/// How fast she drifts as she stands in the air.
const DRIFTS: f64 = 0.3;

/// The ticks of a leg in which she stands over the middle.
const STANDS: u32 = 20;

/// She swerves by this place in the fan of ways at least: 30 degrees
/// (APPROX, R645).
const SWERVES: u32 = 5;

/// How far she still drifts upward before she hangs still, in blocks, and
/// what is left of her speed from tick to tick (APPROX, 8.1).
const DRIFTS_UP: (f64, f64) = (1.4, 0.8);

/// How much faster she falls in a tick, and how high over the ground her
/// heart is when she strikes it, head first (the same; 2 before she had
/// grown: her snout is 27 blocks before her heart, R701).
const FALLS: (f64, f64) = (0.1, 27.0);

/// How high she goes over him in her plough, in blocks, and in how many
/// ticks (APPROX, 8.2).
const HUMP: (f64, f64) = (2.0, 14.0);

// Every figure here that is not marked as structural is our own (APPROX,
// R645), as docs/dragon_design.md has it in the places that are named.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonFight {
  /// What has changed in the record since the last tick: an act that has
  /// begun, a glass that broke. An act that does not follow the last one
  /// comes from a command, and the fight is settled anew.
  pub(super) fn follow(&mut self, now: &Now<'_>) {
    let act = now.story.act;
    if self.act != Some(act) {
      let before = self.act.replace(act);
      if before.is_some_and(|before| self.goes_on(before, act)) {
        self.begin_act(now);
      } else {
        self.settle(now.story, now.foe);
      }
    }
    let stages = now.story.towers.map(|tower| tower.stage);
    for (tower, stage) in stages.into_iter().enumerate() {
      let before = std::mem::replace(&mut self.stages[tower], stage);
      if before == stage || act != DragonAct::Circling {
        continue;
      }
      if stage == TowerStage::Broken {
        self.is_thrown_out();
      }
      // A glass that breaks, or a ruin that waits, changes where she goes.
      if self.hunt == Hunt::Ring {
        if let Some(her) = &mut self.her {
          her.road = Road::default();
        }
      }
    }
  }

  /// Whether the act `act` follows the act `before` by itself.
  fn goes_on(&self, before: DragonAct, act: DragonAct) -> bool {
    use DragonAct::{
      Angry, ByArrows, ByHand, Circling, Coming, Falling, Gone, LockBreaks,
      Unmet,
    };
    let follows = matches!(
      (before, act),
      (Unmet, Coming)
        | (Coming, Circling)
        | (Circling, LockBreaks)
        | (LockBreaks, Angry)
        | (Angry, ByArrows | ByHand)
        | (ByArrows | ByHand, Falling)
        | (Falling, Gone)
    );
    follows && (before == Unmet || act >= Falling || self.her.is_some())
  }

  /// The act of the record has just begun.
  fn begin_act(&mut self, now: &Now<'_>) {
    match now.story.act {
      DragonAct::Unmet => {}
      DragonAct::Coming => {
        let legs = coming(&now.sky);
        let mut her = Dragon::new(legs[0].course(0));
        her.road = Road::of(&legs);
        self.her = Some(her);
        self.hunt = Hunt::Ring;
        self.ring = 1;
      }
      DragonAct::Circling => {
        let glasses = now.story.glasses_broken();
        self.breath = Breath::new(glasses, &mut self.rng);
      }
      DragonAct::LockBreaks => {
        self.pass = None;
        self.lock_struck = false;
        self.hunt = Hunt::Ring;
        if let Some(her) = &mut self.her {
          her.road = Road::of(&[to_hang(&now.sky, her.course)]);
        }
      }
      DragonAct::Angry => {
        self.pass = None;
        self.passes = 0;
        self.failed = (0, 0);
        self.gathers = false;
        self.hunt = Hunt::Round;
        if let Some(her) = &mut self.her {
          her.road = Road::default();
        }
      }
      DragonAct::ByArrows => {
        self.calm();
        self.lay_ascent(now);
      }
      DragonAct::ByHand => {
        self.calm();
        self.waited = 0;
        let way = plough(&now.sky, self.course(), self.side, now.land);
        self.go(way);
      }
      DragonAct::Falling | DragonAct::Gone => {
        self.calm();
        self.her = None;
        self.shades.clear();
      }
    }
  }

  /// Lays the road of her end by arrows from where she is.
  fn lay_ascent(&mut self, now: &Now<'_>) {
    let first = tumble(&now.sky, self.course(), now.land);
    let mut legs = vec![first];
    legs.extend(ascent(&now.sky, first.end(), now.land));
    if let Some(her) = &mut self.her {
      her.road = Road::of(&legs);
    }
  }

  /// A glass has broken: she is thrown out of her circle.
  fn is_thrown_out(&mut self) {
    let Some(her) = &self.her else {
      return;
    };
    if let Some(out) = level(her.at - self.field.middle) {
      let out = out + Vec3::new(0.0, JOLTS_UP, 0.0);
      self.jolt = Some((out.normalized(), 0));
    }
  }

  /// She moves by one tick.
  pub(super) fn fly(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    let Some(her) = &mut self.her else {
      return;
    };
    her.begin();
    let clock = now.story.clock;
    match now.story.act {
      DragonAct::Unmet | DragonAct::Falling | DragonAct::Gone => {}
      DragonAct::Coming => her.fly_to(clock),
      DragonAct::LockBreaks => {
        if her.fly() {
          let place = Course {
            at: hanging_place(&now.sky),
            ..her.course
          };
          let leg = FlightLeg::in_ticks(her.course, place, STANDS);
          her.road = Road::of(&[leg]);
        }
      }
      DragonAct::Circling | DragonAct::Angry => self.fly_on(now, news),
      DragonAct::ByArrows => self.die(now),
      DragonAct::ByHand => self.lie_down(now, news),
    }
    self.stagger();
  }

  /// Adds to her place what a broken glass has thrown her out of her way.
  fn stagger(&mut self) {
    let (Some((out, gone)), Some(her)) = (self.jolt, &mut self.her) else {
      return;
    };
    let (far, ticks, rises) = JOLT;
    let gone = gone + 1;
    self.jolt = (gone < ticks).then_some((out, gone));
    let back = 1.0 - rise(gone, rises as u32, f64::from(ticks) - rises);
    let share = rise(gone, 0, rises) * back;
    her.be_at(her.course, her.course.at + out * (far * share));
  }

  /// One tick of phase one or two.
  fn fly_on(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    if let Some(hunt) = self.forced.take() {
      self.obey(now, hunt);
    }
    if self.practice.is_some() && self.pass.is_none() {
      self.try_practice(now);
    }
    if self.her.as_ref().is_some_and(|her| her.road.is_empty()) {
      self.choose(now);
    }
    let Some(her) = &mut self.her else {
      return;
    };
    let there = her.fly();
    match self.hunt {
      Hunt::WayIn => self.come_in(now, there, news),
      Hunt::Line if there => self.climb(),
      Hunt::Line if self.is_barred(now) => {
        self.failed.1 += 1;
        self.break_off(now, SWERVES);
      }
      Hunt::ToRuin(tower) if there => {
        self.hunt = Hunt::AtRuin(tower);
        self.tear(now, tower, true, news);
      }
      Hunt::AtRuin(tower) => self.tear(now, tower, there, news),
      Hunt::Volley if there => self.stand_over(now, news),
      Hunt::Ring | Hunt::Round | Hunt::Climb if there => self.choose(now),
      _ => {}
    }
  }

  /// Gives her a new road from where she is.
  fn go(&mut self, leg: FlightLeg) {
    if let Some(her) = &mut self.her {
      her.road = Road::of(&[leg]);
    }
  }

  /// How she flies now.
  ///
  /// # Panics
  ///
  /// When she is not there. Whoever asks has seen to that.
  fn course(&self) -> Course {
    let her = self.her.as_ref();
    her.expect("she decides only while she is there").course
  }

  /// What a command wants of her.
  fn obey(&mut self, now: &Now<'_>, hunt: Hunt) {
    let her = self.course();
    self.pass = None;
    match hunt {
      Hunt::ToRuin(tower) | Hunt::AtRuin(tower) => {
        let way = soonest(&now.sky, her, usize::from(tower), None);
        if let Some(way) = way {
          self.hunt = Hunt::ToRuin(tower);
          self.go(way);
        }
      }
      Hunt::Volley => self.begin_volley(now),
      Hunt::Climb => self.break_off(now, 0),
      _ => {
        self.hunt = Hunt::Climb;
        self.choose(now);
      }
    }
  }

  /// Her next leg, when she is at the end of one and no ruin and no pass
  /// holds her.
  fn choose(&mut self, now: &Now<'_>) {
    self.pass = None;
    if now.story.act == DragonAct::Angry {
      self.choose_hunt(now);
    } else {
      self.choose_circle(now);
    }
  }

  /// The next leg of phase one.
  fn choose_circle(&mut self, now: &Now<'_>) {
    let (sky, her) = (&now.sky, self.course());
    if self.hunt != Hunt::Ring {
      let (leg, ring) = homeward(sky, her);
      (self.hunt, self.ring) = (Hunt::Ring, ring);
      return self.go(leg);
    }
    let him = |near: bool| {
      now.foe.map(|foe| {
        let near = near || foe.inside.is_some();
        (foe.eye, if near { KEEPS.1 } else { KEEPS.0 })
      })
    };
    let towers = &now.story.towers;
    let torn = towers.iter().position(|t| t.stage == TowerStage::Torn);
    let way = torn.and_then(|tower| {
      soonest(sky, her, tower, him(true)).map(|leg| (leg, tower))
    });
    if let Some((leg, tower)) = way {
      self.hunt = Hunt::ToRuin(tower as u8);
      return self.go(leg);
    }
    // Of several crystals that tick the one that blows up first.
    let ticks = |tower: &usize| {
      let tower = &towers[*tower];
      (tower.stage == TowerStage::Broken).then_some(tower.clock)
    };
    let next = (0..towers.len())
      .filter(|tower| ticks(tower).is_some())
      .max_by_key(ticks);
    let (leg, ring) = match next.filter(|_| torn.is_none()) {
      Some(tower) => {
        let left =
          i64::from(FIRST_BLOW) - i64::from(towers[tower].clock);
        let fear = (tower, left);
        let rng = &mut self.rng;
        let (leg, ring) = shy(sky, her, self.ring, fear, him(true), rng);
        if ring.is_none() {
          self.hunt = Hunt::ToRuin(tower as u8);
        }
        (leg, ring.unwrap_or(self.ring))
      }
      None => circling(sky, her, self.ring, him(false), &mut self.rng),
    };
    self.ring = ring;
    self.go(leg);
  }

  /// She is at the ruin `tower`: a blow at each of its sides, one after the
  /// other, and off again when it is down.
  fn tear(
    &mut self,
    now: &Now<'_>,
    tower: u8,
    there: bool,
    news: &mut Vec<FightEvent>,
  ) {
    let ruin = now.story.towers[usize::from(tower)];
    if ruin.stage != TowerStage::Torn {
      return self.choose(now);
    }
    if there {
      let her = self.course();
      self.go(round_ruin(&now.sky, her, usize::from(tower)));
    }
    let pit = self.field.towers[usize::from(tower)].pit;
    let side = side_of(pit, self.course().at);
    let due = if ruin.struck == 0 { AFTER_BLAST } else { EACH };
    if ruin.clock >= due && ruin.struck & (1 << side) == 0 {
      self.strike_ruin(now, tower, side, news);
    }
  }

  /// The next leg of phase two: a way in to him, or on round the middle.
  fn choose_hunt(&mut self, now: &Now<'_>) {
    let (sky, her) = (&now.sky, self.course());
    let Some(prey) = self.prey(now).copied() else {
      self.failed = (0, 0);
      self.hunt = Hunt::Round;
      return self.go(round_on(sky, her, ROUNDS.0));
    };
    let gathers = std::mem::take(&mut self.gathers);
    if gathers && (now.lost() < PATIENT || self.rng.chance(0.5)) {
      self.hunt = Hunt::Round;
      return self.go(round_on(sky, her, ROUNDS.1));
    }
    let (passes, tries) = FROM_HIS_LOOK;
    let looks = if self.passes < passes { tries } else { 0 };
    let hides = self.failed.0 >= looks + HIDES.0 || self.failed.1 >= HIDES.1;
    if hides && !prey.peaceful {
      return self.begin_volley(now);
    }
    let look = (self.failed.0 < looks).then_some(prey.look);
    if !self.begin_pass(now, &prey, look, 0.0) {
      self.failed.0 += 1;
      self.hunt = Hunt::Round;
      self.go(round_on(sky, her, ROUNDS.0));
    }
  }

  /// Him, when she flies at him: he has been there for a while, and not far
  /// beside the island.
  fn prey<'f>(&self, now: &Now<'f>) -> Option<&'f Foe> {
    let foe = now.foe?;
    let far = (foe.feet - self.field.middle).horizontal_length();
    let near = far <= self.field.rim + FOLLOWS;
    (near && self.stood >= WAITS).then_some(foe)
  }

  /// She chooses a way in to him, if there is one, `aside` blocks beside
  /// him. `look` is where he looks when she shall come from there.
  fn begin_pass(
    &mut self,
    now: &Now<'_>,
    foe: &Foe,
    look: Option<Vec3>,
    aside: f64,
  ) -> bool {
    let her = self.course();
    let chase = now.chase(aside);
    let way = chase.choose(her, &quarry(foe), look, &mut self.rng);
    let Some(way) = way else {
      return false;
    };
    self.pass = Some(Pass::new(way.side, way.line, aside));
    self.hunt = Hunt::WayIn;
    self.failed.0 = 0;
    self.go(way.leg);
    true
  }

  /// A pass that a command wants, as soon as there is a way: at the end of a
  /// leg, and every half second.
  fn try_practice(&mut self, now: &Now<'_>) {
    let (Some(foe), Some(aside)) = (now.foe, self.practice) else {
      return;
    };
    let due = self.stood.is_multiple_of(RELAY.0) || self.left() == 0;
    let busy = matches!(self.hunt, Hunt::ToRuin(_) | Hunt::AtRuin(_));
    if due && !busy && self.begin_pass(now, foe, Some(foe.look), aside) {
      self.practice = None;
    }
  }

  /// She is on the way in: every half second she lays it anew, and at its
  /// end she roars and fixes the line.
  fn come_in(
    &mut self,
    now: &Now<'_>,
    there: bool,
    news: &mut Vec<FightEvent>,
  ) {
    let Some(mut pass) = self.pass else {
      return self.choose(now);
    };
    let her = self.course();
    let chase = now.chase(pass.aside);
    if !there {
      let (each, rest) = RELAY;
      let due = self.gone().is_multiple_of(each);
      if !due || self.left() <= rest {
        return;
      }
      let way = now
        .foe
        .and_then(|foe| chase.again(her, &quarry(foe), pass.side));
      if let Some(way) = way {
        pass.side = way.side;
        pass.line = way.line;
        self.pass = Some(pass);
        self.go(way.leg);
      }
      return;
    }
    let legs = now.foe.and_then(|foe| chase.line(her, &quarry(foe)));
    let Some([line, climb]) = legs else {
      self.failed.1 += 1;
      return self.break_off(now, 0);
    };
    pass.line = line.ticks();
    pass.climb = Some(climb);
    self.pass = Some(pass);
    self.hunt = Hunt::Line;
    self.go(line);
    news.push(FightEvent::Roar);
  }

  /// Whether something stands between her and the end of her line, which is
  /// at him: a wall that he has put up since she roared, when nothing stood
  /// there. She does not come through it, and three such lines have her
  /// think that he hides.
  fn is_barred(&self, now: &Now<'_>) -> bool {
    let Some(her) = self.her.as_ref().filter(|_| now.foe.is_some()) else {
      return false;
    };
    let end = her.road.course(her.road.left());
    end.is_some_and(|end| !now.land.is_wide(end.at, her.at))
  }

  /// She has come to the end of the line, over the place where he was, and
  /// climbs behind it.
  fn climb(&mut self) {
    self.hunt = Hunt::Climb;
    self.passes += 1;
    self.failed = (0, 0);
    self.gathers = true;
    if let Some(leg) = self.pass.and_then(|pass| pass.climb) {
      self.go(leg);
    }
  }

  /// She breaks off a pass and goes up, straight on or aside: `first` is
  /// where in the fan of ways she begins to look.
  fn break_off(&mut self, now: &Now<'_>, first: u32) {
    let leg = now.chase(0.0).off_again(self.course(), first);
    self.pass = None;
    self.hunt = Hunt::Climb;
    self.go(leg);
  }

  /// Struck in time she swerves, and the pass is over. It counts as one that
  /// she has flown: she gathers before the next.
  pub(super) fn swerve(&mut self, now: &Now<'_>) {
    self.break_off(now, SWERVES);
    self.passes += 1;
    self.failed = (0, 0);
    self.gathers = true;
  }

  /// He hides: she goes to stand over him.
  fn begin_volley(&mut self, now: &Now<'_>) {
    let her = self.course();
    self.failed = (0, 0);
    self.volley = 0;
    let Some(foe) = now.foe else {
      return;
    };
    let (_, speed, least, most) = VOLLEY;
    let over = over_him(now, foe);
    let way = level(over - her.at).unwrap_or(her.way);
    let ticks = (over - her.at).length() / speed;
    let ticks = ticks.clamp(least, most).round() as u32;
    let to = Course::new(over, way, DRIFTS);
    self.hunt = Hunt::Volley;
    self.go(FlightLeg::in_ticks(her, to, ticks));
  }

  /// She stands over him: she growls, spits three times, and looks for a way
  /// to him again.
  fn stand_over(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    let (ticks, balls, follows) = VOLLEYS;
    let her = self.course();
    let foe = now.foe.filter(|foe| !foe.peaceful);
    let Some(foe) = foe.filter(|_| self.volley <= balls) else {
      self.hunt = Hunt::Climb;
      return self.choose(now);
    };
    if self.volley == 0 {
      news.push(FightEvent::Growl);
    } else {
      self.shoot(foe, true, news);
    }
    self.volley += 1;
    let off = over_him(now, foe) - her.at;
    let off = off * (follows / off.length().max(follows));
    let to = Course::new(her.at + off, her.way, DRIFTS);
    self.go(FlightLeg::in_ticks(her, to, ticks));
  }

  /// How far her jaw is open as she stands over him and draws breath.
  pub(super) fn volley_jaw(&self) -> f64 {
    let (ticks, balls, _) = VOLLEYS;
    if self.volley > balls {
      return 0.0;
    }
    f64::from(self.gone()) / f64::from(ticks)
  }

  /// Her end by arrows: she tumbles, climbs, hangs and falls, all of it by
  /// the clock of the act.
  fn die(&mut self, now: &Now<'_>) {
    if self.her.as_ref().is_some_and(|her| her.road.is_empty()) {
      self.lay_ascent(now);
    }
    let clock = now.story.clock;
    let (middle, top) = (self.field.middle, now.sky.top());
    let Some(her) = &mut self.her else {
      return;
    };
    her.fly_to(clock.min(TUMBLES + ASCENDS));
    let (hangs, _, falls) = HER_DEATH;
    if clock <= hangs {
      return;
    }
    let (drift, left) = DRIFTS_UP;
    let up = drift * (1.0 - left.powi((clock - hangs) as i32));
    let over = Vec3::new(middle.x, her.course.at.y + up, middle.z);
    let ticks = f64::from(clock.saturating_sub(falls));
    let (faster, floor) = FALLS;
    let down = 0.5 * faster * ticks * (ticks + 1.0);
    let y = (over.y - down).max(top + floor);
    let fallen = Vec3::new(over.x, y, over.z);
    let course = Course {
      speed: faster * ticks,
      ..her.course
    };
    her.be_at(course, fallen);
  }

  /// Her end by hand: she ploughs the ground, and when the place before his
  /// eyes is known she goes there and lies still. If he does not look she
  /// growls once.
  fn lie_down(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    let Some(her) = &mut self.her else {
      return;
    };
    let hump = |share: f64| {
      Vec3::new(0.0, HUMP.0 * (PI * share.min(1.0)).sin(), 0.0)
    };
    if let Some((road, _)) = &mut self.lying {
      road.go_to(road.gone().saturating_add(1));
      let share = f64::from(road.gone()) / f64::from(road.ticks());
      if let Some(course) = road.course(0) {
        her.be_at(course, course.at + hump(share));
      }
    } else {
      her.fly_to(now.story.clock);
      let share = f64::from(now.story.clock) / HUMP.1;
      her.be_at(her.course, her.course.at + hump(share));
    }
    if now.story.clock == DragonRecord::WAITS_AT {
      self.waited += 1;
      if self.waited == GROWLS {
        news.push(FightEvent::Growl);
      }
    }
  }
}

/// Where she stands over him when he hides. When he has dug himself in it is
/// as high over the ground, or she would hang in the rock.
fn over_him(now: &Now<'_>, foe: &Foe) -> Vec3 {
  let ground = now.sky.top() + 1.0;
  let y = foe.feet.y.max(ground) + VOLLEY.0;
  Vec3::new(foe.feet.x, y, foe.feet.z)
}

/// Where he is and what he runs.
fn quarry(foe: &Foe) -> Quarry {
  Quarry {
    feet: foe.feet,
    run: foe.run(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
