//! What meets whom in a tick of the fight with the dragon
//! (docs/dragon_design.md, 6.4 to 6.6, 7.4 and 24.1; R645, R701): the
//! blade, the arrows, the hit, the blows at a ruin and the wind of her
//! wings.
//!
//! The order is that of 6.5: he, then his arrows, then she. A tie is his.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DamageType;
use haiku_core::{DragonAct, EntityId, Vec3};

use super::{DragonFight, STONES, WINDS};
use crate::dragon::arrow_fate::ArrowFate;
use crate::dragon::fight_event::FightEvent;
use crate::dragon::hunt::Hunt;
use crate::dragon::meeting::{blade_gap, body_gap, enters};
use crate::dragon::now::Now;
use crate::dragon::pass::Pass;
use crate::dragon::ways::ends::thrown_aside;
use crate::dragon::ways::{heading, left_of, level};
use crate::dragon::Dragon;
use crate::dragon_frame::DragonFrame;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How near his look has to pass her heart for a blow to meet it, in blocks
/// (docs/dragon_design.md, 6.5 and 24.1): anywhere in the open breast, which
/// is 6 blocks long. So he has no less time to click than when she was small
/// and slower and the ball had 1 block (R701).
const BLADE: f64 = 3.0;

/// How near an arrow has to come to it (the same): the heart is 3.6 blocks
/// high, and a hand's breadth beside it counts (R701; 1.1 before).
const BALL: f64 = 2.2;

/// How near she has to be for her heart to flinch from a swing that misses
/// (the same, 6.6).
const FLINCHES: f64 = 9.0;

/// Struck so many ticks before she is there, or earlier, she swerves (the
/// same, 6.5).
const SWERVES: u32 = 8;

/// How near her heart comes to him in a straight hit, in a brush, and when
/// he feels no more than the wind (the same). A straight hit is one of her
/// belly. It is round: 6 blocks wide in the middle, which passes 2.3 blocks
/// over his breast, and 3.5 wide where his head is. So she touches him from
/// 2.1 blocks beside her way on, and no farther out does she kill him. The
/// two others are as much wider as she has grown (R701; 1.6, 4.8, 9).
const HITS: (f64, f64, f64) = (3.1, 7.2, 11.4);

/// The points of a brush, and how it throws him: along her way and up (the
/// same).
const BRUSH: (f32, f64, f64) = (4.0, 2.4, 1.1);

/// So many blocks before she was beside him a brush comes from, so that a
/// shield stops it which he holds toward her as she comes, or as she passes
/// him (APPROX, R645). It is told only when he is behind her.
const BEFORE_HIM: f64 = 5.0;

/// How fast the wind of a pass throws him aside (the same).
const GUST: f64 = 0.5;

/// How he is thrown when his hand has struck her heart: aside and up (the
/// same, 8.2). It is 27 blocks, out from under her wings (R701; 18 before).
const ASIDE: (f64, f64) = (2.6, 1.0);

/// The points of a blow at a ruin, how near the place he has to be, and how
/// it throws him: outward and up (the same, 7.4).
const BLOW: (f32, f64, f64, f64) = (8.0, 9.0, 1.4, 0.6);

/// The points of the stone that falls round a ruin, how near its middle he
/// has to be, and for how many ticks he is spared then (the same).
const STONE: (f32, f64, u32) = (3.0, 16.0, 20);

/// How high over the ground the stone falls from, in layers (APPROX, R645).
const STONE_FROM: f64 = 24.0;

/// How high over the ground a blow meets a ruin, in layers (APPROX, R645).
const BLOW_AT: f64 = 12.0;

/// The wind of her wings in phase one: how near he comes to her heart, how
/// it throws him, back and up, and for how many ticks she rests then
/// (docs/dragon_design.md, 6.4). He comes hardly nearer than her wings
/// reach, and nobody who stands on the ground under her at a ruin feels it
/// (R701; 24 before).
const WIND: (f64, f64, f64, u32) = (34.0, 1.4, 0.6, 40);

/// What part of its speed an arrow keeps that rings on her, and that it
/// comes back (the same).
const RINGS_BACK: f64 = -0.15;

/// For how many ticks an arrow that has rung is let alone, so that it falls
/// down through her (APPROX, R645).
const RUNG: u32 = 40;

/// An arrow farther from her than this plus its own way meets nothing of
/// her, in blocks (structural: a ball of her reaches 3 beyond what is
/// farthest from her heart).
const NEAR_HER: f64 = DragonFrame::TRAILS + 3.0;

/// The ball round her breast while it is shut: how far over the heart and
/// behind it, and how far it reaches, in units of `DragonFrame::UNIT`
/// (APPROX, R645). The 28 balls of her frame leave the way to the heart
/// free.
const BREAST: (f64, f64, f64) = (3.0, -4.0, 14.0);

// Every figure here that is not marked as structural is our own (APPROX,
// R645), as docs/dragon_design.md has it in the places that are named.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonFight {
  /// The questions of a tick, in their order. Returns what becomes of the
  /// arrows that have met her.
  pub(super) fn meet(
    &mut self,
    now: &Now<'_>,
    arrows: &[(EntityId, Vec3, Vec3)],
    news: &mut Vec<FightEvent>,
  ) -> Vec<(EntityId, ArrowFate)> {
    let Some(her) = &self.her else {
      return Vec::new();
    };
    let heart = (her.before, her.at);
    let struck = self.meet_blade(now, heart, news);
    let (fates, shot) = self.meet_arrows(now, arrows, news);
    self.hit(now, heart, struck || shot, news);
    self.blow_away(now, news);
    fates
  }

  /// Whether his blade has struck her heart. A tired arm rings on it, and
  /// she does no more than brush him then.
  fn meet_blade(
    &mut self,
    now: &Now<'_>,
    heart: (Vec3, Vec3),
    news: &mut Vec<FightEvent>,
  ) -> bool {
    let (Some(foe), Some(pass)) = (now.foe, self.pass) else {
      return false;
    };
    if !self.heart_open() {
      return false;
    }
    let near = (heart.1 - foe.eye).length() <= FLINCHES;
    let look = foe.look * foe.reach;
    let eye = (foe.eye_before(), foe.eye);
    let (gap, far) = blade_gap(heart, eye, look);
    let free = foe.blocked_at.is_none_or(|block| block >= far);
    let meets = gap <= BLADE && free;
    let Some(fresh) = self.arm.blow().filter(|_| meets) else {
      if foe.swings && near {
        self.flinch();
      }
      return false;
    };
    self.arm.spend();
    if !fresh {
      news.push(FightEvent::TiredArm(heart.1));
      self.pass = Some(Pass { tired: true, ..pass });
      return false;
    }
    news.push(FightEvent::HeartStruck {
      at: heart.1,
      by_hand: true,
    });
    if now.story.act != DragonAct::Angry {
      // He has practised, and she is not harmed.
      self.swerve(now);
      return true;
    }
    let her = self.her.as_ref().map(|her| her.course);
    if let Some(her) = her {
      let (way, side) = thrown_aside(her, foe.feet, now.land);
      self.side = side;
      let (aside, up) = ASIDE;
      news.push(FightEvent::Throw(way * aside + Vec3::new(0.0, up, 0.0)));
    }
    self.pass = Some(Pass {
      shut: true,
      told: true,
      ..pass
    });
    true
  }

  /// What becomes of the arrows that have met her in this tick, in the order
  /// in which they met her, and whether one has struck her heart.
  fn meet_arrows(
    &mut self,
    now: &Now<'_>,
    arrows: &[(EntityId, Vec3, Vec3)],
    news: &mut Vec<FightEvent>,
  ) -> (Vec<(EntityId, ArrowFate)>, bool) {
    let open = now.foe.is_some() && self.heart_open();
    let Some(her) = &self.her else {
      return (Vec::new(), false);
    };
    let mut met: Vec<(f64, bool, usize)> = Vec::new();
    for (number, (id, from, to)) in arrows.iter().enumerate() {
      let rung = self.rung.iter().any(|(known, _)| known == id);
      let far = (*to - her.at).length() - (*to - *from).length();
      if rung || far > NEAR_HER {
        continue;
      }
      if let Some((share, heart)) = met_by(her, (*from, *to), open) {
        met.push((share, heart, number));
      }
    }
    met.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut shot = false;
    let mut fates = Vec::new();
    for (share, heart, number) in met {
      let (id, from, to) = arrows[number];
      let at = from.lerp(to, share);
      if heart && !shot {
        shot = true;
        fates.push((id, ArrowFate::Heart));
        news.push(FightEvent::HeartStruck { at, by_hand: false });
        continue;
      }
      let velocity = (to - from) * RINGS_BACK;
      fates.push((id, ArrowFate::Rings { at, velocity }));
      news.push(FightEvent::Rings(at));
      self.rung.push((id, RUNG));
    }
    if shot {
      self.shut_heart(now);
    }
    (fates, shot)
  }

  /// An arrow has struck her heart: it shuts for this pass, and in time she
  /// swerves. With the last part of it her end begins in the next tick.
  fn shut_heart(&mut self, now: &Now<'_>) {
    let dies = now.story.act == DragonAct::Angry && now.story.hearts <= 1;
    let in_time = self.passes_in().is_some_and(|ticks| ticks >= SWERVES);
    self.lock_struck = now.story.act == DragonAct::LockBreaks;
    if let Some(pass) = &mut self.pass {
      pass.shut = true;
      if in_time && !dies {
        self.swerve(now);
      }
    }
  }

  /// What she does to him in a pass. When blade or arrow has `struck` in
  /// this tick the hit falls away: she goes through him and does nothing.
  fn hit(
    &mut self,
    now: &Now<'_>,
    heart: (Vec3, Vec3),
    struck: bool,
    news: &mut Vec<FightEvent>,
  ) {
    let (Some(foe), Some(pass), Some(her)) =
      (now.foe, &mut self.pass, &self.her)
    else {
      return;
    };
    let flies = matches!(self.hunt, Hunt::Line | Hunt::Climb);
    if !flies || pass.told || foe.inside.is_some() {
      return;
    }
    let gap = body_gap(heart, (foe.before, foe.feet));
    pass.least = pass.least.min(gap);
    if struck && gap <= HITS.0 {
      pass.spares = true;
    }
    if struck {
      return;
    }
    let way = her.course.way;
    let along = level(way).unwrap_or(heading(0.0));
    let (points, on, up) = BRUSH;
    let throw = along * on + Vec3::new(0.0, up, 0.0);
    if gap <= HITS.0 && !pass.tired && !pass.spares {
      pass.told = true;
      news.push(FightEvent::Rammed { from: heart.1 });
      news.push(FightEvent::Throw(throw));
      return;
    }
    if (foe.feet - heart.1).dot(way) >= 0.0 {
      return;
    }
    // He lies behind her heart now.
    pass.told = true;
    let brushed = pass.least <= HITS.1 && !pass.spares;
    if brushed && (now.land.free)(foe.eye, heart.1) {
      let past = (heart.1 - foe.feet).dot(way);
      news.push(FightEvent::Hurt {
        points,
        kind: DamageType::MobAttack,
        from: heart.1 - way * (past + BEFORE_HIM),
      });
      news.push(FightEvent::Throw(throw));
    } else if pass.least <= HITS.2 {
      let left = left_of(along);
      let side = (foe.feet - heart.1).dot(left);
      let aside = if side >= 0.0 { left } else { -left };
      news.push(FightEvent::Throw(aside * GUST));
    }
  }

  /// She strikes the side `side` of the ruin `tower`, and whoever stands
  /// there (7.4).
  pub(super) fn strike_ruin(
    &mut self,
    now: &Now<'_>,
    tower: u8,
    side: u8,
    news: &mut Vec<FightEvent>,
  ) {
    let Some(her) = &self.her else {
      return;
    };
    let ruin = self.field.towers[usize::from(tower)];
    let out = level(her.at - ruin.pit).unwrap_or(heading(0.0));
    let place = ruin.pit + out * ruin.half;
    let at = Vec3::new(place.x, now.sky.top() + BLOW_AT, place.z);
    news.push(FightEvent::Blow { tower, side, at });
    let Some(foe) = now.foe.filter(|foe| foe.feet.y < her.at.y) else {
      return;
    };
    let (points, near, away, up) = BLOW;
    if (foe.feet - at).horizontal_length() <= near {
      let from = her.at;
      news.push(FightEvent::Hurt {
        points,
        kind: DamageType::MobAttack,
        from,
      });
      let away = level(foe.feet - ruin.pit).unwrap_or(out) * away;
      news.push(FightEvent::Throw(away + Vec3::new(0.0, up, 0.0)));
      self.pauses[STONES] = STONE.2;
    }
  }

  /// What meets him near her in phase one beside her fire: the stone that
  /// falls round a ruin at which she tears, and the wind of her wings.
  fn blow_away(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    let (Some(foe), Some(her)) = (now.foe, &self.her) else {
      return;
    };
    if let Hunt::AtRuin(tower) = self.hunt {
      let ruin = self.field.towers[usize::from(tower)];
      let falls = now.story.towers[usize::from(tower)].struck != 0;
      let (points, near, spares) = STONE;
      let off = (foe.feet - ruin.pit).horizontal_length();
      let from = Vec3::new(
        foe.feet.x,
        now.sky.top() + STONE_FROM,
        foe.feet.z,
      );
      let under = off <= near && foe.feet.y < from.y;
      if falls && under && self.pauses[STONES] == 0 {
        self.pauses[STONES] = spares;
        news.push(FightEvent::Hurt {
          points,
          kind: DamageType::FallingBlock,
          from,
        });
      }
    }
    let rules =
      matches!(now.story.act, DragonAct::Coming | DragonAct::Circling);
    let (near, back, up, rests) = WIND;
    let away = foe.eye - her.at;
    if rules
      && self.pass.is_none()
      && foe.inside.is_none()
      && away.length() < near
      && self.pauses[WINDS] == 0
    {
      self.pauses[WINDS] = rests;
      let away = level(away).unwrap_or(-her.course.way) * back;
      news.push(FightEvent::Flap);
      news.push(FightEvent::Throw(away + Vec3::new(0.0, up, 0.0)));
    }
  }

  /// Her heart flinches from a blade that has missed it.
  fn flinch(&mut self) {
    if let Some(her) = &mut self.her {
      her.flinch();
    }
  }
}

/// Where on its way in the tick, from where to where, an arrow first meets
/// her, and whether that is her open heart. `open` says whether it is open.
/// It is asked as she sees it: she stands still, as she is at the end of the
/// tick.
fn met_by(
  her: &Dragon,
  arrow: (Vec3, Vec3),
  open: bool,
) -> Option<(f64, bool)> {
  let way = (arrow.0 + (her.at - her.before), arrow.1);
  let from_before = (way.0 - her.at).dot(her.ahead()) > 0.0;
  let heart = if open && from_before {
    enters(way, her.at, BALL)
  } else {
    None
  };
  let mut first: Option<f64> = None;
  let mut meet = |at: Vec3, reach: f64| {
    let share = enters(way, at, reach);
    if let Some(share) = share {
      first = Some(first.map_or(share, |known| known.min(share)));
    }
  };
  for (at, reach) in her.frame.balls() {
    meet(at, reach);
  }
  if !open {
    let (up, ahead, reach) = BREAST;
    let at = her.frame.body.at(Vec3::new(0.0, up, ahead));
    meet(at, reach * DragonFrame::UNIT);
  }
  match (heart, first) {
    (Some(heart), Some(ball)) if ball < heart => Some((ball, false)),
    (Some(heart), _) => Some((heart, true)),
    (None, ball) => ball.map(|share| (share, false)),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
