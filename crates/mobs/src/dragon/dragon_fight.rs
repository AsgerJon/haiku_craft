//! DragonFight: the fight with the dragon (docs/dragon_design.md, 6, 7.4,
//! 8.1, 8.2, 14.4 and 24.1; R645, R701).
//!
//! It is one value of the session. It gets the story, the player, the arrows
//! of the tick and the land, and gives back what has happened. It changes
//! neither the world nor the record, and nothing of it is saved: the record
//! owns every clock, and `settle` puts her where the record has her.
//!
//! What it does in a tick lies in `flying` (where she goes), `hitting` (the
//! blade, the arrows, the hit) and `burning` (her fire).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  DragonAct, DragonRecord, EntityId, Rng, TowerStage, Vec3,
};

use super::arm::Arm;
use super::arrow_fate::ArrowFate;
use super::breath::Breath;
use super::course::Course;
use super::embers::Embers;
use super::fight_event::FightEvent;
use super::fireball::Fireball;
use super::foe::Foe;
use super::hunt::Hunt;
use super::land::Land;
use super::manner::Manner;
use super::now::Now;
use super::pass::Pass;
use super::road::Road;
use super::room::Room;
use super::shade::{Shade, STARTLED};
use super::sky_field::SkyField;
use super::skyline::Skyline;
use super::stance::Stance;
use super::ways::chase::{GATHERS, GATHERS_AT};
use super::ways::ends::{coming, hanging_place, round_him, LIES};
use super::ways::level;
use super::ways::rings::{CRUISE, RINGS};
use super::Dragon;
use super::HER_DEATH;
use crate::ball_pose::BallPose;
use crate::dragon_frame::DragonFrame;
use crate::dragon_pose::DragonPose;
use crate::shade_pose::ShadePose;

mod burning;
mod flying;
mod hitting;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks before she passes him at which the plates before her heart
/// open (docs/dragon_design.md, 6.5): as long before the roar as ever, which
/// comes 10 ticks sooner since she has grown (R701; 54 before).
const OPENS: u32 = 64;

/// The ticks behind him after which they shut (the same).
const SHUTS: u32 = 10;

/// The ticks of `LockBreaks` from which on her heart shows itself (the same,
/// 10.6).
const LOCK_OPENS: u32 = 40;

/// The ticks from beat to beat of her heart by the parts that are lost (the
/// same, 10.6).
const HEARTBEATS: [u32; 6] = [22, 20, 18, 15, 12, 10];

/// The tick of `LockBreaks` in which it beats for the first time.
const FIRST_BEAT: u32 = 60;

/// The ticks of `ByArrows` and of `ByHand` in which it beats (the same).
const LAST_HEARTBEATS: ([u32; 4], [u32; 4]) =
  ([8, 30, 66, 110], [34, 58, 84, 190]);

/// The ticks for which she has waited for his eyes when she growls once
/// (docs/dragon_design.md, 8.2). The clock stands at `WAITS_AT` then.
const GROWLS: u32 = 20;

/// The tick of `ByHand` from which on she turns to him where she lies.
const TURNS_TO_HIM: u32 = 34;

/// So many ticks ahead her head goes on a bent way (the same, 6.1).
const AHEAD: u32 = 8;

/// So many ticks from now she looks for the room that she has. Her wings go
/// up and down in 8 (`Room`; APPROX, R701).
const SOON: [u32; 3] = [0, 4, AHEAD];

/// So near she is to the middle when she stands in the air there, in blocks
/// (APPROX, R645).
const HANGING: f64 = 8.0;

/// How far the tip of her snout is before her heart as she lies, and how far
/// over it, in blocks (worked out from `DragonPose::LIE`, R649).
const SNOUT: (f64, f64) =
  (9.417 * DragonFrame::GROWN, 0.289 * DragonFrame::GROWN);

/// How far before him her heart is after a load of the end by hand, and how
/// high over the middle after one of the end by arrows
/// (docs/dragon_design.md, 11.1 and 24.1; 24 and 30 before she had grown).
const AFTER_A_LOAD: (f64, f64) = (45.0, 45.0);

/// How fast she flies over the middle then (APPROX, R645).
const ADRIFT: f64 = 0.9;

/// So far ahead of her lies what she looks at on her way to the place before
/// his eyes, in blocks (structural: straight ahead).
const AHEAD_OF_HER: f64 = 100.0;

/// Where in `DragonFight::pauses` the embers, the falling stones and the
/// wind of her wings count (structural).
const EMBERS: usize = 0;

/// The falling stones, see `EMBERS`.
const STONES: usize = 1;

/// The wind of her wings, see `EMBERS`.
const WINDS: usize = 2;

/// How far beside him a pass goes to practise the blow there, in blocks
/// (docs/dragon_design.md, 11.4 and 24.1): she would strike him from less
/// than 2.1.
const BESIDE: f64 = 4.0;

// Every figure here that is not marked as structural is our own (APPROX,
// R645), as docs/dragon_design.md has it in the places that are named.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// All of the fight that moves and is not saved: she, her fireballs, their
/// embers, the figures of the island, and his arm.
#[derive(Clone, Debug)]
pub struct DragonFight {
  /// The stage.
  field: SkyField,
  /// Her chance.
  rng: Rng,
  /// The act of the last tick, `None` before the first.
  act: Option<DragonAct>,
  /// Its clock.
  clock: u32,
  /// Whether that clock has moved in this tick, or an act has begun.
  moves: bool,
  /// The towers in the last tick.
  stages: [TowerStage; 4],
  /// She, as long as she is there.
  her: Option<Dragon>,
  /// What she is about.
  hunt: Hunt,
  /// The circle on which her way ends (`RINGS`).
  ring: usize,
  /// The pass that is on its way.
  pass: Option<Pass>,
  /// The passes that she has flown, those too from which an arrow drove her
  /// away.
  passes: u32,
  /// How often in a row she has found no way to him, and how often in a row
  /// she has broken off a line.
  failed: (u32, u32),
  /// Whether she has just flown a pass and gathers for the next one.
  gathers: bool,
  /// The balls that she has spat over him, counted from 1, and 0 on the way
  /// to him.
  volley: u32,
  /// The ticks for which he has been there without a break.
  stood: u32,
  /// The ticks for which he has been out of the towers.
  outside: u32,
  /// When she spits.
  breath: Breath,
  /// Her fireballs.
  balls: Vec<Fireball>,
  /// The embers that glow.
  embers: Vec<Embers>,
  /// The ticks until embers, falling stones and the wind of her wings may
  /// meet him again.
  pauses: [u32; 3],
  /// His arm.
  arm: Arm,
  /// The arrows that have rung on her, and for how many ticks more they are
  /// let alone.
  rung: Vec<(EntityId, u32)>,
  /// The way in which a glass that broke throws her out of her circle, and
  /// for how many ticks already.
  jolt: Option<(Vec3, u32)>,
  /// The ticks since the last beat of her heart.
  pulse: u32,
  /// Whether an arrow has struck her heart while the lock broke.
  lock_struck: bool,
  /// The side to which she throws him when his hand has struck: 1 is her
  /// left, else -1.
  side: f64,
  /// The way to the place before his eyes, and the way she looks there.
  lying: Option<(Road, Vec3)>,
  /// The ticks for which she has waited for his eyes.
  waited: u32,
  /// The tick of her coming by which the figures of the island go, 0 as long
  /// as they are calm.
  fright: u32,
  /// Whether they are to come to stand as soon as there is land.
  calls: bool,
  /// The figures of the island.
  shades: Vec<Shade>,
  /// What a command wants her to do.
  forced: Option<Hunt>,
  /// How far beside him a pass goes that a command wants.
  practice: Option<f64>,
  /// Whether a command wants a fireball.
  spits: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonFight {
  /// How far the tip of her snout is before her heart as she lies, and how
  /// far over it, in blocks: for whoever looks for the place of
  /// `lie_before`.
  pub const SNOUT: (f64, f64) = SNOUT;

  /// How high her heart is over the ground as she lies, in blocks.
  pub const LIES: f64 = LIES;

  /// The fight on the stage `field`, before anything has happened. `settle`
  /// or the first tick puts her where the story has her.
  pub fn begin(field: SkyField, mut rng: Rng) -> DragonFight {
    DragonFight {
      field,
      act: None,
      clock: 0,
      moves: false,
      stages: [TowerStage::Whole; 4],
      her: None,
      hunt: Hunt::Ring,
      ring: 1,
      pass: None,
      passes: 0,
      failed: (0, 0),
      gathers: false,
      volley: 0,
      stood: 0,
      outside: 0,
      breath: Breath::new(0, &mut rng),
      balls: Vec::new(),
      embers: Vec::new(),
      pauses: [0; 3],
      arm: Arm::new(),
      rung: Vec::new(),
      jolt: None,
      pulse: 0,
      lock_struck: false,
      side: 1.0,
      lying: None,
      waited: 0,
      fright: 0,
      calls: false,
      shades: Vec::new(),
      forced: None,
      practice: None,
      spits: false,
      rng,
    }
  }

  /// Puts her where the record has her, after a load or a command. What flew
  /// is gone: a pass, her fireballs, the embers. The figures of the island
  /// stand there again if she has not come yet, else there are none.
  pub fn settle(&mut self, story: &DragonRecord, foe: Option<&Foe>) {
    let sky = Skyline::of(self.field, &story.towers);
    self.calm();
    self.act = Some(story.act);
    self.clock = story.clock;
    self.stages = story.towers.map(|tower| tower.stage);
    self.passes = 0;
    self.stood = 0;
    self.outside = 0;
    self.pulse = 1;
    // One arrow may strike while the lock breaks, however often it does.
    self.lock_struck = story.hearts < DragonRecord::HEARTS;
    self.waited = 0;
    self.breath = Breath::new(story.glasses_broken(), &mut self.rng);
    self.shades.clear();
    self.fright = 0;
    self.calls = match story.act {
      DragonAct::Unmet => true,
      DragonAct::Coming => story.clock < STARTLED,
      _ => false,
    };
    // The far side of the stage from where he stands.
    let away = match foe {
      Some(foe) => sky.angle(foe.feet) + std::f64::consts::PI,
      None => std::f64::consts::TAU * self.rng.next_f64(),
    };
    let circle = |height: (f64, f64), speed: f64| {
      let (at, way) = sky.on_ring(away, height, 1.0);
      Dragon::new(Course::new(at, way, speed))
    };
    let over_the_middle = |height: f64| {
      let middle = self.field.middle;
      Vec3::new(middle.x, sky.top() + height, middle.z)
    };
    self.her = match story.act {
      DragonAct::Unmet | DragonAct::Falling | DragonAct::Gone => None,
      DragonAct::Coming => {
        let mut road = Road::of(&coming(&sky));
        road.go_to(story.clock);
        road.course(0).map(|course| {
          let mut her = Dragon::new(course);
          her.road = road;
          her
        })
      }
      DragonAct::Circling => {
        self.ring = 1;
        Some(circle(RINGS[1], CRUISE))
      }
      DragonAct::LockBreaks => {
        let way = foe
          .and_then(|foe| level(foe.feet - self.field.middle))
          .unwrap_or(Vec3::new(0.0, 0.0, 1.0));
        Some(Dragon::new(Course::new(hanging_place(&sky), way, 0.1)))
      }
      DragonAct::Angry => {
        self.hunt = Hunt::Round;
        Some(circle(GATHERS, GATHERS_AT))
      }
      DragonAct::ByArrows => {
        let at = over_the_middle(AFTER_A_LOAD.1);
        let way = Vec3::new(1.0, 0.0, 0.0);
        Some(Dragon::new(Course::new(at, way, ADRIFT)))
      }
      DragonAct::ByHand => {
        let way = foe.and_then(|foe| level(foe.look));
        let way = way.unwrap_or(Vec3::new(0.0, 0.0, -1.0));
        let from = foe.map_or(self.field.middle, |foe| foe.feet);
        let up = Vec3::new(0.0, LIES, 0.0);
        let at = from + way * AFTER_A_LOAD.0 + up;
        Some(Dragon::new(Course::new(at, -way, 0.1)))
      }
    };
  }

  /// One tick, after the clocks of the record have moved: she moves, the
  /// blade is asked, then the arrows in the order of their share of the
  /// tick, then the hit, which falls away when blade or arrow struck. `foe`
  /// is `None` when there is nobody to fight: then every arrow that meets
  /// her rings. An arrow that is not named in the answer flies on.
  ///
  /// `arrows` are those that flew in this tick, each from where to where.
  /// The first tick of a fight that was not settled settles it.
  pub fn tick(
    &mut self,
    story: &DragonRecord,
    foe: Option<&Foe>,
    arrows: &[(EntityId, Vec3, Vec3)],
    land: &Land<'_>,
  ) -> (Vec<FightEvent>, Vec<(EntityId, ArrowFate)>) {
    let now = Now {
      story,
      foe,
      land,
      sky: Skyline::of(self.field, &story.towers),
    };
    let mut news = Vec::new();
    self.moves =
      self.act != Some(story.act) || self.clock != story.clock;
    self.clock = story.clock;
    self.count(foe);
    self.follow(&now);
    self.fly(&now, &mut news);
    self.hold(&now, &mut news);
    let fates = self.meet(&now, arrows, &mut news);
    self.burn(&now, &mut news);
    self.run_shades(&now, arrows, &mut news);
    (news, fates)
  }

  /// The rest of his arm from 0 to 1 while a pass is on its way, else
  /// `None`.
  pub fn arm_rest(&self) -> Option<f32> {
    self.passes_in().map(|_| self.arm.rest())
  }

  /// Whether her heart lies open to an arrow and to a blade.
  pub fn heart_open(&self) -> bool {
    match self.act {
      Some(DragonAct::LockBreaks) => {
        self.clock >= LOCK_OPENS && !self.lock_struck
      }
      Some(DragonAct::Circling | DragonAct::Angry) => {
        let Some(pass) = self.pass.filter(|pass| !pass.shut) else {
          return false;
        };
        let behind = self.gone();
        match self.hunt {
          Hunt::WayIn => self.left() + pass.line <= OPENS,
          Hunt::Line => true,
          Hunt::Climb => behind <= SHUTS,
          _ => false,
        }
      }
      _ => false,
    }
  }

  /// The ticks until she passes him, from her choice of a way in on. Until
  /// the line is fixed it is what she reckons with.
  pub fn passes_in(&self) -> Option<u32> {
    let pass = self.pass?;
    match self.hunt {
      Hunt::WayIn => Some(self.left() + pass.line),
      Hunt::Line => Some(self.left()),
      _ => None,
    }
  }

  /// Whether a beat of her heart begins in this tick, so that what is heard
  /// of it can go with what is seen.
  pub fn heart_beats(&self) -> bool {
    self.pulse == 0 && self.her.is_some()
  }

  /// She comes there in `ticks` ticks and lies down, the tip of her snout at
  /// `snout`, her head toward the place `toward`, which is his eye. Called
  /// at 44 of the end by hand, and at most once more. Her heart comes to lie
  /// a little lower than the tip. When he stands in her way she goes round
  /// him.
  pub fn lie_before(&mut self, snout: Vec3, toward: Vec3, ticks: u32) {
    let Some(her) = &self.her else {
      return;
    };
    let ahead = level(toward - snout).unwrap_or(her.ahead());
    let (long, over) = SNOUT;
    let heart = snout - ahead * long - Vec3::new(0.0, over, 0.0);
    let from = Course {
      speed: her.course.speed.max(0.05),
      ..her.course
    };
    let to = Course::new(heart, ahead, 0.05);
    let legs = round_him(from, to, toward, ticks.max(1));
    self.lying = Some((Road::of(&legs), ahead));
  }

  /// How she holds herself `partial` of the way through the last tick.
  pub fn pose(&self, partial: f64) -> Option<DragonPose> {
    self.her.as_ref().map(|her| her.pose(partial))
  }

  /// The figures of the island `partial` of the way through the last tick.
  pub fn shades(&self, partial: f64) -> Vec<ShadePose> {
    self.shades.iter().map(|shade| shade.pose(partial)).collect()
  }

  /// Her fireballs `partial` of the way through the last tick.
  pub fn balls(&self, partial: f64) -> Vec<BallPose> {
    self.balls.iter().map(|ball| ball.pose(partial)).collect()
  }

  /// Has her do `hunt` as soon as she can, for a command. `WayIn` and `Line`
  /// are a pass from where he looks, in any act in which she flies; without
  /// phase two nothing comes of it but the practice.
  pub fn force(&mut self, hunt: Hunt) {
    match hunt {
      Hunt::WayIn | Hunt::Line => self.practise(false),
      _ => self.forced = Some(hunt),
    }
  }

  /// A pass from where he looks, to practise the blow: at him, or four
  /// blocks beside him.
  pub fn practise(&mut self, aside: bool) {
    self.practice = Some(if aside { BESIDE } else { 0.0 });
  }

  /// One fireball at him, now, for a command.
  pub fn spit(&mut self) {
    self.spits = true;
  }

  /// The figures of the island stand there again and are startled a moment
  /// later, for a command.
  pub fn call_shades(&mut self) {
    self.calls = true;
    self.fright = 1;
  }

  /// Nothing of a pass and of her fire is left.
  fn calm(&mut self) {
    self.hunt = Hunt::Ring;
    self.pass = None;
    self.failed = (0, 0);
    self.gathers = false;
    self.volley = 0;
    self.balls.clear();
    self.embers.clear();
    self.jolt = None;
    self.lying = None;
    self.forced = None;
    self.practice = None;
    self.spits = false;
  }

  /// The ticks that she has flown of her road.
  fn gone(&self) -> u32 {
    self.her.as_ref().map_or(0, |her| her.road.gone())
  }

  /// The ticks that are left of it.
  fn left(&self) -> u32 {
    self.her.as_ref().map_or(0, |her| her.road.left())
  }

  /// What counts by ticks alone: how long he has been there, how long
  /// outside, his arm, and all that waits.
  fn count(&mut self, foe: Option<&Foe>) {
    self.stood = if foe.is_some() {
      self.stood.saturating_add(1)
    } else {
      0
    };
    self.outside = match foe {
      Some(foe) if foe.inside.is_none() => self.outside.saturating_add(1),
      _ => 0,
    };
    self.arm.tick(foe.is_some_and(|foe| foe.swings));
    for pause in &mut self.pauses {
      *pause = pause.saturating_sub(1);
    }
    for (_, ticks) in &mut self.rung {
      *ticks -= 1;
    }
    self.rung.retain(|(_, ticks)| *ticks > 0);
  }

  /// Her body follows from where she is, what she is about, and him.
  fn hold(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    let beats = self.beat(now);
    let open = self.heart_open();
    let act = now.story.act;
    let clock = now.story.clock;
    let eye = now.foe.map(|foe| foe.eye);
    let spits = if act == DragonAct::Circling {
      self.breath.open()
    } else {
      0.0
    };
    let turned = self.lying.as_ref().map(|(_, ahead)| *ahead);
    // On that way her head does not follow him. She goes round him, and it
    // would swing past his very eye (R701).
    let comes =
      self.lying.as_ref().is_some_and(|(road, _)| road.left() > 0);
    let hangs = self.hunt == Hunt::Volley && self.volley > 0;
    let aims = if hangs { self.volley_jaw() } else { 0.0 };
    let passes = self.pass.is_some();
    let place = hanging_place(&now.sky);
    let room = self.room(now);
    let Some(her) = &mut self.her else {
      return;
    };
    let to_him = eye.map(|eye| eye - her.at);
    let to_him = to_him.filter(|way| way.length() > 1.0);
    let near = (her.at - place).length() < HANGING;
    let (manner, toward, him, open) = match act {
      DragonAct::ByArrows if clock < HER_DEATH.0 => {
        (Manner::Dies(clock), None, None, true)
      }
      DragonAct::ByArrows => {
        let him = eye.filter(|_| clock < HER_DEATH.1);
        (Manner::Dies(clock), to_him, him, clock < HER_DEATH.2)
      }
      DragonAct::ByHand => {
        let toward = turned.or(to_him.filter(|_| clock >= TURNS_TO_HIM));
        let ahead = toward
          .filter(|_| comes)
          .map(|way| her.at + way * AHEAD_OF_HER);
        let sees = eye.filter(|_| clock >= DragonRecord::TO_HIM);
        let him = ahead.or(sees);
        (Manner::Yields(clock), toward, him, false)
      }
      DragonAct::LockBreaks if near => (Manner::Hangs, to_him, eye, open),
      _ if hangs => (Manner::Hangs, to_him, eye, false),
      _ => (Manner::Flies, None, eye.filter(|_| !passes), open),
    };
    let angry =
      matches!(act, DragonAct::LockBreaks | DragonAct::Angry);
    let soon = her.road.course(AHEAD).unwrap_or(her.course);
    let stance = Stance {
      manner,
      course: her.course,
      soon: soon.way,
      toward,
      him,
      open,
      angry,
      jaw: spits.max(aims),
      beats,
      room,
    };
    if her.hold(&stance) {
      news.push(FightEvent::Flap);
    }
  }

  /// How much room she has here and in the next moment. The ruin to which
  /// she flies does not count: she goes round it with the tip of one wing at
  /// its wall, and does not lift it.
  fn room(&self, now: &Now<'_>) -> Room {
    let Some(her) = &self.her else {
      return Room::OPEN;
    };
    let sky = match self.hunt {
      Hunt::ToRuin(tower) | Hunt::AtRuin(tower) => {
        now.sky.without(usize::from(tower))
      }
      _ => now.sky,
    };
    SOON
      .into_iter()
      .map(|later| her.road.course(later).unwrap_or(her.course))
      .map(|course| sky.room(course.at, course.way, now.land))
      .fold(Room::OPEN, Room::least)
  }

  /// Whether a beat of her heart begins in this tick.
  fn beat(&mut self, now: &Now<'_>) -> bool {
    let clock = now.story.clock;
    let moves = self.moves;
    let beats = match now.story.act {
      DragonAct::LockBreaks if clock < FIRST_BEAT => false,
      DragonAct::LockBreaks if clock == FIRST_BEAT && moves => true,
      DragonAct::LockBreaks | DragonAct::Angry => {
        let lost = usize::from(now.lost()).min(HEARTBEATS.len() - 1);
        self.pulse + 1 >= HEARTBEATS[lost]
      }
      DragonAct::ByArrows => moves && LAST_HEARTBEATS.0.contains(&clock),
      DragonAct::ByHand => moves && LAST_HEARTBEATS.1.contains(&clock),
      _ => false,
    };
    self.pulse = if beats {
      0
    } else {
      self.pulse.saturating_add(1)
    };
    beats
  }

  /// The figures of the island: they come to stand, are startled, run and
  /// leap.
  fn run_shades(
    &mut self,
    now: &Now<'_>,
    arrows: &[(EntityId, Vec3, Vec3)],
    news: &mut Vec<FightEvent>,
  ) {
    if self.calls {
      self.calls = false;
      let him = now.foe.map(|foe| foe.feet);
      self.shades =
        Shade::crowd(&self.field, him, now.land, &mut self.rng);
    }
    if now.story.act == DragonAct::Coming {
      self.fright = now.story.clock;
    } else if self.fright > 0 {
      self.fright += 1;
    }
    let her = self.her.as_ref().map(|her| her.at);
    let (fright, field) = (self.fright, &self.field);
    self.shades.retain_mut(|shade| {
      let struck = arrows
        .iter()
        .any(|(_, from, to)| shade.is_met_by(*from, *to));
      !struck
        && shade.tick(fright, field, (now.foe, her), now.land, news)
    });
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::f64::consts::FRAC_PI_2;

  use haiku_content::DamageType;
  use haiku_core::{Aabb, Tower};

  use super::*;
  use crate::dragon::disc::{stage, Disc};
  use crate::dragon::flight_leg::FlightLeg;
  use crate::dragon::man::{foe_at, Man};
  use crate::dragon::trial::Trial;
  use crate::dragon::ways::chase::pass_speed;
  use crate::dragon::ways::heading;

  /// An arrow, from where to where it flies in a tick.
  type Shot = (EntityId, Vec3, Vec3);

  /// She comes south at one who stands in the middle, `ticks` before she is
  /// there, when `lost` parts of her heart are gone. Her line goes by
  /// `aside` blocks east of him.
  fn on_line(ticks: u32, aside: f64, lost: u8) -> Trial {
    let mut trial = Trial::new(DragonAct::Angry, 645);
    trial.story.hearts = DragonRecord::HEARTS - lost;
    trial.fight.settle(&trial.story, None);
    let south = Vec3::new(0.0, 0.0, 1.0);
    let speed = pass_speed(lost);
    let over_him = stage().middle + Vec3::new(aside, 3.8, 0.0);
    let end = Course::new(over_him, south, speed);
    let from = Course {
      at: over_him - south * (speed * f64::from(ticks)),
      ..end
    };
    let up = Course::new(
      over_him + Vec3::new(0.0, 15.0, 38.0),
      Vec3::new(0.0, 0.55, 1.0),
      0.95 * speed,
    );
    let mut her = Dragon::new(from);
    her.road = Road::of(&[FlightLeg::in_ticks(from, end, ticks)]);
    let mut pass = Pass::new(FRAC_PI_2, ticks, 0.0);
    pass.climb = Some(FlightLeg::new(end, up, 1.03));
    trial.fight.her = Some(her);
    trial.fight.pass = Some(pass);
    trial.fight.hunt = Hunt::Line;
    trial
  }

  /// What happens in `ticks` ticks to one who stands in the middle, each
  /// with its tick, but for the beats of her wings. `deed` is what he does
  /// in a tick, and gives the arrows that fly in it.
  fn play(
    trial: &mut Trial,
    ticks: u32,
    deed: impl Fn(u32, &mut Foe) -> Vec<Shot>,
  ) -> Vec<(u32, FightEvent)> {
    let middle = stage().middle;
    let mut log = Vec::new();
    for tick in 1..=ticks {
      let mut foe = foe_at(middle, middle);
      let arrows = deed(tick, &mut foe);
      let (news, _) = trial.tick(Some(&foe), &arrows);
      for event in news {
        if event != FightEvent::Flap {
          log.push((tick, event));
        }
      }
    }
    log
  }

  /// An arrow that he shoots north, 3 blocks on from `south` blocks south of
  /// him, as high as her heart comes.
  fn arrow(id: u32, south: f64) -> Shot {
    let at = |z: f64| stage().middle + Vec3::new(0.0, 3.8, z);
    (EntityId(id), at(south), at(south - 3.0))
  }

  /// Whether he was struck straight, and in which tick.
  fn rammed(log: &[(u32, FightEvent)]) -> Option<u32> {
    log.iter().find_map(|(tick, event)| match event {
      FightEvent::Rammed { .. } => Some(*tick),
      _ => None,
    })
  }

  /// The points of all that hurt him.
  fn harm(log: &[(u32, FightEvent)]) -> f32 {
    log
      .iter()
      .map(|(_, event)| match event {
        FightEvent::Hurt { points, .. } => *points,
        _ => 0.0,
      })
      .sum()
  }

  #[test]
  fn r701_a_hit_at_3_09_is_straight_and_one_at_3_11_is_a_brush() {
    // Her heart passes 2.3 blocks over his breast. Before she had grown it
    // was half a block, and 1.6 blocks were the bound of a straight hit.
    let past = |gap: f64| {
      let aside = (gap * gap - 2.3_f64 * 2.3).sqrt();
      let mut trial = on_line(30, aside, 0);
      play(&mut trial, 60, |_, _| Vec::new())
    };
    let log = past(3.09);
    assert_eq!(rammed(&log), Some(30));
    assert_eq!(log.len(), 2, "{log:?}");
    assert_eq!(harm(&log), 0.0);
    for gap in [3.11, 7.19] {
      let log = past(gap);
      assert_eq!(rammed(&log), None);
      assert_eq!(harm(&log), 4.0);
      let (tick, FightEvent::Throw(throw)) = log[1] else {
        panic!("{log:?}");
      };
      assert_eq!(tick, 31, "when he lies behind her heart");
      assert!((throw - Vec3::new(0.0, 1.1, 2.4)).length() < 1e-9);
      // A shield that he holds north, where she comes from, is before it.
      let (_, FightEvent::Hurt { from, .. }) = log[0] else {
        panic!("{log:?}");
      };
      assert!((stage().middle.z - from.z - 5.0).abs() < 0.4, "{from:?}");
    }
    for (gap, felt) in [(7.21, 1), (11.3, 1), (11.6, 0)] {
      let log = past(gap);
      assert_eq!((log.len(), harm(&log)), (felt, 0.0), "{gap}: {log:?}");
    }
  }

  #[test]
  fn r645_a_tie_is_his() {
    // Heart and arrow meet right before him, in the very tick in which she
    // would strike him.
    let mut trial = on_line(30, 0.0, 0);
    assert_eq!(rammed(&play(&mut trial, 60, |_, _| Vec::new())), Some(29));
    let shoot = |tick: u32, _: &mut Foe| {
      if tick == 29 {
        vec![arrow(7, -0.5)]
      } else {
        Vec::new()
      }
    };
    let mut trial = on_line(30, 0.0, 0);
    let log = play(&mut trial, 60, shoot);
    assert!(matches!(
      log[0],
      (29, FightEvent::HeartStruck { by_hand: false, .. })
    ));
    assert_eq!((rammed(&log), harm(&log)), (None, 0.0));
    assert_eq!(trial.story.hearts, 5);
    // The sixth one ends it.
    let mut trial = on_line(30, 0.0, 5);
    let log = play(&mut trial, 40, shoot);
    assert_eq!((rammed(&log), harm(&log)), (None, 0.0));
    assert_eq!(trial.story.act, DragonAct::ByArrows);
  }

  #[test]
  fn r645_one_arrow_counts_in_a_pass_and_an_early_one_has_her_swerve() {
    // The second is nearer to her, so it is the one that strikes.
    let mut trial = on_line(30, 0.0, 0);
    let log = play(&mut trial, 50, |tick, _| {
      if tick == 20 {
        vec![arrow(7, -12.0), arrow(8, -12.5)]
      } else {
        Vec::new()
      }
    });
    assert!(matches!(log[0], (20, FightEvent::HeartStruck { .. })));
    assert!(matches!(log[1], (20, FightEvent::Rings(_))));
    assert_eq!(log.len(), 2, "she is gone: {log:?}");
    assert_eq!(trial.story.hearts, 5);
    assert_eq!(trial.fight.passes, 1, "it counts as a pass");
    assert!(trial.fight.gathers, "and she gathers for the next");
    // Four ticks before she is there it is too late.
    let mut trial = on_line(30, 0.0, 0);
    let log = play(&mut trial, 60, |tick, _| match tick {
      26 => vec![arrow(7, -3.5)],
      27 => vec![arrow(8, -2.0)],
      _ => Vec::new(),
    });
    assert!(matches!(log[0], (26, FightEvent::HeartStruck { .. })));
    assert!(matches!(log[1], (27, FightEvent::Rings(_))));
    assert_eq!(rammed(&log), Some(29));
    assert_eq!(trial.story.hearts, 5);
  }

  #[test]
  fn r645_an_arrow_of_a_dead_man_rings_and_falls_down() {
    let mut trial = on_line(30, 0.0, 0);
    for tick in 1..=30 {
      let arrows = [arrow(7, -12.0)];
      let flies = tick == 20;
      let (news, fates) =
        trial.tick(None, if flies { &arrows } else { &[] });
      let struck = news
        .iter()
        .any(|event| matches!(event, FightEvent::HeartStruck { .. }));
      assert!(!struck);
      if flies {
        let [(id, ArrowFate::Rings { velocity, .. })] = fates[..] else {
          panic!("{fates:?}");
        };
        assert_eq!(id, EntityId(7));
        // It flew north and comes back a little.
        assert!((velocity - Vec3::new(0.0, 0.0, 0.45)).length() < 1e-9);
      }
    }
    assert_eq!(trial.story.hearts, 6);
  }

  #[test]
  fn r645_a_rested_arm_ends_it_and_a_tired_one_rings() {
    let strikes = |ticks: &'static [u32], block: Option<f64>| {
      let mut trial = on_line(30, 0.0, 0);
      let log = play(&mut trial, 60, |tick, foe| {
        foe.swings = ticks.contains(&tick);
        foe.blocked_at = block;
        Vec::new()
      });
      (log, trial)
    };
    for tick in [&[26], &[27], &[28]] {
      let (log, trial) = strikes(tick, None);
      let (_, struck) = log[0];
      assert!(matches!(
        struck,
        FightEvent::HeartStruck { by_hand: true, .. }
      ));
      // He is thrown to the side on which he stands, and a little back.
      let (_, FightEvent::Throw(throw)) = log[1] else {
        panic!("{log:?}");
      };
      assert!(throw.x > 2.5 && throw.y == 1.0, "{throw:?}");
      assert!(throw.z < -0.44 && throw.z > -0.46, "{throw:?}");
      assert_eq!((rammed(&log), harm(&log)), (None, 0.0));
      assert_eq!(trial.story.act, DragonAct::ByHand);
    }
    // Too early, and through a wall.
    assert_eq!(rammed(&strikes(&[25], None).0), Some(29));
    assert_eq!(rammed(&strikes(&[27], Some(1.0)).0), Some(29));
    // Eight ticks after another swing: it rings, and he is only brushed.
    let (log, trial) = strikes(&[19, 27], None);
    assert!(matches!(log[0], (27, FightEvent::TiredArm(_))));
    assert_eq!((rammed(&log), harm(&log)), (None, 4.0));
    assert_eq!(trial.story.act, DragonAct::Angry);
    // Who hammers never strikes.
    let mut trial = on_line(30, 0.0, 0);
    let log = play(&mut trial, 60, |_, foe| {
      foe.swings = true;
      Vec::new()
    });
    assert_eq!((rammed(&log), harm(&log)), (None, 4.0));
    assert_eq!(trial.story.hearts, 6);
  }

  #[test]
  fn r645_her_heart_flinches_from_a_blade_that_misses() {
    let mut trial = on_line(30, 6.0, 0);
    let log = play(&mut trial, 29, |tick, foe| {
      foe.swings = tick == 28;
      Vec::new()
    });
    assert!(log.is_empty(), "{log:?}");
    let pose = trial.fight.pose(1.0).expect("she is there");
    assert!(pose.beat < 0.0, "{}", pose.beat);
  }

  #[test]
  fn r645_in_phase_one_an_arrow_changes_nothing_but_itself() {
    let mut trial = Trial::new(DragonAct::Circling, 645);
    let feet = stage().middle + Vec3::new(0.0, 0.0, 40.0);
    let foe = foe_at(feet, feet);
    trial.fight.settle(&trial.story, Some(&foe));
    let before = trial.story.clone();
    let mut same = 0;
    for tick in 0..400 {
      let her = trial.fight.her.as_ref().expect("she circles");
      let at = her.at + her.course.way * 0.5;
      let six = Vec3::new(0.0, 6.0, 0.0);
      let known = EntityId(9_999);
      let arrows =
        [(EntityId(tick), at - six, at + six), (known, at - six, at + six)];
      let (news, fates) = trial.tick(Some(&foe), &arrows);
      assert!(!news
        .iter()
        .any(|event| matches!(event, FightEvent::HeartStruck { .. })));
      let rings = |id: EntityId| {
        fates.iter().any(|(known, fate)| {
          *known == id && matches!(fate, ArrowFate::Rings { .. })
        })
      };
      assert!(rings(EntityId(tick)), "one goes through her");
      same += u32::from(rings(known));
    }
    // One that has rung is let alone while it falls.
    assert_eq!(same, 10);
    assert_eq!(trial.story, before);
  }

  /// One who breaks the glass of one tower after the other, steps out 60
  /// ticks later and runs to the next. Gives for each tower the balls that
  /// she spat before the blast.
  fn from_tower_to_tower(seed: u64) -> Vec<usize> {
    let mut trial = Trial::new(DragonAct::Circling, seed);
    let field = stage();
    let order = [3, 0, 1, 2];
    let mut balls = Vec::new();
    for (n, tower) in order.into_iter().enumerate() {
      let pit = field.towers[tower].pit;
      let crown = Vec3::new(pit.x, 315.0, pit.z);
      let within = Foe {
        inside: Some(tower),
        ..foe_at(crown, crown)
      };
      for _ in 0..200 {
        let (news, _) = trial.tick(Some(&within), &[]);
        assert!(!news.contains(&FightEvent::Shoots), "he has peace");
      }
      assert!(trial.story.break_glass(tower));
      let next = field.towers[order[(n + 1) % 4]].pit;
      let way = (next - pit).normalized();
      let door = Vec3::new(pit.x, 200.0, pit.z) + way * 17.0;
      let mut before = crown;
      let (mut shots, mut blows) = (0, Vec::new());
      for tick in 1..1_000_u32 {
        let foe = if tick < 60 {
          within
        } else {
          let far = 0.28 * f64::from(tick - 60);
          let feet = door + way * far.min(94.0);
          let foe = foe_at(before, feet);
          before = feet;
          foe
        };
        let (news, _) = trial.tick(Some(&foe), &[]);
        let her = trial.fight.her.as_ref().expect("she circles");
        if tick < Tower::BLAST {
          let far = (her.at - pit).length();
          assert!(far >= 36.0, "{far} from the crystal at {tick}");
        }
        if tick >= 60 {
          assert!((her.at - foe.eye).length() >= 30.0, "too near to him");
        }
        for event in news {
          match event {
            FightEvent::Shoots if tick < Tower::BLAST => shots += 1,
            FightEvent::Blow { side, .. } => blows.push((tick, side)),
            _ => {}
          }
        }
        if trial.story.towers[tower] == Tower::DOWN {
          break;
        }
      }
      assert_eq!(blows.len(), 6, "{blows:?}");
      let first = Tower::BLAST + 60;
      assert!((first..=first + 140).contains(&blows[0].0), "{blows:?}");
      for pair in blows.windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, 30, "{blows:?}");
      }
      balls.push(shots);
    }
    assert_eq!(trial.story.act, DragonAct::Circling);
    balls
  }

  #[test]
  fn r645_the_leap_from_a_tower_is_contested() {
    // From 120 ticks after the glass, when she has stopped sparing him, to
    // 200, when she falls silent, there is room for two salvoes at most: of
    // 3, 4, 5 and 5 balls. Where a tower stands between him and her for so
    // long there is none, so it is counted over six stories (R722: twice as
    // often as before, and two balls more).
    let mut all = 0;
    for seed in 645..651 {
      let balls = from_tower_to_tower(seed);
      let most = balls.iter().zip([6, 8, 10, 10]).all(|(a, b)| *a <= b);
      assert!(most, "seed {seed}: {balls:?}");
      all += balls.iter().sum::<usize>();
    }
    assert!(all >= 40, "{all} of 204");
  }

  #[test]
  fn r645_she_flies_at_men_who_stand_walk_run_and_turn() {
    let kinds =
      [(0.0, false), (0.216, false), (0.28, false), (0.28, true)];
    let disc = Disc::of(&[Tower::DOWN; 4]);
    for (speed, turns) in kinds {
      for lost in [0, 3, 5] {
        let mut roars = 0;
        for seed in 0..6 {
          let mut trial = Trial::new(DragonAct::Angry, seed);
          trial.story.hearts = 6 - lost;
          let mut man = disc
            .with(|land| Man::new(seed + 100, speed, turns, land));
          trial.fight.settle(&trial.story, Some(&man.foe()));
          let mut way: Option<Vec3> = None;
          for _ in 0..2_000 {
            disc.with(|land| man.step(land));
            let (news, _) = trial.tick(Some(&man.foe()), &[]);
            let sky =
              Skyline::of(trial.fight.field, &trial.story.towers);
            let her = trial.fight.her.as_ref().expect("she is there");
            if news.contains(&FightEvent::Roar) {
              roars += 1;
              let ticks = her.road.left();
              assert!((32..=50).contains(&ticks), "{ticks} ticks");
            }
            let hunt = trial.fight.hunt;
            let passes =
              matches!(hunt, Hunt::WayIn | Hunt::Line | Hunt::Climb);
            if !passes {
              way = None;
              continue;
            }
            let now = her.course.way;
            if let Some(way) = way {
              let turn = now.dot(way).min(1.0).acos().to_degrees();
              assert!(turn <= 6.01, "{turn} degrees");
            }
            way = Some(now);
            assert!(sky.wall(her.at) >= 7.9, "too near to a ruin");
            assert!(her.at.y - sky.top() >= 4.2, "too low");
            if hunt == Hunt::Line && her.road.gone() > 0 {
              let part = her.course.speed / pass_speed(lost);
              assert!((0.95..=1.06).contains(&part), "{part}");
            }
          }
        }
        assert!(roars >= 24, "{speed} {turns} {lost}: {roars} passes");
      }
    }
  }

  #[test]
  fn r645_he_who_hides_gets_three_fireballs_from_above() {
    // Two blocks beside a ruin no line comes at him, nor at one who has dug
    // himself in 35 layers deep. She has waited for a round when she looks
    // for a way, and goes round four times, 74 ticks each, before she says
    // that he hides. In her first passes three rounds go before these, in
    // which she looks for a way from where he looks.
    let beside = Vec3::new(78.0, 0.0, -61.1);
    let below = Vec3::new(0.5, -35.0, 0.5);
    for (hides, passes, waits) in
      [(beside, 2, 365), (beside, 0, 585), (below, 2, 365)]
    {
      let mut trial = Trial::new(DragonAct::Angry, 645);
      let feet = stage().middle + hides;
      let foe = foe_at(feet, feet);
      trial.fight.settle(&trial.story, Some(&foe));
      trial.fight.passes = passes;
      let ground = Vec3::new(feet.x, 200.0, feet.z);
      let mut news = Vec::new();
      for tick in 1..=waits + 200 {
        news.extend(trial.tick(Some(&foe), &[]).0);
        let growls = news.contains(&FightEvent::Growl);
        assert!(!growls || tick > waits, "at {tick}: too early");
        if growls && trial.fight.volley == 1 {
          let her = trial.fight.her.as_ref().expect("she is there");
          let off = her.at - ground;
          assert!(off.horizontal_length() < 6.0, "{off:?}");
          assert!((34.0..41.0).contains(&off.y), "{off:?}");
        }
      }
      let count = |is: fn(&FightEvent) -> bool| {
        news.iter().filter(|event| is(event)).count()
      };
      assert_eq!(count(|event| *event == FightEvent::Growl), 1);
      assert_eq!(count(|event| *event == FightEvent::Shoots), 3);
      let breaks = |event: &FightEvent| {
        matches!(event, FightEvent::Burst { breaks: true, .. })
      };
      assert_eq!(count(breaks), 3);
      assert_eq!(count(|event| *event == FightEvent::Roar), 0);
    }
  }

  #[test]
  fn r645_a_wall_put_up_after_the_roar_has_her_break_off() {
    // A third of her way has gone when it stands there, two blocks before
    // him. Over one of a single block she comes as if there were none.
    let middle = stage().middle;
    for (high, stops) in [(3.0, true), (1.0, false)] {
      let mut trial = on_line(30, 0.0, 0);
      assert!(play(&mut trial, 10, |_, _| Vec::new()).is_empty());
      trial.wall = Some(Aabb::new(
        middle + Vec3::new(-0.5, 0.0, -3.0),
        middle + Vec3::new(0.5, high, -2.0),
      ));
      let log = play(&mut trial, 1, |_, _| Vec::new());
      assert!(log.is_empty(), "{log:?}");
      assert_eq!(trial.fight.hunt == Hunt::Climb, stops, "{high} high");
      assert_eq!(trial.fight.pass.is_none(), stops);
      assert_eq!(trial.fight.failed, (0, u32::from(stops)));
      let log = play(&mut trial, 40, |_, _| Vec::new());
      if stops {
        assert!(log.is_empty(), "she does him nothing: {log:?}");
      } else {
        assert_eq!(rammed(&log), Some(18));
      }
      assert_eq!(trial.story.hearts, 6);
    }
  }

  #[test]
  fn r645_while_the_lock_breaks_one_arrow_may_strike() {
    let mut trial = Trial::new(DragonAct::Circling, 645);
    trial.story.towers = [Tower::DOWN; 4];
    let feet = stage().middle + Vec3::new(0.0, 0.0, 40.0);
    let foe = foe_at(feet, feet);
    trial.fight.settle(&trial.story, Some(&foe));
    let place = stage().middle + Vec3::new(0.0, 31.0, 0.0);
    for clock in 0..DragonRecord::LOCK {
      // From before her, who looks at him, through her heart.
      let her = trial.fight.her.as_ref().expect("she is there");
      let to_him = (foe.eye - her.at).normalized();
      let from = her.at + to_him * 5.0;
      let shot = (EntityId(clock), from, from - to_him * 4.0);
      let arrows = [shot];
      let flies = [35, 70, 75].contains(&clock);
      trial.tick(Some(&foe), if flies { &arrows } else { &[] });
      assert_eq!(trial.story.act, DragonAct::LockBreaks);
      assert_eq!(trial.story.clock, clock);
      let hearts = if clock < 70 { 6 } else { 5 };
      assert_eq!(trial.story.hearts, hearts, "at {clock}");
      let open = (LOCK_OPENS..70).contains(&clock);
      assert_eq!(trial.fight.heart_open(), open, "at {clock}");
      if clock > 66 {
        let her = trial.fight.her.as_ref().expect("she is there");
        assert!((her.at - place).length() < 2.0, "she hangs there");
      }
    }
    trial.tick(Some(&foe), &[]);
    assert_eq!(trial.story.act, DragonAct::Angry);
    assert!(!trial.fight.heart_open());
  }

  #[test]
  fn r645_an_arrow_spent_on_the_lock_is_spent_after_a_load() {
    let feet = stage().middle + Vec3::new(0.0, 0.0, 40.0);
    let foe = foe_at(feet, feet);
    for (hearts, opens) in [(6, true), (5, false)] {
      // He has left and come back: the act begins anew, the hearts stay.
      let mut trial = Trial::new(DragonAct::LockBreaks, 645);
      trial.story.hearts = hearts;
      trial.story.clock = 0;
      trial.fight.settle(&trial.story, Some(&foe));
      for clock in 1..DragonRecord::LOCK {
        trial.tick(Some(&foe), &[]);
        assert_eq!(trial.story.clock, clock);
        let open = opens && clock >= LOCK_OPENS;
        assert_eq!(trial.fight.heart_open(), open, "{hearts}, {clock}");
      }
    }
    // The second arrow rings, and nobody is told of a hit.
    let mut trial = Trial::new(DragonAct::LockBreaks, 645);
    trial.story.hearts = 5;
    trial.story.clock = 45;
    trial.fight.settle(&trial.story, Some(&foe));
    let her = trial.fight.her.as_ref().expect("she hangs there");
    let to_him = (foe.eye - her.at).normalized();
    let from = her.at + to_him * 5.0;
    let shot = (EntityId(7), from, from - to_him * 4.0);
    let (news, fates) = trial.tick(Some(&foe), &[shot]);
    let struck =
      |event: &FightEvent| matches!(event, FightEvent::HeartStruck { .. });
    assert!(!news.iter().any(struck), "{news:?}");
    assert!(matches!(fates[..], [(_, ArrowFate::Rings { .. })]));
    assert_eq!(trial.story.hearts, 5);
  }

  #[test]
  fn r701_by_arrows_she_hangs_81_layers_up_and_falls_on_her_head() {
    // From the arrow that ends it, and taken up again after a load.
    for load in [false, true] {
      let mut trial = if load {
        let mut trial = Trial::new(DragonAct::ByArrows, 3);
        trial.fight.settle(&trial.story, None);
        trial
      } else {
        let mut trial = on_line(30, 0.0, 5);
        play(&mut trial, 29, |tick, _| {
          if tick == 29 {
            vec![arrow(7, -0.5)]
          } else {
            Vec::new()
          }
        });
        trial
      };
      let top = stage().middle.y - 1.0;
      let mut highest = 0.0_f64;
      for clock in 1..DragonRecord::BY_ARROWS {
        let feet = stage().middle + Vec3::new(20.0, 0.0, 20.0);
        trial.tick(Some(&foe_at(feet, feet)), &[]);
        assert_eq!(trial.story.act, DragonAct::ByArrows);
        assert_eq!(trial.story.clock, clock);
        let her = trial.fight.her.as_ref().expect("she dies slowly");
        let step = (her.at - her.before).length();
        assert!(clock == 1 || step < 3.5, "{step} blocks at {clock}");
        let height = her.at.y - top;
        highest = highest.max(height);
        if (HER_DEATH.0..HER_DEATH.2).contains(&clock) {
          let off = her.at - stage().middle;
          assert!(off.horizontal_length() < 1e-6 && height > 79.0);
        }
        if clock == DragonRecord::BY_ARROWS - 1 {
          // Her heart is as high over the ground as her neck is long: the
          // tip of her snout is on it.
          assert!(height < 29.5, "{height} layers up at the last");
          let snout = her.frame.snout().y - stage().middle.y;
          assert!(snout.abs() < 2.0, "{snout} blocks over the ground");
        }
      }
      assert!((80.9..81.01).contains(&highest), "{highest}");
      trial.tick(None, &[]);
      assert_eq!(trial.story.act, DragonAct::Falling);
      assert!(trial.fight.pose(1.0).is_none());
    }
  }

  /// The way of one who is thrown with `throw`: his feet after each tick, by
  /// the weight and the drag of the End (R626).
  fn thrown(from: Vec3, throw: Vec3, ticks: u32) -> Vec<Vec3> {
    let mut speed = throw;
    let mut feet = from;
    (0..ticks)
      .map(|_| {
        feet = feet + speed;
        let mut slows = 0.91;
        if feet.y <= from.y {
          feet.y = from.y;
          slows = 0.5;
        }
        let fall = (speed.y - 0.064) * 0.98;
        speed = Vec3::new(speed.x * slows, fall, speed.z * slows);
        feet
      })
      .collect()
  }

  #[test]
  fn r645_by_hand_she_goes_over_him_and_comes_to_him_once() {
    let middle = stage().middle;
    let mut trial = on_line(30, 0.0, 0);
    let log = play(&mut trial, 28, |tick, foe| {
      foe.swings = tick == 28;
      Vec::new()
    });
    let Some((28, FightEvent::Throw(throw))) = log.last().copied() else {
      panic!("{log:?}");
    };
    let flight = thrown(middle, throw, 44);
    let mut before = middle;
    for (tick, feet) in (1..).zip(flight) {
      let foe = foe_at(before, feet);
      before = feet;
      trial.tick(Some(&foe), &[]);
      assert_eq!(trial.story.act, DragonAct::ByHand);
      assert_eq!(trial.story.clock, tick);
      let her = trial.fight.her.as_ref().expect("she lies there");
      if tick >= 5 {
        for (at, reach) in her.frame.balls() {
          let far = (at - foe.eye).length() - reach;
          assert!(far >= 5.0, "{far} blocks from his eye at {tick}");
        }
      }
    }
    // 45 blocks lie between them, and she has turned to him.
    let foe = foe_at(before, before);
    let her = trial.fight.her.as_ref().expect("she lies there");
    let to_him = foe.eye - her.at;
    assert!(to_him.length() > 42.0, "{} blocks", to_him.length());
    assert!(her.ahead().dot(to_him.normalized()) > 0.95);
    // Before his eyes, in 26 ticks, with her belly on the ground.
    let (_, over) = DragonFight::SNOUT;
    let tip = Vec3::new(0.0, DragonFight::LIES + over - 1.62, 0.0);
    let snout = foe.eye + foe.look * 2.6 + tip;
    trial.fight.lie_before(snout, foe.eye, 26);
    for _ in 0..26 {
      trial.tick(Some(&foe), &[]);
    }
    let her = trial.fight.her.as_ref().expect("she lies there");
    let lies = her.at;
    // Her head sinks toward him by no more than 3 degrees.
    let off = her.frame.snout() - snout;
    assert!(off.horizontal_length() < 0.4, "{off:?}");
    assert!((-1.0..0.2).contains(&off.y), "{off:?}");
    assert!(her.ahead().dot(foe.look) < -0.999, "her face to his");
    // He spins and steps aside: she lies still, and her head follows him.
    trial.sees_her = false;
    let mut growls = 0;
    for tick in 0..160 {
      let aside = before + Vec3::new(6.0, 0.0, 0.0);
      let mut foe = foe_at(aside, aside);
      foe.look = heading(f64::from(tick) * 0.3);
      let (news, _) = trial.tick(Some(&foe), &[]);
      growls += news.iter().filter(|e| **e == FightEvent::Growl).count();
      let her = trial.fight.her.as_ref().expect("she lies there");
      assert_eq!(her.at, lies);
    }
    assert_eq!(trial.story.clock, DragonRecord::WAITS_AT, "it waits");
    assert_eq!(growls, 1);
    let pose = trial.fight.pose(1.0).expect("she lies there");
    let lie = DragonPose::LIE.neck[2].yaw;
    let turned = (pose.neck[2].yaw - lie).to_degrees() * 6.0;
    assert!(turned.abs() > 15.0, "her neck has turned by {turned}");
    // He looks, and she smiles.
    trial.sees_her = true;
    for _ in 0..60 {
      trial.tick(Some(&foe), &[]);
    }
    let pose = trial.fight.pose(1.0).expect("she lies there");
    assert_eq!((pose.face.lids, pose.face.corners), (1.0, 1.0));
    trial.tick(Some(&foe), &[]);
    assert_eq!(trial.story.act, DragonAct::Falling);
    assert!(trial.fight.pose(1.0).is_none());
  }

  #[test]
  fn r701_her_head_does_not_swing_past_his_eye_as_she_goes_round_him() {
    // She lies before him, and he turns his back: she drags herself round
    // him to the other side.
    let mut trial = Trial::new(DragonAct::ByHand, 645);
    trial.story.clock = DragonRecord::WAITS_AT;
    trial.sees_her = false;
    let feet = stage().middle;
    let foe = foe_at(feet, feet);
    trial.fight.settle(&trial.story, Some(&foe));
    let (_, over) = DragonFight::SNOUT;
    let tip = Vec3::new(0.0, DragonFight::LIES + over - 1.62, 0.0);
    for (way, ticks) in [(1.0, 26), (-1.0, 40)] {
      let snout = foe.eye + foe.look * (2.6 * way) + tip;
      trial.fight.lie_before(snout, foe.eye, ticks);
      for tick in 0..ticks + 20 {
        trial.tick(Some(&foe), &[]);
        let her = trial.fight.her.as_ref().expect("she lies there");
        for (at, reach) in her.frame.balls() {
          let far = (at - foe.eye).length() - reach;
          assert!(far >= 1.5, "{far} blocks from his eye at {tick}");
        }
      }
      // Her head is sunk, so the tip of her snout is a little behind it.
      let her = trial.fight.her.as_ref().expect("she lies there");
      let off = her.frame.snout() - snout;
      assert!(off.horizontal_length() < 1.0, "{off:?}");
    }
  }

  #[test]
  fn r645_a_fight_that_is_settled_anew_goes_on_from_its_record() {
    let feet = stage().middle + Vec3::new(20.0, 0.0, 50.0);
    let foe = foe_at(feet, feet);
    for act in DragonAct::ALL {
      for clock in [0, 1, 44, 60, 75, 200] {
        let mut trial = Trial::new(act, 645);
        let clocked = match act {
          DragonAct::Unmet
          | DragonAct::Circling
          | DragonAct::Angry
          | DragonAct::Gone => 0,
          DragonAct::LockBreaks => clock.min(79),
          _ => clock,
        };
        trial.story.clock = clocked;
        trial.story.hearts = 4;
        for who in [Some(&foe), None] {
          let mut trial = trial.clone();
          trial.fight.settle(&trial.story, who);
          let there = !matches!(
            act,
            DragonAct::Unmet | DragonAct::Falling | DragonAct::Gone
          );
          assert_eq!(trial.fight.pose(0.5).is_some(), there, "{act:?}");
          for _ in 0..200 {
            let (news, _) = trial.tick(who, &[]);
            assert!(!news.iter().any(|event| matches!(
              event,
              FightEvent::HeartStruck { .. } | FightEvent::Blow { .. }
            )));
          }
          assert_eq!(trial.story.hearts, 4);
        }
      }
    }
  }

  #[test]
  fn r645_a_fight_that_was_not_settled_begins_where_the_record_is() {
    let mut trial = Trial::new(DragonAct::Angry, 1);
    let feet = stage().middle;
    trial.tick(Some(&foe_at(feet, feet)), &[]);
    let pose = trial.fight.pose(1.0).expect("she is there");
    let far = (pose.heart - feet).horizontal_length();
    assert!((104.0..112.0).contains(&far), "{far}: where she gathers");
  }

  #[test]
  fn r645_they_stand_until_she_comes_and_are_gone_after_a_load() {
    let arrival = stage().middle + Vec3::new(0.5, 8.0, 118.5);
    let foe = foe_at(arrival, arrival);
    let mut trial = Trial::new(DragonAct::Unmet, 645);
    trial.fight.settle(&trial.story, Some(&foe));
    let mut leaps = 0;
    for _ in 0..=DragonRecord::COMES {
      let (news, _) = trial.tick(Some(&foe), &[]);
      if trial.story.clock == 1 {
        assert_eq!(trial.fight.shades(1.0).len(), 24);
      }
      let leap = |event: &&FightEvent| {
        matches!(event, FightEvent::ShadeLeaps(_))
      };
      leaps += news.iter().filter(leap).count();
    }
    assert_eq!(trial.story.act, DragonAct::Circling);
    assert!(leaps >= 14, "{leaps} have leapt");
    for (act, clock) in [(DragonAct::Coming, 100), (DragonAct::Angry, 0)] {
      let mut trial = Trial::new(act, 645);
      trial.story.clock = clock;
      trial.fight.settle(&trial.story, Some(&foe));
      trial.tick(Some(&foe), &[]);
      assert!(trial.fight.shades(1.0).is_empty(), "{act:?}");
    }
  }

  #[test]
  fn r645_who_stands_at_a_ruin_is_struck_with_it() {
    let mut trial = Trial::new(DragonAct::Circling, 645);
    trial.story.towers[3].stage = TowerStage::Torn;
    let pit = stage().towers[3].pit;
    let feet = Vec3::new(pit.x + 14.0, 200.0, pit.z);
    let foe = foe_at(feet, feet);
    trial.fight.settle(&trial.story, Some(&foe));
    let (mut blows, mut stones) = (0, 0);
    let mut last = 0;
    for tick in 0..800 {
      let (news, _) = trial.tick(Some(&foe), &[]);
      for (n, event) in news.iter().enumerate() {
        let FightEvent::Hurt { points, kind, from } = event else {
          continue;
        };
        match kind {
          DamageType::MobAttack => {
            assert_eq!(*points, 8.0);
            assert!(matches!(
              news[n + 1],
              FightEvent::Throw(throw) if throw.x > 1.3 && throw.y == 0.6
            ));
            blows += 1;
          }
          DamageType::FallingBlock => {
            assert!(*points == 3.0 && from.y > 210.0);
            assert!(stones == 0 || tick - last >= 20);
            last = tick;
            stones += 1;
          }
          _ => {}
        }
      }
    }
    assert_eq!(trial.story.towers[3], Tower::DOWN);
    // One or two of the six fall beside him.
    assert!((1..=2).contains(&blows), "{blows} blows");
    assert!((4..=9).contains(&stones), "{stones} stones");
  }

  #[test]
  fn r645_who_flies_at_her_is_blown_away_unhurt() {
    let mut trial = Trial::new(DragonAct::Circling, 645);
    trial.fight.settle(&trial.story, None);
    let mut throws = 0;
    for _ in 0..80 {
      let her = trial.fight.her.as_ref().expect("she circles");
      let feet = her.at + her.course.way * 20.0;
      let out = her.course.way;
      let foe = foe_at(feet, feet);
      let (news, _) = trial.tick(Some(&foe), &[]);
      for event in news {
        match event {
          FightEvent::Throw(throw) => {
            throws += 1;
            assert!(throw.dot(out) > 1.2 && throw.y == 0.6, "{throw:?}");
          }
          FightEvent::Hurt { .. } => panic!("the wind hurts nobody"),
          _ => {}
        }
      }
    }
    assert_eq!(throws, 2, "once in 40 ticks");
  }

  #[test]
  fn r645_a_glass_that_breaks_throws_her_out_of_her_circle() {
    let mut trial = Trial::new(DragonAct::Circling, 645);
    let feet = stage().middle + Vec3::new(0.0, 0.0, 40.0);
    let foe = foe_at(feet, feet);
    trial.fight.settle(&trial.story, Some(&foe));
    for _ in 0..100 {
      trial.tick(Some(&foe), &[]);
    }
    assert!(trial.story.break_glass(0));
    let mut most = 0.0_f64;
    for _ in 0..60 {
      trial.tick(Some(&foe), &[]);
      let her = trial.fight.her.as_ref().expect("she circles");
      most = most.max((her.at - her.course.at).length());
      let step = (her.at - her.before).length();
      assert!(step < 4.4, "she does not leap: {step}");
    }
    // Nine blocks, two of three of them upward.
    assert!((8.8..9.001).contains(&most), "{most} blocks");
    let her = trial.fight.her.as_ref().expect("she circles");
    assert_eq!(her.at, her.course.at);
  }

  #[test]
  fn r645_one_may_practise_a_pass_in_phase_one() {
    for aside in [false, true] {
      let mut trial = Trial::new(DragonAct::Circling, 645);
      let feet = stage().middle;
      // In a peaceful game, so that nothing of her fire is counted here.
      let foe = Foe {
        peaceful: true,
        ..foe_at(feet, feet)
      };
      trial.fight.settle(&trial.story, Some(&foe));
      trial.fight.practise(aside);
      let mut log = Vec::new();
      for tick in 0..1_200 {
        let (news, _) = trial.tick(Some(&foe), &[]);
        log.extend(news.into_iter().map(|event| (tick, event)));
        if rammed(&log).is_some() || harm(&log) > 0.0 {
          break;
        }
      }
      // Beside him she only brushes him.
      assert_eq!(rammed(&log).is_some(), !aside, "{log:?}");
      for _ in 0..200 {
        trial.tick(Some(&foe), &[]);
      }
      assert_eq!(trial.fight.hunt, Hunt::Ring);
      assert_eq!(trial.story.act, DragonAct::Circling);
    }
  }

  #[test]
  fn r645_in_a_peaceful_game_she_does_not_spit() {
    let mut trial = Trial::new(DragonAct::Circling, 645);
    let feet = stage().middle + Vec3::new(0.0, 0.0, 40.0);
    let foe = foe_at(feet, feet);
    let calm = Foe {
      peaceful: true,
      ..foe
    };
    trial.fight.settle(&trial.story, Some(&calm));
    let mut shots = |foe: &Foe| {
      (0..400)
        .filter(|_| {
          trial.tick(Some(foe), &[]).0.contains(&FightEvent::Shoots)
        })
        .count()
    };
    assert_eq!(shots(&calm), 0);
    assert!(shots(&foe) >= 2);
  }
}
