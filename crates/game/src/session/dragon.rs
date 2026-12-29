//! The fight with the dragon in the session: what she knows of the player,
//! and what the events of a tick do to him, to the land and to the record of
//! the story (docs/dragon_design.md, 6 to 8, 14.7 and 24.1; R640, R645,
//! R701).
//!
//! THE RECORD LEADS. The fight (`DragonFight`) knows no world and changes
//! nothing: it is given the record, him, the arrows of the tick and two
//! questions about the blocks, and tells what has happened. Nothing of it is
//! saved. After a load, a return and every command `resume_fight` puts her
//! where the record has her.
//!
//! NO THROW ENDS NEAR THE EDGE (`turned_in`), and a shield takes half of it.
//! No sound is played here and no light is drawn: the bars and the score
//! read `fight_news` and what `show_fight` has put into the picture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{DamageSource, DamageType};
use haiku_core::{
  mix64, BlockPos, DimensionId, DragonAct, DragonRecord, EntityId, Rng,
  TowerStage, Vec3,
};
use haiku_gen::StagePlan;
use haiku_mobs::{
  ArrowFate, DragonFight, DragonFrame, EndSight, FightEvent, Foe, Land,
  SkyField, SkyTower,
};
use haiku_player::PlayerInput;
use haiku_world::{
  Difficulty, Explosion, ExplosionInteraction, FluidMode,
};

use super::Session;
use crate::before_his_eyes::BeforeHisEyes;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dragon_op::DragonOp;
use crate::stage_throw::turned_in;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The points of a straight hit: past all health there is (section 6.5 of
/// the design; APPROX, R645).
const RAMS: f32 = 10_000.0;

/// What part of a throw is left behind a shield that has stopped the harm
/// that came with it (the same).
const SHIELDED: f64 = 0.5;

/// The power with which a fireball of phase two breaks blocks (section 12 of
/// the design; APPROX, R645).
const BREAKS: f32 = 2.5;

/// The lowest layer of the rock of the island. Who is lower is under it, and
/// she knows nothing of him (section 6.3 of the design).
const UNDER: f64 = 158.0;

/// Beside the island she loses him so many blocks under its ground (APPROX,
/// R645): he has fallen off the edge.
const FALLEN: f64 = 8.0;

/// How far the walls of a tower stand from its middle, for her who flies
/// round them, in blocks (section 5 of the design).
const WALLS: f64 = 12.0;

/// How far the island reaches from its middle on the mean, in blocks (the
/// same).
const RIM: f64 = 136.0;

/// The salt of her own stream of chance (R645).
const SALT: u64 = 0x4452_4147_4F4E_3435;

/// The reply to `dragon pass`. This and the seven that follow are own texts
/// (APPROX, R645).
const COMES_BY: &str = "She comes at you as soon as there is a way";

/// The reply to `dragon pass aside`.
const COMES_BESIDE: &str =
  "She comes by 4 blocks beside you as soon as there is a way";

/// The reply to `dragon fireball`.
const SPITS: &str = "She spits at you";

/// The reply to `dragon shades`.
const RUN_AGAIN: &str = "The Endermen stand there again, and see her";

/// The reply to all of them when she has blown up.
const NO_DRAGON: &str =
  "She is gone, and the stage with her: dragon reset brings both back";

/// The reply to what she does only as long as she flies round the stage.
const NOT_FLYING: &str =
  "She does not fly round the stage now: dragon phase one has her do it";

/// The reply to what she does to him, when he is not there.
const NOT_THERE: &str = "She sees nobody: stand on the stage first";

/// The reply to a sub-command that is none of the fight.
const NOT_THE_FIGHT: &str = "That is no part of the fight";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fight (R640, R645). Runtime only: the record of the story says where
/// it stands.
#[derive(Debug, Default)]
pub(super) struct DragonWatch {
  /// What has happened in it in this tick.
  news: Vec<FightEvent>,
  /// She and all that moves with her, while he is in the End and she lives.
  fight: Option<DragonFight>,
  /// Whether she was put where the record has her while he was not on the
  /// stage, so that nobody could say where he looks.
  alone: bool,
  /// How she lies before him in the end by hand.
  lies: BeforeHisEyes,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The stage as she sees it.
fn sky_field(plan: &StagePlan) -> SkyField {
  let BlockPos { x, y, z } = plan.middle();
  let towers = [0, 1, 2, 3].map(|tower| {
    let site = plan.tower(tower);
    let crystal = site.crystal();
    SkyTower {
      pit: site.floor().center() + Vec3::new(0.0, 0.5, 0.0),
      half: WALLS,
      seat: 0.5 * f64::from(crystal.lo[1] + crystal.hi[1] + 1),
    }
  });
  SkyField {
    middle: Vec3::new(f64::from(x), f64::from(y), f64::from(z)),
    rim: RIM,
    towers,
  }
}

/// The refusal of a command, with the reason.
fn refused(why: &str) -> CommandError {
  CommandError::Failed(why.to_owned())
}

// What she does in a tick, and what she knows.
impl Session {
  /// Tick step after the player, the entities and the explosions, and before
  /// the fights of the stronghold: she moves, and what has met in this tick
  /// is dealt with.
  ///
  /// Behind the loading screen and while an arrival waits she stands still,
  /// as the clocks of the story do.
  pub(super) fn tick_dragon(&mut self, input: &PlayerInput) {
    self.dragon.news.clear();
    if !self.dragon_lives() {
      self.dragon.fight = None;
      return;
    }
    if self.curtain || self.arrival.is_some() {
      return;
    }
    if self.dragon.fight.is_none() {
      self.resume_fight();
    }
    let foe = self.foe(input.attack);
    if let Some(foe) = &foe {
      self.meet_anew(foe);
    }
    let Some(mut fight) = self.dragon.fight.take() else {
      return;
    };
    let arrows = self.entities.flying_arrows();
    let plan = self.generator.stage_plan();
    let world = &self.world;
    let free = |from: Vec3, to: Vec3| {
      world.raycast(from, to, FluidMode::Ignore).is_none()
    };
    let ground = |x: i32, z: i32| plan.ground(x, z);
    let land = Land {
      free: &free,
      ground: &ground,
    };
    let story = &self.level.dragon;
    let (news, fates) = fight.tick(story, foe.as_ref(), &arrows, &land);
    let him = foe.as_ref().filter(|_| story.act == DragonAct::ByHand);
    if let (Some(foe), Some(pose)) = (him, fight.pose(1.0)) {
      let head = DragonFrame::of(&pose).skull.origin;
      let ahead = Vec3::from_angles(self.player.body.yaw, 0.0);
      let lies = &mut self.dragon.lies;
      let sets_out = lies.tick(story.clock, foe, ahead, head, &land);
      if let Some((snout, ticks)) = sets_out {
        fight.lie_before(snout, foe.eye, ticks);
      }
    }
    self.dragon.fight = Some(fight);
    for (id, fate) in fates {
      match fate {
        ArrowFate::Heart => {
          self.entities.remove(id);
        }
        ArrowFate::Rings { at, velocity } => {
          self.entities.turn_arrow(id, at, velocity);
        }
      }
    }
    self.deal_with(&news);
    self.dragon.news = news;
  }

  /// Puts her where the record of the story has her, after a load, a return,
  /// his waking on the stage and every command.
  ///
  /// Her end begins once more where she is put (`DragonRecord::opened`). One
  /// who has killed himself in the middle of it would wake to a clock that
  /// is past her cry or her smile, which are there once in a world.
  pub(super) fn resume_fight(&mut self) {
    self.dragon = DragonWatch::default();
    self.score.put_out_fire();
    if !self.dragon_lives() {
      return;
    }
    let story = &mut self.level.dragon;
    match story.act {
      DragonAct::ByArrows => story.clock = 0,
      DragonAct::ByHand => {
        story.clock = story.clock.min(DragonRecord::TO_HIM);
      }
      _ => {}
    }
    let foe = self.foe(false);
    let field = sky_field(&self.generator.stage_plan());
    // Not from the stream of the session, which others go by in the End.
    let seed = self.level.seed as u64 ^ self.world.game_time ^ SALT;
    let mut fight = DragonFight::begin(field, Rng::new(mix64(seed)));
    fight.settle(&self.level.dragon, foe.as_ref());
    self.dragon.alone = foe.is_none();
    self.dragon.fight = Some(fight);
  }

  /// Whether there is a fight at all: he is in the End, and she has not
  /// blown up.
  fn dragon_lives(&self) -> bool {
    self.dimension == DimensionId::End && self.level.dragon.stage_stands()
  }

  /// He is on the stage, on which nobody was when she was put there. In her
  /// end by hand, which waits for him, she comes to him from before his look
  /// (section 11.1 of the design), so it is done again now that he has one.
  /// In every other act she stays where she is.
  fn meet_anew(&mut self, foe: &Foe) {
    if !std::mem::take(&mut self.dragon.alone) {
      return;
    }
    let story = &self.level.dragon;
    // Its clock runs since he is there, so one tick of it may be gone.
    let waited = story.clock <= DragonRecord::TO_HIM + 1;
    if story.act == DragonAct::ByHand && waited {
      if let Some(fight) = &mut self.dragon.fight {
        fight.settle(story, Some(foe));
      }
    }
  }

  /// What she knows of him in this tick, or `None` when there is nobody to
  /// fight: he is dead, away, a spectator or under the stage. `strikes` says
  /// whether he has struck in it.
  fn foe(&self, strikes: bool) -> Option<Foe> {
    if !self.is_on_stage() {
      return None;
    }
    let plan = self.generator.stage_plan();
    let (player, body) = (&self.player, &self.player.body);
    let cell = BlockPos::containing(body.pos);
    let lowest = if plan.ground(cell.x, cell.z).is_some() {
      UNDER
    } else {
      f64::from(StagePlan::TOP + 1) - FALLEN
    };
    if body.pos.y < lowest {
      return None;
    }
    let (eye, look) = (player.eye_pos(), player.look());
    let reach = player.entity_reach();
    let hand = eye + look * reach;
    let block = self.world.raycast(eye, hand, FluidMode::Ignore);
    let towers = &self.level.dragon.towers;
    let inside = (0..towers.len()).find(|&tower| {
      let stage = towers[tower].stage;
      let stands = matches!(stage, TowerStage::Whole | TowerStage::Broken);
      stands && plan.tower(tower).body().contains(cell)
    });
    Some(Foe {
      before: body.prev_pos,
      feet: body.pos,
      eye,
      look,
      reach,
      inside,
      swings: strikes,
      blocked_at: block.map(|hit| (hit.point - eye).length()),
      peaceful: self.world.difficulty == Difficulty::Peaceful,
    })
  }
}

// What her events do.
impl Session {
  /// Lets happen what the fight tells of a tick, in its order. A throw comes
  /// right after the harm that it belongs to, so a shield that has stopped
  /// the one takes half of the other.
  fn deal_with(&mut self, news: &[FightEvent]) {
    let mut stopped = false;
    for event in news {
      let shielded = std::mem::take(&mut stopped);
      match *event {
        FightEvent::Blow { tower, side, .. } => {
          let tower = usize::from(tower);
          if self.level.dragon.strike_tower(tower, side).is_some() {
            // The ruin is down.
            self.begin_save();
          }
        }
        FightEvent::HeartStruck { by_hand, .. } => {
          if self.level.dragon.strike_heart(by_hand).is_some() {
            // From the deciding hit on nothing hurts him (section 8 of the
            // design). The story says so anew in each tick.
            self.player.spared = true;
            self.dragon.lies = BeforeHisEyes::default();
            self.begin_save();
          }
        }
        // In a peaceful game she only throws him.
        FightEvent::Rammed { from }
          if self.world.difficulty != Difficulty::Peaceful =>
        {
          self.hurt_by_her(RAMS, DamageType::Rammed, from);
        }
        FightEvent::Hurt { points, kind, from } => {
          stopped = self.hurt_by_her(points, kind, from);
        }
        FightEvent::Throw(speed) if shielded => {
          self.throw_him(speed * SHIELDED);
        }
        FightEvent::Throw(speed) => self.throw_him(speed),
        FightEvent::Burst { at, breaks: true } => self.break_ground(at),
        FightEvent::Rammed { .. }
        | FightEvent::Burst { .. }
        | FightEvent::Flap
        | FightEvent::Growl
        | FightEvent::Roar
        | FightEvent::Shoots
        | FightEvent::Rings(_)
        | FightEvent::Embers(_)
        | FightEvent::TiredArm(_)
        | FightEvent::ShadeScreams(_)
        | FightEvent::ShadeLeaps(_) => {}
      }
    }
  }

  /// Hurts him with `points` of the kind `kind` that come from `from`, for
  /// which she has to answer, so that the difficulty counts as the kind has
  /// it. Returns whether his shield has stopped it.
  fn hurt_by_her(
    &mut self,
    points: f32,
    kind: DamageType,
    from: Vec3,
  ) -> bool {
    let source =
      DamageSource::new(kind).by(EntityId::DRAGON, false).at(from);
    self
      .player
      .hurt(&source, points, &mut self.world, &mut self.rng)
      .blocked
  }

  /// Throws him with `speed`, out of a boat too, but neither over the edge
  /// nor into a gate. One who flies is not turned, since he does not come
  /// down where the throw ends. The dead lie still.
  fn throw_him(&mut self, speed: Vec3) {
    if self.player.dead {
      return;
    }
    self.player.leave_boat(&self.world);
    let flies = self.player.is_gliding() || self.player.abilities.flying;
    let plan = self.generator.stage_plan();
    let body = &mut self.player.body;
    body.velocity = if flies {
      speed
    } else {
      turned_in(body.pos, speed, &plan)
    };
    body.on_ground = false;
  }

  /// A fireball of phase two breaks the blocks round `at`, unless the rules
  /// of the world forbid it to creatures. What its fire does to him the
  /// fight has told already.
  fn break_ground(&mut self, at: Vec3) {
    let rules = &self.world.rules;
    let interaction = match (rules.mob_griefing, rules.mob_explosion_decay) {
      (false, _) => ExplosionInteraction::Keep,
      (true, false) => ExplosionInteraction::Destroy,
      (true, true) => ExplosionInteraction::DestroyWithDecay,
    };
    let source = DamageSource::new(DamageType::Explosion)
      .by(EntityId::DRAGON, false)
      .at(at);
    let plan = self.world.plan_explosion(Explosion {
      center: at,
      radius: BREAKS,
      fire: false,
      interaction,
      source,
    });
    self.break_up(plan);
  }
}

// What the picture, the sounds, the bars and the clocks ask for.
impl Session {
  /// Her head in the frame `partial` of the way to the next tick, from which
  /// she sounds (`voice_of`). `None` when she is not there.
  pub(super) fn dragon_head(&self, partial: f32) -> Option<Vec3> {
    let fight = self.dragon.fight.as_ref()?;
    let pose = fight.pose(f64::from(partial))?;
    Some(DragonFrame::of(&pose).skull.origin)
  }

  /// Whether he sees her as she lies before him, or she has waited long
  /// enough, for the clock of the end by hand.
  pub(super) fn sees_her(&self) -> bool {
    self.dragon.lies.sees_her()
  }

  /// Puts her, her fireballs and the figures of the island into `sight` as
  /// they are `partial` of the way to the next tick.
  pub(super) fn show_fight(&self, sight: &mut EndSight, partial: f32) {
    let Some(fight) = &self.dragon.fight else {
      return;
    };
    let partial = f64::from(partial);
    sight.dragon = fight.pose(partial);
    sight.shades = fight.shades(partial);
    sight.balls = fight.balls(partial);
  }

  /// What has happened in the fight in this tick, for the bars and the
  /// score.
  pub(super) fn fight_news(&self) -> &[FightEvent] {
    &self.dragon.news
  }

  /// The ticks until she passes him, while a pass is on its way.
  pub(super) fn passes_in(&self) -> Option<u32> {
    self.dragon.fight.as_ref()?.passes_in()
  }

  /// Whether her heart lies open, for the tests.
  #[cfg(test)]
  pub(super) fn heart_open(&self) -> bool {
    let fight = self.dragon.fight.as_ref();
    fight.is_some_and(DragonFight::heart_open)
  }

  /// How far his arm has rested, 0 to 1, while she passes him, and `None` at
  /// any other time. The HUD shows it (`HudState::arm` of haiku_render).
  pub fn arm_rest(&self) -> Option<f32> {
    self.dragon.fight.as_ref()?.arm_rest()
  }

  /// The part of the command `dragon` that belongs to the fight
  /// (`dragon_command`): one pass, one fireball, the Endermen again.
  ///
  /// # Errors
  ///
  /// `Failed` when the stage is gone, for a pass while she does not fly
  /// round it, for a fireball while she is not there or sees nobody, and
  /// for a sub-command that is none of the fight.
  pub(super) fn fight_command(
    &mut self,
    op: DragonOp,
  ) -> Result<CommandOutput, CommandError> {
    if self.dragon.fight.is_none() {
      self.resume_fight();
    }
    let act = self.level.dragon.act;
    let is_seen = self.foe(false).is_some();
    let flies = matches!(act, DragonAct::Circling | DragonAct::Angry);
    let Some(fight) = &mut self.dragon.fight else {
      return Err(refused(NO_DRAGON));
    };
    let told = match op {
      DragonOp::Pass { .. } | DragonOp::Fireball if !flies => {
        return Err(refused(NOT_FLYING));
      }
      DragonOp::Pass { .. } | DragonOp::Fireball if !is_seen => {
        return Err(refused(NOT_THERE));
      }
      DragonOp::Pass { aside } => {
        fight.practise(aside);
        if aside {
          COMES_BESIDE
        } else {
          COMES_BY
        }
      }
      DragonOp::Fireball => {
        fight.spit();
        SPITS
      }
      DragonOp::Shades => {
        fight.call_shades();
        RUN_AGAIN
      }
      _ => return Err(refused(NOT_THE_FIGHT)),
    };
    Ok(CommandOutput::line(told.to_owned()))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, ItemKind, ItemUse, RockKind};
  use haiku_core::{segment_gap, Tower};
  use haiku_items::{Hand, ItemStack};
  use haiku_player::{GameMode, ItemUseState};
  use haiku_world::SetBlockFlags;

  use super::super::fight_fixture::{
    fight_tick, lay_ground, on_the_stage, spot,
  };
  use super::super::stronghold_fixture::{reopen, scratch, stand};
  use super::*;

  /// The way of her heart in a tick, from where to where.
  type Way = (Vec3, Vec3);

  /// The ticks of her way behind him that `ways_of` tells too.
  const BEHIND: usize = 10;

  /// He does nothing and looks west, over the open middle of the stage.
  const STILL: PlayerInput = PlayerInput {
    forward: 0.0,
    strafe: 0.0,
    jump: false,
    sneak: false,
    sprint: false,
    yaw: 90.0,
    pitch: 0.0,
    attack: false,
    mine: false,
    use_item: false,
    use_held: false,
    use_repeat: None,
    pick_block: false,
    hotbar: None,
    drop: None,
    swap_hands: false,
    toggle_flight: false,
  };

  /// The ways of her heart in the ticks that come, until she has passed him:
  /// her line is fixed, so they are those of a copy of the fight.
  fn ways_of(session: &Session) -> Vec<Way> {
    let fight = session.dragon.fight.as_ref();
    let mut fight = fight.expect("she is there").clone();
    let left = fight.passes_in().expect("she has roared") as usize;
    let plan = session.generator.stage_plan();
    let free = |_: Vec3, _: Vec3| true;
    let ground = |x: i32, z: i32| plan.ground(x, z);
    let land = Land {
      free: &free,
      ground: &ground,
    };
    let mut ways = Vec::new();
    for _ in 0..left + BEHIND {
      fight.tick(&session.level.dragon, None, &[], &land);
      let heart = |partial: f64| {
        fight.pose(partial).expect("she is there").heart
      };
      ways.push((heart(0.0), heart(1.0)));
    }
    ways
  }

  /// Has phase two begin anew for one who stands at `spot`, whole and with
  /// empty hands, when `lost` parts of her heart are gone, and waits until
  /// she roars. Gives the ways of her heart from then on.
  fn until_she_roars(session: &mut Session, lost: u8) -> Vec<Way> {
    let story = &mut session.level.dragon;
    story.act = DragonAct::Angry;
    story.clock = 0;
    story.hearts = DragonRecord::HEARTS - lost;
    session.world.difficulty = Difficulty::Normal;
    session.player.set_game_mode(GameMode::Survival);
    session.player.revive(&session.world);
    for hand in [Hand::Main, Hand::Off] {
      *session.player.inventory.hand_mut(hand) = None;
    }
    let feet = spot(session);
    stand(session, feet);
    session.resume_fight();
    for _ in 0..3_000 {
      fight_tick(session, &STILL);
      if session.fight_news().contains(&FightEvent::Roar) {
        return ways_of(session);
      }
    }
    panic!("she never comes at him");
  }

  /// Runs the ticks of `ways` until something other than a beat of her wings
  /// is told, and gives what it is with the number of that tick. `deed` is
  /// asked before each tick, by its number, for what he does in it.
  fn meet(
    session: &mut Session,
    ways: &[Way],
    mut deed: impl FnMut(&mut Session, usize) -> PlayerInput,
  ) -> (usize, Vec<FightEvent>) {
    for tick in 0..ways.len() {
      let input = deed(session, tick);
      fight_tick(session, &input);
      let news: Vec<FightEvent> = session
        .fight_news()
        .iter()
        .copied()
        .filter(|event| *event != FightEvent::Flap)
        .collect();
      if !news.is_empty() {
        return (tick, news);
      }
    }
    panic!("she passes and nothing happens");
  }

  /// The level way that she flies in `way`, 1 long.
  fn along(way: Way) -> Vec3 {
    let on = way.1 - way.0;
    Vec3::new(on.x, 0.0, on.z).normalized()
  }

  /// How near her heart comes on `ways` to the body of one who stands at
  /// `feet`.
  fn least(ways: &[Way], feet: Vec3) -> f64 {
    let up = |by: f64| feet + Vec3::new(0.0, by, 0.0);
    let body = (up(0.3), up(1.5));
    let gaps = ways.iter().map(|way| segment_gap(*way, body).0);
    gaps.fold(f64::INFINITY, f64::min)
  }

  /// The place beside `feet` to whose body her heart comes as near as `gap`.
  fn beside(ways: &[Way], feet: Vec3, gap: f64) -> Vec3 {
    let way = along(ways[ways.len() - BEHIND - 1]);
    let left = Vec3::new(way.z, 0.0, -way.x);
    let (mut near, mut far) = (0.0, 12.0);
    for _ in 0..60 {
      let half = 0.5 * (near + far);
      if least(ways, feet + left * half) < gap {
        near = half;
      } else {
        far = half;
      }
    }
    feet + left * far
  }

  /// Shoots an arrow of his whose middle is at `from`.
  fn shoot(session: &mut Session, from: Vec3, velocity: Vec3) -> EntityId {
    let feet = from - Vec3::new(0.0, 0.25, 0.0);
    let owner = Some(EntityId::PLAYER);
    session.entities.shoot_arrow(feet, velocity, false, owner)
  }

  /// The input of one who looks along `way`.
  fn looks(way: Vec3) -> PlayerInput {
    let way = way.normalized();
    PlayerInput {
      yaw: (-way.x).atan2(way.z).to_degrees() as f32,
      pitch: (-way.y).asin().to_degrees() as f32,
      ..STILL
    }
  }

  /// Whether `event` is the harm of a brush.
  fn is_brush(event: &FightEvent) -> bool {
    matches!(event, FightEvent::Hurt { points, .. } if *points == 4.0)
  }

  /// Runs the rest of the pass and some more, and checks that it does him no
  /// harm.
  fn nothing_more(session: &mut Session, health: f32) {
    for _ in 0..40 {
      fight_tick(session, &STILL);
      let harm = session.fight_news().iter().any(|event| {
        matches!(event, FightEvent::Hurt { .. } | FightEvent::Rammed { .. })
      });
      assert!(!harm, "{:?}", session.fight_news());
    }
    assert!(session.player.health >= health && !session.player.dead);
  }

  #[test]
  fn r701_at_3_09_she_kills_and_at_3_11_she_brushes() {
    let dir = scratch("r645_hits");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let ways = until_she_roars(&mut session, 0);
    let feet = beside(&ways, spot(&session), 3.09);
    stand(&mut session, feet);
    let (_, news) = meet(&mut session, &ways, |_, _| STILL);
    assert!(matches!(
      news[..],
      [FightEvent::Rammed { .. }, FightEvent::Throw(_)]
    ));
    assert!(session.player.dead);
    // The dead lie still, and she has no foe any more.
    assert_eq!(session.player.body.velocity.horizontal_length(), 0.0);
    fight_tick(&mut session, &STILL);
    assert!(session.foe(false).is_none());

    let ways = until_she_roars(&mut session, 0);
    let feet = beside(&ways, spot(&session), 3.11);
    stand(&mut session, feet);
    let (_, news) = meet(&mut session, &ways, |_, _| STILL);
    let [FightEvent::Hurt { points, .. }, FightEvent::Throw(speed)] =
      news[..]
    else {
      panic!("{news:?}");
    };
    assert_eq!((points, session.player.health), (4.0, 16.0));
    assert_eq!(session.player.body.velocity, speed);
    assert!((speed.horizontal_length() - 2.4).abs() < 1e-9);
    assert_eq!(speed.y, 1.1);
    nothing_more(&mut session, 16.0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_who_survives_a_straight_hit_is_thrown() {
    let dir = scratch("r645_survivors");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    // What saves him, and the health that he has then.
    type Saved = (fn(&mut Session), f32);
    let cases: [Saved; 3] = [
      (|s| s.player.set_game_mode(GameMode::Creative), 20.0),
      (|s| s.world.difficulty = Difficulty::Peaceful, 20.0),
      (
        |s| {
          let kind = ItemKind::TotemOfUndying;
          let totem = ItemStack::of(kind, 1, Content::get());
          *s.player.inventory.hand_mut(Hand::Off) = Some(totem);
        },
        1.0,
      ),
    ];
    for (number, (spares, health)) in cases.into_iter().enumerate() {
      let ways = until_she_roars(&mut session, 0);
      spares(&mut session);
      let (_, news) = meet(&mut session, &ways, |_, _| STILL);
      let [FightEvent::Rammed { .. }, FightEvent::Throw(speed)] = news[..]
      else {
        panic!("case {number}: {news:?}");
      };
      assert!(!session.player.dead, "case {number}");
      assert_eq!(session.player.health, health, "case {number}");
      assert_eq!(session.player.body.velocity, speed, "case {number}");
      assert_eq!(session.level.dragon.act, DragonAct::Angry);
    }
    // The totem is used up.
    assert!(session.player.inventory.hand(Hand::Off).is_none());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_a_shield_takes_the_brush_and_half_of_the_throw() {
    let dir = scratch("r645_shield");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let c = Content::get();
    // Toward her as she comes, and with his back to her.
    for (toward, health, share) in [(-1.0, 20.0, 0.5), (1.0, 16.0, 1.0)] {
      let ways = until_she_roars(&mut session, 0);
      let feet = beside(&ways, spot(&session), 5.5);
      stand(&mut session, feet);
      let shield = ItemStack::of(ItemKind::Shield, 1, c);
      *session.player.inventory.hand_mut(Hand::Off) = Some(shield);
      session.player.using = Some(ItemUseState {
        hand: Hand::Off,
        item: c.items.id(ItemKind::Shield),
        ticks: 0,
        kind: ItemUse::Block,
      });
      let holds = PlayerInput {
        use_held: true,
        ..looks(along(ways[0]) * toward)
      };
      let (_, news) = meet(&mut session, &ways, |_, _| holds);
      assert!(session.player.using.is_some(), "he holds it still");
      let [FightEvent::Hurt { .. }, FightEvent::Throw(speed)] = news[..]
      else {
        panic!("{news:?}");
      };
      assert_eq!(session.player.health, health);
      assert_eq!(session.player.body.velocity, speed * share);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_an_arrow_in_the_tick_of_the_hit_saves_him() {
    let dir = scratch("r645_tie");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    for (lost, act) in [(0, DragonAct::Angry), (5, DragonAct::ByArrows)] {
      let ways = until_she_roars(&mut session, lost);
      let feet = spot(&session);
      let hits = ways
        .iter()
        .position(|way| least(&[*way], feet) <= 3.1)
        .expect("she comes straight at him");
      let mut arrow = None;
      let (tick, news) = meet(&mut session, &ways, |session, tick| {
        if tick == hits {
          // From just before him to where her heart is.
          let (heart, over) = ways[tick];
          let to_her = along(ways[tick]) * -0.8;
          let from = Vec3::new(feet.x, over.y, feet.z) + to_her;
          let way = (heart - from).normalized() * 3.0;
          arrow = Some(shoot(session, from, way));
        }
        STILL
      });
      assert_eq!(tick, hits);
      let struck = matches!(
        news[..],
        [FightEvent::HeartStruck { by_hand: false, .. }]
      );
      assert!(struck, "{news:?}");
      let arrow = arrow.expect("he has shot");
      assert!(session.entities.get(arrow).is_none(), "it is used up");
      assert_eq!(session.level.dragon.hearts, 5 - lost);
      assert_eq!(session.level.dragon.act, act);
      assert_eq!(session.player.spared, lost == 5);
      nothing_more(&mut session, 20.0);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_an_arrow_strikes_her_heart_before_a_wall_behind_it() {
    let dir = scratch("r645_wall");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let ways = until_she_roars(&mut session, 0);
    // 13 ticks before she is there, out of her way: she swerves.
    let shot = ways.len() - BEHIND - 14;
    let (before, heart) = ways[shot];
    let on = (heart - before).normalized();
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let (tick, news) = meet(&mut session, &ways, |session, tick| {
      if tick != shot {
        return STILL;
      }
      // A wall across her way, as near behind her heart as blocks can be.
      let middle = BlockPos::containing(heart - on * 2.1);
      for n in 0..343 {
        let (x, y, z) = (n % 7 - 3, n / 49 - 3, n / 7 % 7 - 3);
        let cell = middle.add(x, y, z);
        let off = cell.center() - heart;
        let behind = -off.dot(on);
        let aside = (off + on * behind).length();
        let in_wall = (1.2..3.2).contains(&behind) && aside < 2.0;
        if in_wall && cell.y > StagePlan::TOP {
          session
            .world
            .set_block(cell, stone, SetBlockFlags::RAW)
            .expect("the chunk is loaded");
        }
      }
      let (from, way) = (heart + on * 0.8, on * -3.0);
      let hit = session.world.raycast(from, from + way, FluidMode::Ignore);
      let stops = hit.expect("the wall is in its way").point;
      assert!((stops - heart).length() < 2.6, "{stops:?}");
      shoot(session, from, way);
      STILL
    });
    assert_eq!(tick, shot);
    assert!(matches!(news[..], [FightEvent::HeartStruck { .. }]));
    assert_eq!(session.level.dragon.hearts, 5);
    nothing_more(&mut session, 20.0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_one_arrow_counts_in_a_pass_and_the_others_fall_down() {
    let dir = scratch("r645_one_arrow");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let ways = until_she_roars(&mut session, 0);
    let shot = ways.len() - BEHIND - 14;
    let (before, heart) = ways[shot];
    let on = (heart - before).normalized();
    let mut arrows = Vec::new();
    let (tick, news) = meet(&mut session, &ways, |session, tick| {
      if tick == shot {
        for far in [3.0, 3.6] {
          arrows.push(shoot(session, heart + on * far, on * -3.0));
        }
      }
      STILL
    });
    assert_eq!(tick, shot);
    assert!(
      matches!(
        news[..],
        [FightEvent::HeartStruck { .. }, FightEvent::Rings(_)]
      ),
      "{news:?}"
    );
    assert_eq!(session.level.dragon.hearts, 5);
    assert!(session.entities.get(arrows[0]).is_none());
    let rung = session.entities.get(arrows[1]).expect("it falls down");
    assert!(rung.body.velocity.dot(on) > 0.4, "it comes back a little");
    nothing_more(&mut session, 20.0);
    assert_eq!(session.level.dragon.hearts, 5);

    // The arrow of a dead man counts nowhere.
    let ways = until_she_roars(&mut session, 0);
    let shot = ways.len() - BEHIND - 14;
    let (before, heart) = ways[shot];
    let on = (heart - before).normalized();
    session.player.dead = true;
    let (tick, news) = meet(&mut session, &ways, |session, tick| {
      if tick == shot {
        shoot(session, heart + on * 1.5, on * -3.0);
      }
      STILL
    });
    assert_eq!(tick, shot);
    assert!(matches!(news[..], [FightEvent::Rings(_)]), "{news:?}");
    assert_eq!(session.level.dragon.hearts, 6);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// He looks at her as she comes and strikes in the ticks `before` the one
  /// in which her open breast is in his reach. Gives what is told first, and
  /// his look.
  fn strikes(
    session: &mut Session,
    before: &[usize],
  ) -> (Vec<FightEvent>, PlayerInput) {
    let ways = until_she_roars(session, 0);
    let eye = spot(session) + Vec3::new(0.0, 1.62, 0.0);
    let there = ways
      .iter()
      .position(|way| (way.1 - eye).length() <= 5.9)
      .expect("she comes to him");
    let look = looks(ways[there].1 - eye);
    let (_, news) = meet(session, &ways, |_, tick| PlayerInput {
      attack: before.iter().any(|ticks| tick + ticks == there),
      ..look
    });
    (news, look)
  }

  #[test]
  fn r645_one_blow_of_a_rested_arm_ends_it_and_a_tired_one_rings() {
    let dir = scratch("r645_blow");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let (news, look) = strikes(&mut session, &[8, 0]);
    assert!(matches!(news[..], [FightEvent::TiredArm(_)]), "{news:?}");
    // He lives, brushed and thrown, however straight she comes.
    let mut brushed = false;
    for _ in 0..10 {
      fight_tick(&mut session, &look);
      brushed |= session.fight_news().iter().any(is_brush);
    }
    assert!(brushed && !session.player.dead);
    assert_eq!(session.level.dragon.act, DragonAct::Angry);
    assert_eq!(session.level.dragon.hearts, 6);

    let (news, look) = strikes(&mut session, &[0]);
    let [struck, FightEvent::Throw(speed)] = news[..] else {
      panic!("{news:?}");
    };
    assert!(matches!(
      struck,
      FightEvent::HeartStruck { by_hand: true, .. }
    ));
    assert_eq!(session.level.dragon.act, DragonAct::ByHand);
    assert_eq!(session.level.dragon.hearts, 0);
    assert!(session.player.spared && !session.player.dead);
    assert!(session.is_saving(), "it is written down at once");
    assert_eq!(session.player.body.velocity, speed);
    assert!((speed.horizontal_length() - 2.6).abs() < 1e-9);
    assert_eq!(speed.y, 1.0);

    // Her end, to the explosion: he looks on and is not hurt.
    let level = PlayerInput {
      pitch: 0.0,
      attack: false,
      ..look
    };
    for clock in 1..DragonRecord::BY_HAND {
      fight_tick(&mut session, &level);
      let story = &session.level.dragon;
      assert_eq!((story.act, story.clock), (DragonAct::ByHand, clock));
      let sight = session.end_sight(1.0).expect("it is the End");
      let pose = sight.dragon.expect("she is there");
      if clock >= 75 {
        // She lies before his eyes, and her face is turned to his.
        let eye = session.player.eye_pos();
        let to_her = DragonFrame::of(&pose).snout() - eye;
        let far = to_her.length();
        assert!(far < 7.5, "{far} blocks from his eye at {clock}");
        let ahead = Vec3::from_angles(level.yaw, 0.0);
        assert!(to_her.dot(ahead) > 0.0, "{to_her:?}");
        assert!(pose.ahead.dot(ahead) < -0.8, "{:?}", pose.ahead);
      }
    }
    assert_eq!(session.player.health, 20.0);
    fight_tick(&mut session, &level);
    assert_eq!(session.level.dragon.act, DragonAct::Falling);
    assert!(session.dragon.fight.is_none(), "the fight is over");
    let sight = session.end_sight(1.0).expect("it is the End");
    assert!(sight.dragon.is_none() && sight.balls.is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_by_arrows_she_dies_over_the_middle_and_nothing_hurts_him() {
    let dir = scratch("r645_by_arrows");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let ways = until_she_roars(&mut session, 5);
    let shot = ways.len() - BEHIND - 14;
    let (before, heart) = ways[shot];
    let on = (heart - before).normalized();
    meet(&mut session, &ways, |session, tick| {
      if tick == shot {
        shoot(session, heart + on * 1.5, on * -3.0);
      }
      STILL
    });
    let middle = session.generator.stage_plan().middle();
    let mut highest = 0.0_f64;
    for clock in 1..DragonRecord::BY_ARROWS {
      fight_tick(&mut session, &STILL);
      let story = &session.level.dragon;
      assert_eq!((story.act, story.clock), (DragonAct::ByArrows, clock));
      let head = session.dragon_head(1.0).expect("she dies slowly");
      let fight = session.dragon.fight.as_ref().expect("she is there");
      let pose = fight.pose(1.0).expect("she is there");
      assert!((head - pose.heart).length() < 21.0, "at {clock}");
      highest = highest.max(pose.heart.y - f64::from(StagePlan::TOP));
      if clock >= 160 {
        let x = pose.heart.x - f64::from(middle.x);
        let z = pose.heart.z - f64::from(middle.z);
        assert!(x.hypot(z) < 1e-6, "over the middle at {clock}");
      }
    }
    assert!((80.9..81.01).contains(&highest), "{highest} layers up");
    assert_eq!(session.player.health, 20.0);
    fight_tick(&mut session, &STILL);
    assert_eq!(session.level.dragon.act, DragonAct::Falling);
    assert_eq!(session.dragon_head(1.0), None);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// Runs her end by hand from 44 on, with a look that `him` gives for each
  /// tick by its clock, until she blows up. Gives the ticks that it takes
  /// and the places of her heart from the clock 100 on.
  fn yields(
    session: &mut Session,
    him: impl Fn(u32) -> PlayerInput,
  ) -> (u32, Vec<Vec3>) {
    let story = &mut session.level.dragon;
    story.act = DragonAct::ByHand;
    story.clock = DragonRecord::TO_HIM;
    story.hearts = 0;
    let feet = spot(session);
    stand(session, feet);
    session.resume_fight();
    let mut places = Vec::new();
    for tick in 1..1_000 {
      let clock = session.level.dragon.clock;
      fight_tick(session, &him(clock));
      if session.level.dragon.act == DragonAct::Falling {
        return (tick, places);
      }
      if session.level.dragon.clock >= 100 {
        let fight = session.dragon.fight.as_ref().expect("she lies there");
        places.push(fight.pose(1.0).expect("she lies there").heart);
      }
    }
    panic!("the clock of her end stands still for ever");
  }

  #[test]
  fn r645_the_clock_of_the_smile_waits_for_his_look_100_ticks_at_most() {
    let dir = scratch("r645_smile");
    let mut session = on_the_stage(&dir, DragonAct::ByHand);
    let all = DragonRecord::BY_HAND - DragonRecord::TO_HIM;
    // He looks at her: no tick is lost.
    let (ticks, _) = yields(&mut session, |_| STILL);
    assert_eq!(ticks, all);
    // He looks at the sky: she waits, lies still, and goes on in the end.
    let sky = PlayerInput {
      pitch: -90.0,
      ..STILL
    };
    let (ticks, places) = yields(&mut session, |_| sky);
    assert_eq!(ticks, all + 99);
    assert!(places.iter().all(|at| *at == places[0]), "she lies still");
    // He turns away for good: after 40 ticks she comes round him, once, and
    // goes on when he has seen her for 5.
    let east = PlayerInput {
      yaw: 270.0,
      ..STILL
    };
    let him = |clock: u32| if clock < 120 { STILL } else { east };
    let (ticks, places) = yields(&mut session, him);
    assert_eq!(ticks, all + 39 + 40 + 5);
    let (first, last) = (places[0], places[places.len() - 1]);
    let feet = spot(&session);
    assert!(first.x < feet.x - 6.0 && last.x > feet.x + 6.0);
    let round = |at: &Vec3| (*at - feet).horizontal_length() > 15.0;
    assert!(places.iter().all(round), "she does not go over him");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_her_end_begins_before_his_look_when_he_comes_back_to_it() {
    let dir = scratch("r645_waits");
    let mut session = on_the_stage(&dir, DragonAct::ByHand);
    session.level.dragon.clock = DragonRecord::TO_HIM;
    // He was not there when the End was opened.
    stand(&mut session, Vec3::new(0.0, 60.0, 0.0));
    session.resume_fight();
    session.tick_dragon(&STILL);
    let far = session.dragon_head(1.0).expect("she lies there");
    let feet = spot(&session);
    stand(&mut session, feet);
    fight_tick(&mut session, &STILL);
    let near = session.dragon_head(1.0).expect("she lies there");
    // He looks west, and she comes from 45 blocks before him.
    let off = feet - near;
    assert!(off.z.abs() < 3.0 && (20.0..46.0).contains(&off.x), "{off:?}");
    assert!((far - feet).length() > 30.0, "{far:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_her_end_begins_anew_for_one_who_wakes_in_the_middle_of_it() {
    let dir = scratch("r645_wakes");
    let mut session = on_the_stage(&dir, DragonAct::ByHand);
    for (act, clock, begins) in [
      (DragonAct::ByHand, 200, DragonRecord::TO_HIM),
      (DragonAct::ByHand, 0, 0),
      (DragonAct::ByArrows, 200, 0),
      (DragonAct::LockBreaks, 30, 30),
    ] {
      session.level.dragon.act = act;
      session.level.dragon.clock = clock;
      session.resume_fight();
      assert_eq!(session.level.dragon.clock, begins, "{act:?} {clock}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_each_act_goes_on_after_a_load() {
    let dir = scratch("r645_loads");
    let mut session = on_the_stage(&dir, DragonAct::Coming);
    for (act, clock, hearts) in [
      (DragonAct::Unmet, 0, 6),
      (DragonAct::Coming, 100, 6),
      (DragonAct::Circling, 0, 6),
      (DragonAct::LockBreaks, 30, 6),
      (DragonAct::Angry, 0, 3),
      (DragonAct::ByArrows, 100, 0),
      (DragonAct::ByHand, 200, 0),
    ] {
      let story = &mut session.level.dragon;
      story.act = act;
      story.clock = clock;
      story.hearts = hearts;
      let flies = act < DragonAct::LockBreaks;
      let tower = if flies { Tower::default() } else { Tower::DOWN };
      story.towers = [tower; 4];
      session.close().expect("the world is saved");
      session = reopen(&dir);
      assert_eq!(session.dimension, DimensionId::End);
      session.world.rules.spawn_mobs = false;
      // What the story does when it is opened.
      session.level.dragon.opened();
      session.resume_fight();
      lay_ground(&mut session);
      let feet = spot(&session);
      stand(&mut session, feet);
      let begins = session.level.dragon.clone();
      for _ in 0..5 {
        fight_tick(&mut session, &STILL);
      }
      let story = &session.level.dragon;
      assert_eq!(story.hearts, hearts, "{act:?}");
      let sight = session.end_sight(0.5).expect("it is the End");
      if act == DragonAct::Unmet {
        // He is off the stone, so she comes, and the Endermen are there.
        assert_eq!(story.act, DragonAct::Coming);
        assert!(sight.shades.len() > 15, "{}", sight.shades.len());
        continue;
      }
      assert_eq!(story.act, act);
      let has_clock =
        !matches!(act, DragonAct::Circling | DragonAct::Angry);
      let ran = if has_clock { 5 } else { 0 };
      assert_eq!(story.clock, begins.clock + ran, "{act:?}");
      assert!(sight.dragon.is_some(), "{act:?}");
      assert!(sight.shades.is_empty(), "{act:?}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_she_knows_him_on_the_stage_alone_and_in_a_tower_as_inside() {
    let dir = scratch("r645_foe");
    let mut session = on_the_stage(&dir, DragonAct::Circling);
    let plan = session.generator.stage_plan();
    let ground = spot(&session);
    let foe = session.foe(true).expect("he stands there");
    assert_eq!((foe.feet, foe.inside), (ground, None));
    assert!(foe.swings && !foe.peaceful && foe.blocked_at.is_none());
    // In the hall, and the same place when the crystal has blown up.
    let hall = plan.tower(2).floor().center() + Vec3::new(3.0, 0.5, 3.0);
    stand(&mut session, hall);
    assert_eq!(session.foe(false).expect("in the hall").inside, Some(2));
    session.level.dragon.towers[2].stage = TowerStage::Torn;
    assert_eq!(session.foe(false).expect("in a ruin").inside, None);
    // Off the edge, and under the rock.
    let middle = plan.middle().center();
    let beside = middle + Vec3::new(150.0, -5.0, 0.0);
    stand(&mut session, beside);
    assert!(session.foe(false).is_some(), "he has just gone over it");
    stand(&mut session, beside - Vec3::new(0.0, 5.0, 0.0));
    assert!(session.foe(false).is_none(), "he has fallen off");
    stand(&mut session, middle - Vec3::new(0.0, 45.0, 0.0));
    assert!(session.foe(false).is_none(), "he is under the stage");
    stand(&mut session, ground);
    session.player.set_game_mode(GameMode::Spectator);
    assert!(session.foe(false).is_none(), "a spectator is not there");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_a_throw_at_the_edge_leads_inland_but_not_for_one_who_flies() {
    let dir = scratch("r645_edge");
    let mut session = on_the_stage(&dir, DragonAct::Circling);
    let middle = session.generator.stage_plan().middle().center();
    let edge = middle + Vec3::new(0.0, -0.5, -128.0);
    stand(&mut session, edge);
    let north = Vec3::new(0.0, 1.1, -2.4);
    session.throw_him(north);
    let speed = session.player.body.velocity;
    // Along the edge or inland: the shore of the stage is wide enough here
    // for a throw to the west.
    assert!(speed.z > -1e-9 && speed.y == 1.1, "{speed:?}");
    assert!((speed.length() - north.length()).abs() < 1e-9);
    assert!(!session.player.body.on_ground);
    session.player.set_game_mode(GameMode::Creative);
    session.player.abilities.flying = true;
    session.throw_him(north);
    assert_eq!(session.player.body.velocity, north);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_a_fireball_of_phase_two_breaks_the_ground_if_the_rules_let_it() {
    let dir = scratch("r645_ground");
    let mut session = on_the_stage(&dir, DragonAct::Angry);
    let feet = spot(&session) + Vec3::new(8.0, 0.0, 0.0);
    let under = BlockPos::containing(feet).add(0, -1, 0);
    let stone = session.world.block(under);
    session.world.rules.mob_griefing = false;
    let burst = |breaks: bool| FightEvent::Burst { at: feet, breaks };
    session.deal_with(&[burst(true)]);
    assert_eq!(session.world.block(under), stone);
    session.world.rules.mob_griefing = true;
    session.deal_with(&[burst(false)]);
    assert_eq!(session.world.block(under), stone, "none of phase one");
    session.deal_with(&[burst(true)]);
    assert_ne!(session.world.block(under), stone);
    // It is the fight that tells of his harm.
    assert_eq!(session.player.health, 20.0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_six_blows_bring_a_ruin_down() {
    let dir = scratch("r645_blows");
    let mut session = on_the_stage(&dir, DragonAct::Circling);
    session.level.dragon.towers[1].stage = TowerStage::Torn;
    session.resume_fight();
    let mut sides = Vec::new();
    for _ in 0..900 {
      fight_tick(&mut session, &STILL);
      for event in session.fight_news() {
        if let FightEvent::Blow { tower, side, .. } = event {
          assert_eq!(*tower, 1);
          sides.push(*side);
        }
      }
      if session.level.dragon.towers[1] == Tower::DOWN {
        break;
      }
    }
    sides.sort_unstable();
    assert_eq!(sides, [0, 1, 2, 3, 4, 5]);
    assert_eq!(session.level.dragon.towers[1], Tower::DOWN);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r645_the_commands_have_her_come_by_spit_and_scare_the_endermen() {
    let dir = scratch("r645_commands");
    let mut session = on_the_stage(&dir, DragonAct::Coming);
    let pass = DragonOp::Pass { aside: true };
    let no = |why: &str| Err(refused(why));
    assert_eq!(session.dragon_command(pass), no(NOT_FLYING));
    session.level.dragon.act = DragonAct::Circling;
    session.level.dragon.clock = 0;
    session.resume_fight();
    session.player.set_game_mode(GameMode::Spectator);
    let fireball = DragonOp::Fireball;
    assert_eq!(session.dragon_command(fireball), no(NOT_THERE));
    session.player.set_game_mode(GameMode::Survival);
    assert!(session.dragon_command(fireball).is_ok());
    fight_tick(&mut session, &STILL);
    assert!(session.fight_news().contains(&FightEvent::Shoots));
    let sight = session.end_sight(1.0).expect("it is the End");
    assert_eq!((sight.balls.len(), sight.shades.len()), (1, 0));
    assert!(session.dragon_command(DragonOp::Shades).is_ok());
    fight_tick(&mut session, &STILL);
    let sight = session.end_sight(1.0).expect("it is the End");
    assert!(sight.shades.len() > 15, "{}", sight.shades.len());
    // A pass beside him: the bar of his arm is shown, and he is brushed.
    assert_eq!(session.arm_rest(), None);
    session.world.difficulty = Difficulty::Peaceful;
    assert!(session.dragon_command(pass).is_ok());
    let mut shown = false;
    let mut brushed = false;
    for _ in 0..1_200 {
      fight_tick(&mut session, &STILL);
      shown |= session.arm_rest() == Some(1.0) && session.heart_open();
      brushed |= session.fight_news().iter().any(is_brush);
      if brushed {
        break;
      }
    }
    assert!(shown && brushed);
    assert_eq!(session.player.health, 20.0, "it is a peaceful game");
    session.level.dragon.act = DragonAct::Gone;
    fight_tick(&mut session, &STILL);
    assert_eq!(session.dragon_command(pass), no(NO_DRAGON));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
