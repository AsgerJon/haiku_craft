//! Her fire in a tick (docs/dragon_design.md, 6.4; R645): when she spits,
//! where her fireballs burst, and the embers that they leave.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DamageType;
use haiku_core::{DragonAct, Tower, TowerStage, Vec3};

use super::{DragonFight, EMBERS};
use crate::dragon::embers::Embers;
use crate::dragon::fight_event::FightEvent;
use crate::dragon::fireball::{burst_harm, Fireball};
use crate::dragon::foe::Foe;
use crate::dragon::hunt::Hunt;
use crate::dragon::now::Now;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks for which she spares one who has just stepped out of a tower
/// (docs/dragon_design.md, 6.4).
const GRACE: u32 = 60;

/// She falls silent so many ticks before a crystal blows up (the same).
const SILENT: u32 = 100;

/// The points of embers, and for how many ticks he is spared then (the
/// same).
const BURNS: (f32, u32) = (2.0, 20);

/// How high over the ground a ball may burst and still leave embers on it,
/// in blocks (APPROX, R645).
const DROPS: f64 = 4.0;

/// The least points of a burst that are told (APPROX, R645).
const FELT: f32 = 0.5;

// Every figure here that is not marked as structural is our own (APPROX,
// R645), as docs/dragon_design.md has it in the places that are named.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonFight {
  /// One tick of her fire.
  pub(super) fn burn(
    &mut self,
    now: &Now<'_>,
    news: &mut Vec<FightEvent>,
  ) {
    self.breathe(now, news);
    let outside = now.foe.filter(|foe| foe.inside.is_none());
    let mut balls = std::mem::take(&mut self.balls);
    balls.retain_mut(|ball| match ball.tick(outside, now.land) {
      Some(at) => {
        self.burst(now, at, ball.breaks, news);
        false
      }
      None => !ball.is_over(),
    });
    self.balls = balls;
    self.embers.retain_mut(Embers::tick);
    let Some(foe) = outside.filter(|foe| !foe.peaceful) else {
      return;
    };
    let burnt = self.embers.iter().find_map(|glow| glow.burn(foe.feet));
    if let Some(from) = burnt.filter(|_| self.pauses[EMBERS] == 0) {
      let (points, spares) = BURNS;
      self.pauses[EMBERS] = spares;
      news.push(FightEvent::Hurt {
        points,
        kind: DamageType::Magic,
        from,
      });
    }
  }

  /// One of her fireballs leaves her jaw for him.
  pub(super) fn shoot(
    &mut self,
    foe: &Foe,
    breaks: bool,
    news: &mut Vec<FightEvent>,
  ) {
    let Some(her) = &self.her else {
      return;
    };
    let seed = self.rng.next_u64();
    let ball = Fireball::at_him(her.frame.snout(), foe, breaks, seed);
    self.balls.push(ball);
    news.push(FightEvent::Shoots);
  }

  /// She spits in phase one, or on a command.
  fn breathe(&mut self, now: &Now<'_>, news: &mut Vec<FightEvent>) {
    let (Some(foe), Some(her)) = (now.foe, &self.her) else {
      return;
    };
    let heart = her.at;
    if std::mem::take(&mut self.spits) {
      return self.shoot(foe, false, news);
    }
    if now.story.act != DragonAct::Circling {
      return;
    }
    let may = !foe.peaceful
      && self.outside >= GRACE
      && self.pass.is_none()
      && matches!(self.hunt, Hunt::Ring | Hunt::ToRuin(_))
      && !is_silent(&now.story.towers)
      && now.land.floor(foe.feet).is_some();
    let glasses = now.story.glasses_broken();
    let sees = || (now.land.free)(foe.eye, heart);
    if self.breath.tick(glasses, may, sees, &mut self.rng) {
      self.shoot(foe, false, news);
    }
  }

  /// A ball bursts at `at`: its fire hurts him if nothing stands between,
  /// and leaves embers on the ground.
  fn burst(
    &mut self,
    now: &Now<'_>,
    at: Vec3,
    breaks: bool,
    news: &mut Vec<FightEvent>,
  ) {
    news.push(FightEvent::Burst { at, breaks });
    let foe = now.foe.filter(|foe| foe.inside.is_none() && !foe.peaceful);
    if let Some(foe) = foe {
      let points = burst_harm(at, foe);
      if points >= FELT && (now.land.free)(foe.eye, at) {
        news.push(FightEvent::Hurt {
          points,
          kind: DamageType::Explosion,
          from: at,
        });
      }
    }
    let Some(floor) = now.land.floor(at) else {
      return;
    };
    if (-1.0..DROPS).contains(&(at.y - floor)) {
      let at = Vec3::new(at.x, floor, at.z);
      self.embers.push(Embers::new(at));
      news.push(FightEvent::Embers(at));
    }
  }
}

/// Whether she is silent: a crystal is about to blow up, or a ruin waits for
/// her.
fn is_silent(towers: &[Tower; 4]) -> bool {
  towers.iter().any(|tower| match tower.stage {
    TowerStage::Whole | TowerStage::Down => false,
    TowerStage::Broken => tower.clock + SILENT >= Tower::BLAST,
    TowerStage::Torn => true,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
