//! The fight with the dragon (docs/dragon_design.md, 6, 8.1, 8.2, 14.4 and
//! 24.1; R645, R701). Its files lie in the folder `dragon/`: `dragon_fight`
//! is the whole of it, `ways` holds her flight. It knows no world and no
//! session.
//!
//! Here is she herself: `Dragon`, where she is and how she holds herself.
//! She is no creature of the entity store. Where she flies the fight
//! decides; what her wings, her neck and her heart do is worked out here
//! from the way she flies and from what the fight tells her (`Stance`), and
//! from the room that she has: nothing of her shall go through the ground.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;
use std::f64::consts::{PI, TAU};

use haiku_core::{Placement, Turn, Vec3};

use crate::dragon_face::DragonFace;
use crate::dragon_frame::{DragonFrame, TAIL};
use crate::dragon_pose::DragonPose;

use course::Course;
use manner::Manner;
use road::Road;
use stance::Stance;

pub(crate) mod approach;
pub(crate) mod arm;
pub(crate) mod arrow_fate;
pub(crate) mod breath;
pub(crate) mod course;
pub(crate) mod dragon_fight;
pub(crate) mod embers;
pub(crate) mod fight_event;
pub(crate) mod fireball;
pub(crate) mod flight_leg;
pub(crate) mod foe;
pub(crate) mod hunt;
pub(crate) mod land;
pub(crate) mod limits;
pub(crate) mod manner;
pub(crate) mod meeting;
pub(crate) mod now;
pub(crate) mod pass;
pub(crate) mod quarry;
pub(crate) mod road;
pub(crate) mod room;
pub(crate) mod shade;
pub(crate) mod sky_field;
pub(crate) mod sky_tower;
pub(crate) mod skyline;
pub(crate) mod stance;
pub(crate) mod ways;

#[cfg(test)]
mod disc;
#[cfg(test)]
mod man;
#[cfg(test)]
mod trial;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks of a beat of her wings: in level flight, in anger, and in a
/// climb. The larger a creature is the slower it beats them: these are 1.4
/// times those of before she had grown (R700).
const BEATS: (f64, f64, f64) = (40.0, 31.0, 25.0);

/// A climb steeper than this, in radians, is one for her wings.
const CLIMBS: f64 = 15.0 * PI / 180.0;

/// She glides when her way goes down by more than this share of it.
const SINKS: f64 = 0.1;

/// How far she goes over from beating to gliding in a tick.
const GLIDES: f64 = 0.08;

/// How far the hands of her wings are behind the arms, in beats.
const LAG: f64 = 0.125;

/// How far the plates before her heart go in a tick.
const OPENS: f64 = 0.125;

/// How much of her anger comes over her or leaves her in a tick.
const REDDENS: f64 = 0.025;

/// How far she turns in a tick at most, in degrees: along her way, in the
/// air on one place, and on the ground.
const TURNS: (f64, f64, f64) = (12.0, 4.0, 18.0);

/// How far she raises or sinks her nose in a tick at most, in degrees.
const NODS: f64 = 10.0;

/// How steep she flies at most, in degrees. Steeper legs are flown with the
/// body at this angle, so that her sides never change places.
const STEEPEST: f64 = 60.0;

/// The share of her way that must be level for it to give her a direction.
const LEVEL: f64 = 0.15;

/// How she banks: the turn in a tick times her speed over this (6.1), up to
/// so many degrees, a fifth of the way each tick.
const BANKS: (f64, f64, f64) = (0.05, 55.0, 0.2);

/// How far her nose is up as she hangs over the middle, in degrees: down,
/// so that her breast looks at him.
const HANGS: f64 = -15.0;

/// The same as she hangs before her cry, and as she falls.
const DIES: (f64, f64) = (35.0, -80.0);

/// How far to a side, up and down her head follows him, in degrees: as she
/// flies, as she hangs, before her cry, and as she lies. In the last her
/// head lies nearly on the ground, so it goes down no more than that.
const LOOKS: [(f64, f64, f64); 4] = [
  (60.0, 10.0, 45.0),
  (60.0, 30.0, 60.0),
  (60.0, 10.0, 75.0),
  (60.0, 30.0, 3.0),
];

/// How far her head goes in a tick at most, in degrees.
const LOOKS_IN_A_TICK: f64 = 4.0;

/// How far her head goes ahead of her on a bent way at most, in degrees.
const LEADS: f64 = 40.0;

/// The joints of neck and head, over which every such turn is spread.
const JOINTS: f64 = 6.0;

/// The length of a link of her tail in blocks, by which it bends as she
/// turns on the ground, and how far at most, in degrees.
const LINK: (f64, f64) =
  (DragonFrame::TAIL_LINK * DragonFrame::UNIT, 6.0);

/// How her tail lies on the way that she has come, for its first four links
/// and for the eight others: how far behind her heart they end, in units,
/// how many they are, and how many of their turns lie before the middle of
/// them (worked out from `DragonFrame`; R701).
const LIES_BACK: [(f64, f64, f64); 2] =
  [(102.0, 4.0, 2.5), (182.0, 8.0, 4.5)];

/// How far a link bends for that at most, in degrees (APPROX, R701).
const BENDS: f64 = 9.0;

/// For how many ticks she remembers the way that she has come: the length of
/// her tail at half of her cruise (own tunable, R701).
const REMEMBERS: usize = 60;

/// How far she keeps from the ground with everything but her belly, in
/// blocks (APPROX, R701).
const OFF_THE_GROUND: f64 = 2.0;

/// How high over her heart the tips of her wings are at the top and at the
/// bottom of a beat, and how high in a glide at the least, in units (worked
/// out from the poses, R701).
const TIPS: (f64, f64, f64) = (83.1, -59.5, 20.0);

/// How far the tips of her wings sink when her nose is up, in units times
/// the sine of it: they are swept back and lie behind her heart (worked out
/// from the poses, R701).
const SWEPT: f64 = 35.0;

/// The least share of a beat that is left near the ground (APPROX, R701).
const SHALLOW: f64 = 0.35;

/// The least angle by which she still banks there, and by which she still
/// nods, in degrees (APPROX, R701).
const LEAST_LEANS: (f64, f64) = (8.0, 1.2);

/// How far behind her heart her hind legs end as she flies, and how far
/// under it, in units (worked out from `DragonFrame`; R701).
const HIPS: (f64, f64) = (92.0, 9.0);

/// How far under her heart her legs reach when they hang, and how far when
/// they are drawn up, in units (the same).
const LEGS: (f64, f64) = (90.0, 10.0);

/// With less room than this under her heart she draws up her legs, in blocks
/// (APPROX, R701).
const TUCKS: f64 = 20.0;

/// The wave that runs down her tail: how far it bends each link, in
/// degrees, how fast it goes, and how far its end is behind its root.
const WAVE: (f64, f64, f64) = (1.0, 0.11, 1.4);

/// How her neck trembles in anger, in degrees, and how fast.
const TREMBLES: (f64, f64) = (1.5, 2.1);

/// How far her jaw stands open, in parts of all the way: at rest, before a
/// fireball, in anger, and as she cries.
const JAWS: (f64, f64, f64, f64) = (0.1, 0.86, 0.4, 1.0);

/// The ticks in which a beat swells her heart and in which it sinks again.
const PULSE: (f64, f64) = (3.0, 8.0);

/// How long her heart flinches from a swing that misses, and the beat that
/// draws it at 0.8 of its size when a beat of 1 is 1.14 (6.1, 6.6).
const FLINCH: (u32, f64) = (4, -1.43);

/// The ticks of `ByArrows` at which her wings are up (10.6). The last beat
/// spreads them.
const LAST_BEATS: [u32; 7] = [24, 40, 58, 80, 106, 134, 166];

/// The tick of it at which she hangs, at which she cries, and at which she
/// folds her wings and falls.
pub(crate) const HER_DEATH: (u32, u32, u32) = (150, 162, 217);

/// How far she rolls as she tumbles, in degrees.
const STAGGER: f64 = 70.0;

/// The ticks in which she turns about herself once as she falls.
const SPINS: f64 = 40.0;

/// How far her left wing moves in the last ascent, in parts of the right
/// one.
const LAMED: f64 = 0.6;

/// How her wings are folded in the fall: back along her body and up, in
/// degrees, arms and hands.
const FOLDED: [(f64, f64); 2] = [(75.0, 10.0), (15.0, 0.0)];

/// How far her neck and her head shiver when she cries, in degrees over all
/// joints.
const SHIVERS: f64 = 2.25;

/// The ticks of `ByHand` at which: her wings go down again after the blow,
/// she sinks her head, rises and cries, sinks it again, and smiles.
const HER_YIELDING: [u32; 5] = [18, 70, 96, 150, 187];

/// How the smile comes (8.2). From before her a long snout hides eyes and
/// mouth, so she turns her head aside first, until he sees the one eye. Then
/// the lid of it rises, and then the corner of the mouth. For each: how many
/// ticks after the first it begins, and how many it takes (R649).
const SMILES: [(u32, f64); 3] = [(0, 14.0), (10, 8.0), (15, 14.0)];

/// When she turns white before her end and how long it takes, by hand and by
/// arrows.
const WHITENS: [(u32, f64); 2] = [(214, 33.0), (238, 12.0)];

// Every figure here is our own (APPROX, docs/dragon_design.md, 6.1, 8.1 and
// 8.2; R645).

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where she is, which way she goes, and what her body does. In a pair the
/// right one comes first, as in `DragonPose`.
#[derive(Clone, Debug)]
pub(crate) struct Dragon {
  /// The way before her.
  pub(crate) road: Road,
  /// How she flies at the end of the tick.
  pub(crate) course: Course,
  /// Her heart at the beginning of the tick.
  pub(crate) before: Vec3,
  /// Her heart at the end of it.
  pub(crate) at: Vec3,
  /// The way she looks, in radians: 0 is south, and it grows toward the
  /// east, to her left (`Turn::yaw`).
  yaw: f64,
  /// How far her nose is up, in radians.
  pitch: f64,
  /// How far her left side is up, in radians.
  roll: f64,
  /// What she has turned to her left in the last tick, in radians.
  turning: f64,
  /// How far she is in a beat of her wings, 0 to 1. At 0 they are up.
  wing: f64,
  /// How much she glides instead, 0 to 1.
  glide: f64,
  /// How far the plates before her heart are open, 0 to 1.
  open: f64,
  /// How red she is with anger, 0 to 1.
  anger: f64,
  /// How far her wings are lifted over what stands beside her, 0 to 1.
  lifted: f64,
  /// How far her legs are drawn up from the ground, 0 to 1.
  drawn_up: f64,
  /// How much her tail lies on the way that she has come, 0 to 1: not at all
  /// when she hangs in the air or lies on the ground.
  follows: f64,
  /// Where her heart was in the ticks before this one, the last one last.
  trail: VecDeque<Vec3>,
  /// How her head is turned by neck and head together. Its roll is 0.
  gaze: Turn,
  /// The ticks since the last beat of her heart began.
  pulse: u32,
  /// The ticks for which her heart still flinches.
  flinch: u32,
  /// The ticks that she has lived, for all that waves and trembles.
  age: u32,
  /// Her pose at the beginning of the tick.
  was: DragonPose,
  /// Her pose at the end of it.
  is: DragonPose,
  /// The joints of that one.
  pub(crate) frame: DragonFrame,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Dragon {
  /// She flies on `course` with nowhere to go yet.
  pub(crate) fn new(course: Course) -> Dragon {
    let mut pose = DragonPose::GLIDE;
    pose.heart = course.at;
    let yaw = course.way.x.atan2(course.way.z);
    pose.ahead = way_of(yaw, 0.0);
    Dragon {
      road: Road::default(),
      course,
      before: course.at,
      at: course.at,
      yaw,
      pitch: 0.0,
      roll: 0.0,
      turning: 0.0,
      wing: 0.0,
      glide: 1.0,
      open: 0.0,
      anger: 0.0,
      lifted: 0.0,
      drawn_up: 0.0,
      follows: 1.0,
      trail: VecDeque::with_capacity(REMEMBERS + 1),
      gaze: Turn::default(),
      pulse: u32::MAX,
      flinch: 0,
      age: 0,
      frame: DragonFrame::of(&pose),
      was: pose.clone(),
      is: pose,
    }
  }

  /// One tick on along her road. True when she has come to its end.
  pub(crate) fn fly(&mut self) -> bool {
    self.fly_to(self.road.gone().saturating_add(1));
    self.road.left() == 0
  }

  /// To the place `gone` ticks along her road, or to its end.
  pub(crate) fn fly_to(&mut self, gone: u32) {
    self.road.go_to(gone);
    if let Some(course) = self.road.course(0) {
      self.be_at(course, course.at);
    }
  }

  /// To another place in one tick: her heart to `heart`, which is that of
  /// `course` but for what has thrown her out of her way.
  pub(crate) fn be_at(&mut self, course: Course, heart: Vec3) {
    self.course = course;
    self.at = heart;
  }

  /// The tick begins where the last one has ended.
  pub(crate) fn begin(&mut self) {
    self.before = self.at;
  }

  /// The way her body looks, 1 long.
  pub(crate) fn ahead(&self) -> Vec3 {
    self.is.ahead
  }

  /// Her heart flinches from a blade.
  pub(crate) fn flinch(&mut self) {
    self.flinch = FLINCH.0;
  }

  /// Her pose `partial` of the way through the last tick.
  pub(crate) fn pose(&self, partial: f64) -> DragonPose {
    self.was.mix(&self.is, partial)
  }

  /// She holds herself as `stance` says, one tick on. True when her wings
  /// come to the top of a beat in it.
  pub(crate) fn hold(&mut self, stance: &Stance) -> bool {
    self.age = self.age.wrapping_add(1);
    self.trail.push_back(self.before);
    if self.trail.len() > REMEMBERS {
      self.trail.pop_front();
    }
    let flies = stance.manner.flies();
    self.follows = nearer(self.follows, flies, OPENS);
    self.lifted = nearer(self.lifted, stance.room.beside, OPENS);
    let low = flies && stance.room.under < TUCKS;
    self.drawn_up = nearer(self.drawn_up, low, OPENS);
    self.turn(stance);
    let flaps = self.beat_wings(stance);
    self.look(stance);
    self.open = nearer(self.open, stance.open, OPENS);
    self.anger = nearer(self.anger, stance.angry, REDDENS);
    self.pulse = if stance.beats {
      0
    } else {
      self.pulse.saturating_add(1)
    };
    let mut pose = match stance.manner {
      Manner::Flies | Manner::Hangs => self.flying(stance),
      Manner::Dies(clock) => self.dying(clock, stance.room.under),
      Manner::Yields(clock) => self.yielding(clock),
    };
    self.bend(&mut pose, stance.angry);
    pose.heart = self.at;
    pose.ahead = way_of(self.yaw, self.pitch);
    pose.roll = self.roll;
    pose.beat = self.heart_beat();
    pose.anger = self.anger;
    self.flinch = self.flinch.saturating_sub(1);
    self.frame = DragonFrame::of(&pose);
    self.was = std::mem::replace(&mut self.is, pose);
    flaps
  }

  /// Her body turns to where she flies, nods and banks.
  fn turn(&mut self, stance: &Stance) {
    let way = stance.toward.unwrap_or(stance.course.way).normalized();
    let steep = way.y.clamp(-1.0, 1.0).asin();
    let wanted = if way.horizontal_length() > LEVEL {
      wrapped(way.x.atan2(way.z) - self.yaw)
    } else {
      0.0
    };
    let (most, nose) = match stance.manner {
      Manner::Flies => (TURNS.0, steep),
      Manner::Hangs => (TURNS.1, HANGS.to_radians()),
      Manner::Dies(clock) if clock < HER_DEATH.0 => (TURNS.0, steep),
      Manner::Dies(clock) if clock < HER_DEATH.2 => {
        (TURNS.1, DIES.0.to_radians())
      }
      Manner::Dies(_) => (0.0, DIES.1.to_radians()),
      Manner::Yields(_) => (TURNS.2, 0.0),
    };
    let most = most.to_radians();
    self.turning = wanted.clamp(-most, most);
    self.yaw = wrapped(self.yaw + self.turning);
    let nose = match stance.manner {
      Manner::Dies(clock) if clock >= HER_DEATH.2 => nose,
      _ => nose.clamp(-STEEPEST.to_radians(), STEEPEST.to_radians()),
    };
    let under = stance.room.under;
    let nose = if stance.manner.flies() {
      // Her hips come down behind her when her nose goes up.
      nose.clamp(-lifts(under + 1.0), lifts(under))
    } else {
      nose
    };
    let nods = NODS.to_radians();
    self.pitch += (nose - self.pitch).clamp(-nods, nods);
    let under = self.under_wings(under);
    self.roll = match stance.manner {
      Manner::Dies(clock) if clock < ways::ends::TUMBLES => {
        let share = f64::from(clock) / f64::from(ways::ends::TUMBLES);
        let rolls = STAGGER.to_radians() * (PI * share).sin();
        -rolls.min(leans(under))
      }
      Manner::Dies(clock) if clock >= HER_DEATH.2 => {
        self.roll + TAU / SPINS
      }
      Manner::Yields(_) => self.roll * (1.0 - BANKS.2),
      _ => {
        let (weight, most, share) = BANKS;
        let most = most.to_radians().min(leans(under));
        let lean = (stance.course.speed * self.turning / weight).atan();
        let roll =
          self.roll + (-lean.clamp(-most, most) - self.roll) * share;
        roll.clamp(-most, most)
      }
    };
  }

  /// The room that is left under the tips of her wings when there are
  /// `under` blocks of it under her heart.
  fn under_wings(&self, under: f64) -> f64 {
    under - SWEPT * DragonFrame::UNIT * self.pitch.max(0.0).sin()
  }

  /// Her wings go on by one tick. True when they come to the top.
  fn beat_wings(&mut self, stance: &Stance) -> bool {
    let sinks = match stance.manner {
      Manner::Flies => stance.course.way.y < -SINKS,
      Manner::Hangs => false,
      Manner::Dies(clock) => {
        self.wing = last_beat(clock);
        self.glide = rise(clock, HER_DEATH.0, 12.0);
        return false;
      }
      Manner::Yields(_) => return false,
    };
    self.glide = nearer(self.glide, sinks, GLIDES);
    let ticks = if self.pitch > CLIMBS {
      BEATS.2
    } else if stance.angry {
      BEATS.1
    } else {
      BEATS.0
    };
    self.wing += 1.0 / ticks;
    if self.wing < 1.0 {
      return false;
    }
    self.wing -= 1.0;
    self.glide < 0.5
  }

  /// Her head goes to him, or ahead of her on a bent way.
  fn look(&mut self, stance: &Stance) {
    let bounds = match stance.manner {
      Manner::Flies => LOOKS[0],
      Manner::Hangs => LOOKS[1],
      Manner::Dies(_) => LOOKS[2],
      Manner::Yields(_) => LOOKS[3],
    };
    let wanted = match stance.him {
      Some(him) => self.gaze_at(him, bounds),
      None if self.open > 0.0 => Turn::default(),
      None => {
        let soon = stance.soon;
        let most = LEADS.to_radians();
        let ahead = if soon.horizontal_length() > LEVEL {
          wrapped(soon.x.atan2(soon.z) - self.yaw)
        } else {
          0.0
        };
        Turn {
          yaw: ahead.clamp(-most, most),
          ..Turn::default()
        }
      }
    };
    let most = LOOKS_IN_A_TICK.to_radians();
    self.gaze.yaw += (wanted.yaw - self.gaze.yaw).clamp(-most, most);
    self.gaze.pitch += (wanted.pitch - self.gaze.pitch).clamp(-most, most);
  }

  /// The turn of neck and head that has her look at `him`, within the bounds
  /// to a side, up and down in degrees.
  fn gaze_at(&self, him: Vec3, (side, up, down): (f64, f64, f64)) -> Turn {
    let head = self.at + (self.frame.skull.origin - self.is.heart);
    let way = way_of(self.yaw, self.pitch);
    let body = Placement::facing(self.at, way, self.roll, 1.0);
    let to = him - head;
    let (left, high) = (to.dot(body.left), to.dot(body.up));
    let ahead = to.dot(body.ahead);
    let side = side.to_radians();
    let level = (left * left + ahead * ahead).sqrt();
    Turn {
      yaw: left.atan2(ahead).clamp(-side, side),
      pitch: (-high).atan2(level).clamp(-up.to_radians(), down.to_radians()),
      roll: 0.0,
    }
  }

  /// Her pose in the air: a beat of her wings or a glide, and the dive when
  /// her breast is open.
  fn flying(&self, stance: &Stance) -> DragonPose {
    let hanging = stance.manner == Manner::Hangs;
    let depth = beats_to(self.under_wings(stance.room.under), self.roll);
    let mut pose =
      beating(self.wing, 1.0, depth).mix(&DragonPose::GLIDE, self.glide);
    let open = eased(self.open);
    if hanging {
      pose.doors = DragonPose::DIVE.doors * open;
    } else {
      pose = pose.mix(&DragonPose::DIVE, open);
    }
    let lifted = eased(self.lifted);
    for side in [0, 1] {
      let raised = &DragonPose::RAISED;
      pose.arm[side] = pose.arm[side].mix(raised.arm[side], lifted);
      pose.hand[side] = pose.hand[side].mix(raised.hand[side], lifted);
    }
    self.draw_up_legs(&mut pose);
    let rest = if stance.angry { JAWS.2 } else { JAWS.0 };
    let jaw = rest.max(JAWS.1 * stance.jaw) as f32;
    pose.face.jaw = pose.face.jaw.max(jaw);
    pose.shine = open;
    pose
  }

  /// Her legs go up from the ground under her.
  fn draw_up_legs(&self, pose: &mut DragonPose) {
    let share = eased(self.drawn_up);
    for (joint, up) in pose.hind.iter_mut().zip(DragonPose::RAISED.hind) {
      *joint += (up - *joint) * share;
    }
  }

  /// Her pose `clock` ticks after the sixth arrow (8.1), with `under` blocks
  /// of room under her heart.
  fn dying(&self, clock: u32, under: f64) -> DragonPose {
    let (_, cries, falls) = HER_DEATH;
    let spread = DragonPose::GLIDE.mix(&DragonPose::UP, 0.3);
    let depth = beats_to(self.under_wings(under), self.roll);
    let mut pose =
      beating(self.wing, LAMED, depth).mix(&spread, self.glide);
    let down = rise(clock, falls, 10.0);
    // Her legs hang from her, and trail behind her when she falls.
    let loose = (rise(clock, 0, 8.0) * (1.0 - down)).min(hangs_free(under));
    for leg in [&mut pose.fore, &mut pose.hind] {
      for joint in leg {
        *joint *= 1.0 - loose;
      }
    }
    self.draw_up_legs(&mut pose);
    let cry = rise(clock, cries, 6.0) * (1.0 - down);
    for joint in &mut pose.neck {
      joint.pitch *= 1.0 - down;
    }
    pose = pose.mix(&DragonPose::HANGING_CRY, cry);
    shiver(&mut pose, cry, self.age);
    // The right wing sweeps back when its yaw is below 0 (`DragonPose`).
    let [arms, hands] = FOLDED.map(|(back, up)| {
      let (yaw, roll) = (back.to_radians(), up.to_radians());
      let right = Turn {
        yaw: -yaw,
        pitch: 0.0,
        roll: -roll,
      };
      let left = Turn {
        yaw,
        pitch: 0.0,
        roll,
      };
      [right, left]
    });
    for side in [0, 1] {
      pose.arm[side] = pose.arm[side].mix(arms[side], down);
      pose.hand[side] = pose.hand[side].mix(hands[side], down);
    }
    pose.doors = DragonPose::DIVE.doors * eased(self.open);
    let jaw = JAWS.0 + (JAWS.3 - JAWS.0) * cry;
    pose.face.jaw = jaw as f32;
    pose.shine = 1.0 - down;
    pose.glow = cry;
    let (from, over) = WHITENS[1];
    pose.white = rise(clock, from, over);
    pose
  }

  /// Her pose `clock` ticks after a hand has struck her (8.2).
  fn yielding(&self, clock: u32) -> DragonPose {
    let [sinks, bows, cries, bows_again, smiles] = HER_YIELDING;
    let mut pose = if clock < sinks {
      let share = f64::from(clock) / 4.0;
      DragonPose::DIVE.mix(&DragonPose::UP, share.min(1.0))
    } else {
      let share = f64::from(clock - sinks) / 12.0;
      let lie = DragonPose::UP.mix(&DragonPose::LIE, share.min(1.0));
      // On the way to him her wings lift her a little. Her neck stays as it
      // lies: stretched as in a beat of her wings it would bring her head
      // to his very eye when she drags herself round him (R701).
      let lifted =
        lie.mix(&DragonPose::UP, 0.4 * lift(self.course.speed));
      DragonPose {
        neck: lie.neck,
        head: lie.head,
        ..lifted
      }
    };
    let cry = rise(clock, cries, 6.0) * (1.0 - rise(clock, bows_again, 8.0));
    pose = pose.mix(&DragonPose::LYING_CRY, cry);
    shiver(&mut pose, cry, self.age);
    let [turn, lids, corners] =
      SMILES.map(|(after, over)| rise(clock, smiles + after, over));
    pose = pose.mix(&DragonPose::SMILE, turn);
    let bow = rise(clock, bows, 10.0) * (1.0 - cry);
    let shut = f64::from(DragonPose::SMILE.face.jaw);
    let rest = JAWS.0 + (shut - JAWS.0) * turn;
    pose.face = DragonFace {
      jaw: (rest + (JAWS.3 - rest) * cry) as f32,
      corners: corners as f32,
      lids: lids as f32,
      bow: (bow * (1.0 - turn)) as f32,
      tilt: turn as f32,
    };
    pose.shine = 1.0;
    let (from, over) = WHITENS[0];
    pose.white = rise(clock, from, over);
    pose
  }

  /// Neck and head go where she looks, the tail lies along the way that she
  /// has come, and in anger she trembles.
  ///
  /// The poses of her cries raise her head, or bring it down toward him, by
  /// themselves. So it follows him to a side alone then (R649).
  fn bend(&self, pose: &mut DragonPose, angry: bool) {
    let share = 1.0 / JOINTS;
    let nods = share * (1.0 - pose.glow);
    let time = f64::from(self.age);
    for joint in pose.neck.iter_mut().chain([&mut pose.head]) {
      joint.yaw += self.gaze.yaw * share;
      joint.pitch += self.gaze.pitch * nods;
    }
    if angry {
      let (far, fast) = TREMBLES;
      for (k, joint) in pose.neck.iter_mut().enumerate() {
        let wave = (time * fast + k as f64).sin();
        joint.pitch += far.to_radians() * wave;
      }
    }
    let (long, most) = LINK;
    let most = most.to_radians();
    let behind = self.turning * long / self.course.speed.max(0.5);
    let behind = behind.clamp(-most, most) * (1.0 - self.follows);
    let (wide, fast, late) = WAVE;
    let lies = self.lies_back();
    for (k, (joint, lies)) in pose.tail.iter_mut().zip(lies).enumerate() {
      let wave = (time * fast - late * k as f64).sin();
      joint.yaw +=
        wide.to_radians() * wave - behind + lies.yaw * self.follows;
      joint.pitch += (lies.pitch - joint.pitch) * self.follows;
    }
  }

  /// The place `far` blocks back on the way that her heart has come. Before
  /// what she remembers of it she has flown straight.
  fn behind_her(&self, far: f64) -> Vec3 {
    let (mut at, mut left) = (self.at, far);
    for place in self.trail.iter().rev() {
      let step = *place - at;
      let long = step.length();
      if long >= left {
        return at + step * (left / long);
      }
      left -= long;
      at = *place;
    }
    at - way_of(self.yaw, self.pitch) * left
  }

  /// The turn of a link in each part of her tail by which it lies on the way
  /// that she has come. As long as she is, it would lie in the ground behind
  /// her else when she climbs, and in a wall when she has turned.
  fn lies_back(&self) -> [Turn; 2] {
    let way = way_of(self.yaw, self.pitch);
    let body = Placement::facing(self.at, way, self.roll, 1.0);
    let most = BENDS.to_radians();
    let mut from = body.at(TAIL * DragonFrame::UNIT);
    let mut turned = Turn::default();
    LIES_BACK.map(|(far, links, before)| {
      let end = self.behind_her(far * DragonFrame::UNIT);
      let on = from - end;
      let (left, up) = (on.dot(body.left), on.dot(body.up));
      let ahead = on.dot(body.ahead);
      let level = left.hypot(ahead);
      let each = |wanted: f64, turned: f64| {
        ((wanted - turned) / before).clamp(-most, most)
      };
      let turn = Turn {
        yaw: each(left.atan2(ahead), turned.yaw),
        pitch: each((-up).atan2(level), turned.pitch),
        roll: 0.0,
      };
      turned.yaw += turn.yaw * links;
      turned.pitch += turn.pitch * links;
      from = end;
      turn
    })
  }

  /// How far a beat has swollen her heart, 0 to 1, and below 0 when it
  /// flinches from a blade.
  fn heart_beat(&self) -> f64 {
    if self.flinch > 0 {
      return FLINCH.1;
    }
    let (swells, sinks) = PULSE;
    let age = f64::from(self.pulse);
    if age < swells {
      age / swells
    } else {
      (1.0 - (age - swells) / sinks).max(0.0)
    }
  }
}

/// `share` one step nearer to 1 when `there`, else to 0.
fn nearer(share: f64, there: bool, step: f64) -> f64 {
  if there {
    (share + step).min(1.0)
  } else {
    (share - step).max(0.0)
  }
}

/// A share of a way that begins and ends gently.
pub(crate) fn eased(share: f64) -> f64 {
  let share = share.clamp(0.0, 1.0);
  share * share * (3.0 - 2.0 * share)
}

/// How far something has come at `clock` that begins at `from` and takes
/// `over` ticks, 0 to 1, gently.
pub(crate) fn rise(clock: u32, from: u32, over: f64) -> f64 {
  eased((f64::from(clock) - f64::from(from)) / over)
}

/// The same angle between -180 and 180 degrees, in radians.
pub(crate) fn wrapped(angle: f64) -> f64 {
  (angle + PI).rem_euclid(TAU) - PI
}

/// The way of a body that is turned by `yaw` and has its nose up by `pitch`.
fn way_of(yaw: f64, pitch: f64) -> Vec3 {
  let (up, level) = pitch.sin_cos();
  Vec3::new(yaw.sin() * level, up, yaw.cos() * level)
}

/// How far her wings are down at the point `phase` of a beat, 0 to 1.
fn swing(phase: f64) -> f64 {
  0.5 - 0.5 * (TAU * phase).cos()
}

/// Her pose at the point `phase` of a beat that goes down by `depth` of the
/// whole. The hands follow the arms. The left wing goes `left` of the way of
/// the right one.
fn beating(phase: f64, left: f64, depth: f64) -> DragonPose {
  let (up, down) = (&DragonPose::UP, &DragonPose::DOWN);
  let (early, late) = (swing(phase) * depth, swing(phase - LAG) * depth);
  let mut pose = up.mix(down, early);
  for (side, part) in [1.0, left].into_iter().enumerate() {
    let (arm, hand) = (up.arm[side], up.hand[side]);
    pose.arm[side] = arm.mix(down.arm[side], early * part);
    pose.hand[side] = hand.mix(down.hand[side], late * part);
  }
  pose
}

/// How far a beat of her wings goes down, in parts of the whole, so that no
/// tip strikes the ground with `under` blocks of room under them. One of
/// them is lowered already when she banks by `roll`.
fn beats_to(under: f64, roll: f64) -> f64 {
  let (high, low, _) = TIPS;
  let least = (OFF_THE_GROUND - under + DragonFrame::SPAN * roll.abs().sin())
    / DragonFrame::UNIT;
  ((high - least) / (high - low)).clamp(SHALLOW, 1.0)
}

/// How far she banks at most with `under` blocks of room under her wings, in
/// radians.
fn leans(under: f64) -> f64 {
  let (_, _, glides) = TIPS;
  let room = under - OFF_THE_GROUND + glides * DragonFrame::UNIT;
  let least = LEAST_LEANS.0.to_radians().sin();
  (room / DragonFrame::SPAN).clamp(least, 1.0).asin()
}

/// How far her nose goes up at most there, in radians: her hips come down
/// behind her.
fn lifts(under: f64) -> f64 {
  let (long, deep) = HIPS;
  let room = under - deep * DragonFrame::UNIT;
  let least = LEAST_LEANS.1.to_radians().sin();
  (room / (long * DragonFrame::UNIT)).clamp(least, 1.0).asin()
}

/// How much of the way down her legs may hang there, 0 to 1.
fn hangs_free(under: f64) -> f64 {
  let (long, short) = LEGS;
  let room = under / DragonFrame::UNIT - short;
  (room / (long - short)).clamp(0.0, 1.0)
}

/// How far she is in the beat of her wings `clock` ticks after the sixth
/// arrow: she beats them slower and slower.
fn last_beat(clock: u32) -> f64 {
  let first = LAST_BEATS[0];
  if clock < first {
    // She flails twice as she tumbles.
    return (2.0 * f64::from(clock) / f64::from(first)).fract();
  }
  let beats = LAST_BEATS;
  let mut pairs = beats.iter().zip(&beats[1..]);
  let beat = pairs.find(|(up, next)| (**up..**next).contains(&clock));
  beat.map_or(0.0, |(up, next)| {
    f64::from(clock - up) / f64::from(next - up)
  })
}

/// Her neck and her head shiver by `share` of the most.
fn shiver(pose: &mut DragonPose, share: f64, age: u32) {
  let wave = (f64::from(age) * TREMBLES.1).sin();
  let back = SHIVERS.to_radians() * share * wave / JOINTS;
  for joint in pose.neck.iter_mut().chain([&mut pose.head]) {
    joint.pitch -= back;
  }
}

/// How much her wings lift her at `speed` while she lies: not at all at
/// rest, and all of it at half a block a tick.
fn lift(speed: f64) -> f64 {
  eased(speed * 2.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::room::Room;
  use super::*;

  /// South, the way she flies in these tests.
  const SOUTH: Vec3 = Vec3::new(0.0, 0.0, 1.0);

  /// A stance of one who flies along `way`.
  fn flies(way: Vec3) -> Stance {
    let course = Course::new(Vec3::ZERO, way, 0.95);
    Stance {
      manner: Manner::Flies,
      course,
      soon: course.way,
      toward: None,
      him: None,
      open: false,
      angry: false,
      jaw: 0.0,
      beats: false,
      room: Room::OPEN,
    }
  }

  /// She after `ticks` ticks in `stance`.
  fn held(stance: &Stance, ticks: u32) -> Dragon {
    let mut her = Dragon::new(stance.course);
    for _ in 0..ticks {
      her.hold(stance);
    }
    her
  }

  #[test]
  fn r645_her_wings_beat_once_in_40_ticks_and_faster_in_a_climb() {
    // 28 and 18 before she had grown (R700).
    let flaps = |way: Vec3| {
      let stance = flies(way);
      let mut her = Dragon::new(stance.course);
      (0..560).filter(|_| her.hold(&stance)).count()
    };
    assert!((13..=14).contains(&flaps(SOUTH)));
    assert!((21..=23).contains(&flaps(Vec3::new(0.0, 0.5, 1.0))));
    assert_eq!(flaps(Vec3::new(0.0, -0.5, 1.0)), 0, "she glides");
  }

  #[test]
  fn r645_she_banks_into_a_turn() {
    // To her left, which is the east of one who flies south.
    let mut her = Dragon::new(flies(SOUTH).course);
    for k in 1..=40 {
      let angle = f64::from(k).to_radians();
      let stance = flies(Vec3::new(angle.sin(), 0.0, angle.cos()));
      let at = her.at + stance.course.way * 0.95;
      her.begin();
      her.be_at(stance.course, at);
      her.hold(&stance);
    }
    let pose = her.pose(1.0);
    // atan(0.95 * 1 degree / 0.05).
    let lean = pose.roll.to_degrees();
    assert!((-19.0..-17.0).contains(&lean), "{lean} degrees");
    let ahead = pose.ahead.x.atan2(pose.ahead.z).to_degrees();
    assert!((ahead - 40.0).abs() < 1e-6, "{ahead} degrees");
    assert!(pose.tail[0].yaw < 0.0, "her tail lies on the way she came");
  }

  /// She flies south for `ticks` ticks at 1.5 blocks a tick with so much
  /// room under her heart, level at first and then up by `climbs` blocks in
  /// each, and the lowest point of her that is asked for: wing tips, tip of
  /// the tail and feet, in blocks from her heart.
  fn lowest(room: Room, ticks: u32, climbs: f64) -> f64 {
    let level = flies(SOUTH);
    let mut her = Dragon::new(level.course);
    let mut least = f64::INFINITY;
    for tick in 0..ticks {
      let rises = if tick < 60 { 0.0 } else { climbs };
      let stance = Stance {
        room,
        course: Course::new(Vec3::ZERO, Vec3::new(0.0, rises, 1.5), 1.5),
        ..level
      };
      let at = her.at + Vec3::new(0.0, rises, 1.5);
      her.begin();
      her.be_at(stance.course, at);
      her.hold(&stance);
      if tick < 60 {
        continue;
      }
      let frame = &her.frame;
      let [right, left] = &frame.hands;
      let ends = [
        right.at(Vec3::new(-86.0, 0.0, -46.0)),
        left.at(Vec3::new(86.0, 0.0, -46.0)),
        frame.tail[11].at(Vec3::new(0.0, 0.0, -10.0)),
        frame.hind[0][2].at(Vec3::new(0.0, -46.6, 0.0)),
        frame.hind[1][2].at(Vec3::new(0.0, -46.6, 0.0)),
      ];
      for end in ends {
        least = least.min(end.y - her.at.y);
      }
    }
    least
  }

  #[test]
  fn r701_near_the_ground_she_beats_her_wings_less_deep() {
    // High up her wings come 14 blocks under her heart.
    assert!(lowest(Room::OPEN, 180, 0.0) < -12.0);
    for under in [3.8, 6.0, 10.0] {
      let room = Room {
        under,
        beside: false,
      };
      let low = lowest(room, 180, 0.0);
      assert!(low > -under, "{under}: {low}");
    }
  }

  #[test]
  fn r701_with_her_nose_up_she_banks_less_near_the_ground() {
    // Swept back as they are, her wing tips sink when her nose goes up.
    let room = Room {
      under: 16.0,
      beside: false,
    };
    let banks = |climbs: f64| {
      let mut her = Dragon::new(flies(SOUTH).course);
      let mut most = 0.0_f64;
      for k in 1..=30 {
        let angle = f64::from(5 * k).to_radians();
        let stance = Stance {
          room,
          ..flies(Vec3::new(angle.sin(), climbs, angle.cos()))
        };
        her.hold(&stance);
        most = most.max(her.roll.abs());
      }
      most.to_degrees()
    };
    // 16 less 2 and with the 4.7 by which a wing in a glide is raised are
    // 18.7 of 32.3 blocks. With her nose up by 31 degrees it is 4.2 less.
    let (level, rising) = (banks(0.0), banks(0.6));
    assert!((level - 35.3).abs() < 0.5, "{level} degrees");
    assert!(rising < level - 5.0, "{rising} and {level} degrees");
  }

  #[test]
  fn r701_her_tail_lies_on_the_way_that_she_has_come() {
    // She climbs by a third of her way, as behind a pass. Her tail, which is
    // 43 blocks long, comes after her and not into the ground: it hangs down
    // from her heart no farther than she has climbed.
    let mut before = 0.0;
    for ticks in 61..100 {
      let climbed = 0.5 * f64::from(ticks - 60);
      let room = Room {
        under: 3.8 + climbed,
        beside: false,
      };
      let low = lowest(room, ticks, 0.5);
      assert!(low > -(4.0 + climbed), "{ticks}: {low}");
      before = low;
    }
    assert!(before < -8.0, "{before}: she has climbed 19 blocks");
  }

  #[test]
  fn r701_she_lifts_her_wings_over_what_stands_beside_her() {
    let across = |beside: bool| {
      let stance = Stance {
        open: true,
        room: Room {
          under: 3.8,
          beside,
        },
        ..flies(SOUTH)
      };
      let frame = held(&stance, 12).frame;
      let [right, left] = &frame.hands;
      // How far apart her wrists are, and how high over her heart.
      (left.origin.x - right.origin.x, left.origin.y)
    };
    let ((wide, low), (close, high)) = (across(false), across(true));
    assert!(wide > 20.0 && close < 14.0, "{wide} and {close}");
    assert!(low < 8.0 && high > 10.5, "{low} and {high}");
  }

  #[test]
  fn r645_her_breast_opens_in_eight_ticks() {
    let stance = Stance {
      open: true,
      ..flies(SOUTH)
    };
    let shut = held(&flies(SOUTH), 8).pose(1.0);
    assert_eq!((shut.doors, shut.shine), (0.0, 0.0));
    let open = held(&stance, 8).pose(1.0);
    let dive = DragonPose::DIVE;
    assert!((open.doors - dive.doors).abs() < 1e-9);
    assert!((open.neck[0].pitch - dive.neck[0].pitch).abs() < 1e-9);
    assert_eq!(open.shine, 1.0);
  }

  #[test]
  fn r645_her_head_follows_him() {
    // He is so far away that it does not matter where on her the head is.
    for (yaw, down) in [(40.0, 30.0), (0.0, 0.0), (-55.0, 40.0)] {
      let (yaw, down) = (f64::to_radians(yaw), f64::to_radians(down));
      let to = Vec3::new(
        yaw.sin() * down.cos(),
        -down.sin(),
        yaw.cos() * down.cos(),
      );
      let him = to * 400.0;
      let stance = Stance {
        him: Some(him),
        ..flies(SOUTH)
      };
      let her = held(&stance, 30);
      let head = her.frame.skull;
      let look = head.ahead.normalized();
      let off = look.dot((him - head.origin).normalized());
      let off = off.min(1.0).acos();
      assert!(off.to_degrees() < 10.0, "{} degrees", off.to_degrees());
    }
    // Behind her she cannot look.
    let stance = Stance {
      him: Some(Vec3::new(40.0, 0.0, -400.0)),
      ..flies(SOUTH)
    };
    let her = held(&stance, 60);
    assert!((her.gaze.yaw.to_degrees() - 60.0).abs() < 1e-6);
  }

  #[test]
  fn r645_her_heart_beats_and_flinches() {
    let mut her = Dragon::new(flies(SOUTH).course);
    let beats = Stance {
      beats: true,
      ..flies(SOUTH)
    };
    her.hold(&beats);
    let swollen: Vec<f64> = (0..12)
      .map(|_| {
        her.hold(&flies(SOUTH));
        her.pose(1.0).beat
      })
      .collect();
    assert_eq!(swollen[2], 1.0);
    assert!(swollen[0] > 0.3 && swollen[6] < 0.6);
    assert_eq!(swollen[11], 0.0);
    her.flinch();
    let small = (0..10)
      .take_while(|_| {
        her.hold(&flies(SOUTH));
        her.pose(1.0).beat < 0.0
      })
      .count();
    assert_eq!(small, 4);
  }

  #[test]
  fn r645_she_cries_from_inside_and_falls_with_folded_wings() {
    let pose = |clock: u32| {
      let mut her = Dragon::new(flies(Vec3::new(0.0, 1.0, 0.1)).course);
      for tick in 1..=clock {
        her.hold(&Stance {
          manner: Manner::Dies(tick),
          open: tick < HER_DEATH.2,
          ..flies(Vec3::new(0.0, 1.0, 0.1))
        });
      }
      her.pose(1.0)
    };
    let hangs = pose(161);
    assert_eq!((hangs.glow, hangs.shine), (0.0, 1.0), "not a sound");
    let cries = pose(190);
    assert_eq!((cries.glow, cries.face.jaw), (1.0, 1.0));
    assert!((cries.doors - DragonPose::DIVE.doors).abs() < 1e-9);
    // Her head is thrown back, as `dragon pose cry` shows it (R649).
    let nods = cries.head.pitch - DragonPose::HANGING_CRY.head.pitch;
    assert!(nods.to_degrees().abs() < 1.0, "{} degrees", nods.to_degrees());
    let skull = DragonFrame::of(&cries).skull;
    assert!(skull.ahead.y > 0.9 * skull.ahead.length(), "{skull:?}");
    let falls = pose(249);
    assert_eq!((falls.glow, falls.shine, falls.doors), (0.0, 0.0, 0.0));
    assert!(falls.ahead.y < -0.98, "head first");
    let across = |pose: &DragonPose| {
      let [right, left] = DragonFrame::of(pose).hands;
      (left.origin - right.origin).length()
    };
    assert!(across(&falls) < 0.5 * across(&hangs), "her wings are folded");
    // They lie along her body, behind her shoulders, and not beside her head
    // (R649).
    let frame = DragonFrame::of(&falls);
    for (arm, hand) in frame.arms.iter().zip(&frame.hands) {
      let back = (arm.origin - hand.origin).dot(frame.body.ahead);
      assert!(back > 0.0, "{back}");
    }
  }

  #[test]
  fn r645_she_smiles_after_she_has_cried() {
    let face = |clock: u32| {
      let stance = Stance {
        manner: Manner::Yields(clock),
        ..flies(SOUTH)
      };
      held(&stance, 1).pose(1.0)
    };
    assert_eq!(face(60).face.bow, 0.0);
    assert_eq!(face(90).face.bow, 1.0, "her head is sunk");
    assert_eq!(face(120).face.jaw, 1.0, "she cries");
    let waits = face(186).face;
    assert_eq!((waits.bow, waits.lids, waits.corners), (1.0, 0.0, 0.0));
    let smiles = face(240);
    assert_eq!((smiles.face.bow, smiles.face.lids), (0.0, 1.0));
    assert_eq!((smiles.face.corners, smiles.face.tilt), (1.0, 1.0));
    assert!(smiles.face.jaw < 0.2, "the slit is all that is open");
    // She has turned her head aside for it, and before the lid is up (R649).
    let aside = smiles.head.yaw - DragonPose::SMILE.head.yaw;
    assert!(aside.abs() < 1e-9, "{aside}");
    let turned = face(201).face;
    assert_eq!((turned.tilt, turned.bow), (1.0, 0.0));
    assert!(turned.lids < 0.6 && turned.corners == 0.0);
    // The whole of it is there before she turns white.
    assert!(face(216).face.corners == 1.0 && face(216).white < 0.1);
    assert!(smiles.white > 0.7 && face(247).white == 1.0);
    assert_eq!(face(200).white, 0.0);
  }

  #[test]
  fn r645_angles_are_wrapped_and_shares_are_eased() {
    assert!((wrapped(3.0 * PI / 2.0) + PI / 2.0).abs() < 1e-12);
    assert!((wrapped(-3.0 * PI / 2.0) - PI / 2.0).abs() < 1e-12);
    assert_eq!((rise(4, 5, 2.0), rise(6, 5, 2.0)), (0.0, 0.5));
    assert_eq!(rise(9, 5, 2.0), 1.0);
    assert_eq!((last_beat(24), last_beat(32)), (0.0, 0.5));
    assert_eq!(last_beat(200), 0.0);
  }
}
