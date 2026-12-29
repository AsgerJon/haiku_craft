//! How a creature fights with a bow (the owner's document on the skeleton's
//! bow; R689, R690, R691): whom it aims at, its steps, and the shot.
//!
//! It sees its target within its follow range by the rules for every hostile
//! creature (`Mob::notices`) and keeps it for 60 ticks behind cover. It
//! walks up to 15 blocks and until it has seen the target for a second, and
//! then circles it at half its pace. The cycle of the shots (`Archer`) runs
//! all the while, whatever its feet do.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, Enchantment, MobDef};
use haiku_core::{EntityId, Rng, Vec3};
use haiku_items::EquipmentSlot;
use haiku_player::Body;
use haiku_world::World;

use super::{face, gap, Mob};
use crate::bow_kind::BowKind;
use crate::bow_rules::{
  aim, base_damage, strayed, APPROACH_RANGE, BELOW_EYES, CIRCLING_SHARE,
  FAR_RANGE, LIFT, NEAR_RANGE, SHOT_SPEED, TURN_CHANCE,
};
use crate::bow_stage::BowStage;
use crate::mark::Mark;
use crate::mob_brain::MobBrain;
use crate::mob_shot::MobShot;
use crate::mob_tick_context::MobTickContext;
use crate::seen::{eye_of, in_sight};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// What the bow of the creature shows, or `None` while it does not aim: it
  /// has no target, no bow, or is dead (bow document, 11).
  pub fn bow_stage(&self, content: &Content) -> Option<BowStage> {
    let aims = self.health > 0.0
      && self.archer.has_target()
      && self.equipment.has_bow(content);
    aims.then(|| self.archer.stage())
  }

  /// The settings of its shooting while it holds a bow, or `None` for one
  /// that fights by hand. A bow that it loses or gets changes that at once
  /// (bow document, 3).
  pub(super) fn bow_kind(&self, content: &Content) -> Option<BowKind> {
    BowKind::of(self.kind).filter(|_| self.equipment.has_bow(content))
  }

  /// Lowers the bow, forgets the target and looks straight ahead.
  pub(super) fn lower_bow(&mut self, body: &mut Body) {
    self.archer.lower();
    body.prev_pitch = body.pitch;
    body.pitch = 0.0;
  }

  /// One tick of a creature that holds a bow, by the settings `kind`:
  /// returns the input and the speed of its walk.
  pub(super) fn shoot_it_out(
    &mut self,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    kind: BowKind,
  ) -> (Vec3, f64) {
    let Some((mark, sees)) = self.find_mark(body, ctx, def) else {
      self.lower_bow(body);
      if matches!(
        self.brain,
        MobBrain::Hunt { .. } | MobBrain::Retreat { .. }
      ) {
        self.brain = MobBrain::idle(ctx.rng);
      }
      let speed = self.speed(def);
      return self.roam(body, ctx.rng, speed);
    };
    self.brain = MobBrain::Hunt { target: mark.id };
    if self.archer.watch(mark.id, sees) {
      // The first shot at a new target has no wait (bow document, 4.1).
      self.attack_cooldown = 0;
    }
    take_aim(body, &mark, ctx.world);
    if self.archer.work(self.attack_cooldown == 0) {
      self.loose(body, &mark, ctx, kind);
      self.attack_cooldown = kind.wait_on(ctx.world.difficulty);
    }
    let away = (mark.feet - body.pos).length();
    self.circle(away, def, ctx.rng)
  }

  /// Whom it aims at in this tick, and whether it sees that one: the
  /// creature that it has turned on (`set_foe`), and else the player.
  ///
  /// It takes one that it sees, and keeps one that it has while that one
  /// hides, for as long as `Archer::keeps` says. A player whom it would not
  /// notice for any other reason than that is let go at once.
  fn find_mark(
    &self,
    body: &Body,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
  ) -> Option<(Mark, bool)> {
    if let Some(foe) = self.foe.as_deref() {
      let sees = in_sight(ctx.world, eye_of(body), foe.eye);
      if sees || self.archer.keeps(foe.id) {
        return Some((*foe, sees));
      }
    }
    if !self.heeds(ctx, def, gap(body, ctx).length()) {
      return None;
    }
    let sees = self.sees_player(body, ctx, def);
    let id = EntityId::PLAYER;
    (sees || self.archer.keeps(id))
      .then(|| (Mark::of(id, &ctx.player.body), sees))
  }

  /// The steps around a target that is `away` blocks away (bow document, 5):
  /// the input, which is level and by the way it faces, and the speed.
  ///
  /// The creature faces the target all the time, so it goes sideways and
  /// backward without turning. It does not look where it steps.
  fn circle(
    &mut self,
    away: f64,
    def: &MobDef,
    rng: &mut Rng,
  ) -> (Vec3, f64) {
    if away > APPROACH_RANGE || !self.archer.is_settled() {
      self.archer.walks();
      return (Vec3::new(0.0, 0.0, 1.0), def.movement_speed);
    }
    if self.archer.circles() {
      if rng.chance(TURN_CHANCE) {
        self.strafe_left = !self.strafe_left;
      }
      if rng.chance(TURN_CHANCE) {
        self.archer.back = !self.archer.back;
      }
    }
    if away > FAR_RANGE {
      self.archer.back = false;
    } else if away < NEAR_RANGE {
      self.archer.back = true;
    }
    let side = if self.strafe_left { 1.0 } else { -1.0 };
    let ahead = if self.archer.back { -1.0 } else { 1.0 };
    let pace = CIRCLING_SHARE * def.movement_speed;
    (Vec3::new(side, 0.0, ahead), pace)
  }

  /// Looses the arrow at `mark` (bow document, 6 to 9). The store lets it
  /// fly, once it has taken it with `take_arrow`.
  ///
  /// It is aimed at where the target is now. The error of the aim, and the
  /// damage number of the arrow, are drawn for the difficulty. Nothing
  /// leaves a bow that is where the shot is aimed at.
  ///
  /// # Panics
  ///
  /// When the creature has no bow in its hand.
  fn loose(
    &mut self,
    body: &Body,
    mark: &Mark,
    ctx: &mut MobTickContext<'_>,
    kind: BowKind,
  ) {
    let Some(way) = shot_line(body, mark, ctx.world) else {
      return;
    };
    let difficulty = ctx.world.difficulty;
    let way = strayed(way, difficulty, ctx.rng);
    let base = base_damage(difficulty, ctx.rng);
    let bow = self
      .equipment
      .get(EquipmentSlot::Mainhand)
      .expect("who shoots holds a bow");
    self.shot = Some(Box::new(MobShot {
      from: string_of(body),
      velocity: way * SHOT_SPEED,
      base,
      power: bow.level_of(Enchantment::Power),
      punch: bow.level_of(Enchantment::Punch),
      flame: bow.level_of(Enchantment::Flame) > 0,
      tip: kind.tip(ctx.world.content()),
    }));
  }
}

/// Where the arrow of the creature with the body `body` starts: a little
/// under its eyes (bow document, 6.1).
fn string_of(body: &Body) -> Vec3 {
  eye_of(body) - Vec3::new(0.0, BELOW_EYES, 0.0)
}

/// The direction of a shot without an error from `body` at `mark`, or `None`
/// when they are in the same place (bow document, 6.1).
///
/// APPROX, our own: where a dimension leaves less of the gravity, the lift
/// is less by as much, 0.16 in place of 0.2 in the End (R626). An arrow then
/// meets a player who stands 3 to 15 blocks away 1.0 to 1.5 blocks over his
/// feet, against 1.15 to 1.7 elsewhere. With the whole lift it would pass
/// over his head from 10 blocks on.
fn shot_line(body: &Body, mark: &Mark, w: &World) -> Option<Vec3> {
  aim(string_of(body), mark.aim_point(), w.dimension.pull(LIFT))
}

/// Turns `body` to `mark` and tilts it by the line of the shot, so that the
/// bow points where the arrow will go. The body itself stays upright: only
/// the renderer goes by the pitch, for the arms (R691).
fn take_aim(body: &mut Body, mark: &Mark, w: &World) {
  let to = mark.feet - body.pos;
  face(body, to.x, to.z);
  body.prev_pitch = body.pitch;
  if let Some(way) = shot_line(body, mark, w) {
    let level = way.horizontal_length();
    body.pitch = (-way.y).atan2(level).to_degrees() as f32;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, MobKind, RockKind};
  use haiku_core::{Aabb, BlockPos, ChunkPos, DimensionHeights};
  use haiku_player::BodyParams;
  use haiku_world::{Chunk, Difficulty, SetBlockFlags};

  use super::*;
  use crate::arrow::{Arrow, ARROW_SIZE, SHOT_RULES};
  use crate::projectile::{fly, FlightStep};

  /// Where the archer of the tests stands.
  const ARCHER: Vec3 = Vec3::new(1.5, 64.0, 8.5);

  /// Two chunks side by side, over a floor of stone whose top is at y 64.
  fn range() -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let stone =
      c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for cx in 0..2 {
      let at = ChunkPos::new(cx, 0);
      w.insert_chunk(Chunk::new(at, DimensionHeights::OVERWORLD));
    }
    for x in 0..32 {
      for z in 0..16 {
        w.set_block(BlockPos::new(x, 63, z), stone, SetBlockFlags::RAW)
          .expect("the floor is in the two chunks");
      }
    }
    w
  }

  /// A skeleton that stands where the archer does.
  fn archer() -> Body {
    let def = Content::get().mob(MobKind::Skeleton);
    Body::new(ARCHER, Mob::body_params(def, false))
  }

  /// A player who stands `away` blocks east of it, as a target.
  fn player(away: f64) -> Mark {
    let params = BodyParams {
      width: 0.6,
      height: 1.8,
      eye_height: 1.62,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: false,
      fire_immune: false,
    };
    let feet = ARCHER + Vec3::new(away, 0.0, 0.0);
    Mark::of(EntityId::PLAYER, &Body::new(feet, params))
  }

  /// The arrow of a shot of the archer along `way`.
  fn shot_along(way: Vec3) -> Body {
    let middle = Vec3::new(0.0, 0.5 * ARROW_SIZE, 0.0);
    let feet = string_of(&archer()) - middle;
    let mut arrow = Body::new(feet, Arrow::body_params());
    arrow.velocity = way * SHOT_SPEED;
    arrow
  }

  /// Where the middle of `arrow` is as it passes the plane `away` blocks
  /// east of the archer, from its feet, and how fast it is then.
  fn passes(mut arrow: Body, away: f64, w: &World) -> (Vec3, f64) {
    let plane = ARCHER.x + away;
    loop {
      let speed = arrow.velocity.length();
      let from = arrow.aabb().center();
      let step = fly(&mut arrow, w, &SHOT_RULES, None, &[]);
      assert_eq!(step, FlightStep::Flying, "it falls short of {away}");
      let to = arrow.aabb().center();
      if to.x >= plane {
        let share = (plane - from.x) / (to.x - from.x);
        return (from.lerp(to, share) - ARCHER, speed);
      }
    }
  }

  #[test]
  fn r690_b6_a_shot_without_an_error_passes_as_the_table_has_it() {
    // Bow document, 7.1: the distance, the height over the feet, the speed.
    let w = range();
    for (away, height, speed) in [
      (3.0, 1.15, 1.59),
      (5.0, 1.43, 1.56),
      (7.5, 1.65, 1.54),
      (10.0, 1.73, 1.51),
      (12.0, 1.69, 1.49),
      (15.0, 1.46, 1.47),
    ] {
      let mark = player(away);
      let way = shot_line(&archer(), &mark, &w).expect("a distance");
      let (at, fast) = passes(shot_along(way), away, &w);
      assert!((at.y - height).abs() < 0.05, "{away}: {} high", at.y);
      assert!(at.z.abs() < 1e-9, "{away}: {} aside", at.z);
      assert!((fast - speed).abs() < 0.02, "{away}: {fast} fast");
    }
  }

  #[test]
  fn r690_b7_the_arrows_stray_sideways_as_far_as_the_table_has_it() {
    // Bow document, 6.2: 95 of 100 arrows at 10 blocks, within 5 percent.
    // Without a floor, which 1 in 300 touches before that on Easy.
    let w = World::new(1, Rng::new(1), Content::get());
    let mut rng = Rng::new(607);
    let way =
      shot_line(&archer(), &player(10.0), &w).expect("a distance");
    for (difficulty, most) in [
      (Difficulty::Easy, 1.36),
      (Difficulty::Normal, 0.81),
      (Difficulty::Hard, 0.27),
    ] {
      let n = 6_000;
      let mut aside: Vec<f64> = (0..n)
        .map(|_| {
          let arrow = shot_along(strayed(way, difficulty, &mut rng));
          passes(arrow, 10.0, &w).0.z.abs()
        })
        .collect();
      aside.sort_by(f64::total_cmp);
      let found = aside[n * 95 / 100];
      let off = (found / most - 1.0).abs();
      assert!(off < 0.05, "{difficulty:?}: {found}, not {most}");
    }
  }

  #[test]
  fn r690_b8_as_many_arrows_hit_as_the_document_says() {
    // Bow document, 13, B8: percent of the arrows at a player who stands 5,
    // 10 and 15 blocks away, within 4 points.
    let w = range();
    let mut rng = Rng::new(608);
    let id = EntityId::PLAYER;
    for (difficulty, percents) in [
      (Difficulty::Easy, [94.0, 42.0, 29.0]),
      (Difficulty::Normal, [100.0, 69.0, 54.0]),
      (Difficulty::Hard, [100.0; 3]),
    ] {
      for (away, percent) in [5.0, 10.0, 15.0].into_iter().zip(percents) {
        let mark = player(away);
        let way = shot_line(&archer(), &mark, &w).expect("a distance");
        let area = Aabb::of_body(mark.feet, 0.6, mark.height);
        let n = 3_000_u32;
        let mut hits = 0_u32;
        for _ in 0..n {
          let mut arrow = shot_along(strayed(way, difficulty, &mut rng));
          let end = loop {
            let targets = [(id, area)];
            let step = fly(&mut arrow, &w, &SHOT_RULES, None, &targets);
            let past = arrow.pos.x > mark.feet.x + 2.0;
            if step != FlightStep::Flying || past {
              break step;
            }
          };
          hits += u32::from(end == FlightStep::Struck(id));
        }
        let found = 100.0 * f64::from(hits) / f64::from(n);
        let off: f64 = found - percent;
        assert!(off.abs() <= 4.0, "{difficulty:?} at {away}: {found}");
      }
    }
  }

  #[test]
  fn r690_in_the_end_a_shot_meets_the_body_at_every_distance() {
    // Our own: the lift goes down with the gravity (R626).
    let mut w = range();
    w.dimension.gravity_share =
      haiku_core::DimensionType::END.gravity_share;
    for away in [3.0, 5.0, 7.5, 10.0, 12.0, 15.0] {
      let mark = player(away);
      let way = shot_line(&archer(), &mark, &w).expect("a distance");
      let (at, _) = passes(shot_along(way), away, &w);
      assert!((1.0..1.6).contains(&at.y), "{away}: {} high", at.y);
    }
  }

  #[test]
  fn r691_the_body_turns_and_tilts_along_the_line_of_the_shot() {
    let w = range();
    let mut body = archer();
    // East, and 6 blocks up: it looks up, which is a pitch below 0.
    let mut high = player(8.0);
    high.feet = high.feet + Vec3::new(0.0, 6.0, 0.0);
    take_aim(&mut body, &high, &w);
    assert!((body.yaw + 90.0).abs() < 1e-3, "{}", body.yaw);
    let way = shot_line(&body, &high, &w).expect("a distance");
    let looks = Vec3::from_angles(body.yaw, body.pitch);
    assert!((looks - way).length() < 1e-5, "{looks:?}, not {way:?}");
    assert!(body.pitch < -30.0, "{}", body.pitch);
    let mut mob =
      Mob::new(MobKind::Skeleton, Content::get(), &mut Rng::new(3));
    mob.lower_bow(&mut body);
    assert_eq!(body.pitch, 0.0);
    assert!(body.prev_pitch < -30.0, "it goes down within a tick");
  }

  #[test]
  fn r689_the_steps_go_by_the_distance() {
    // Bow document, 5.
    let def = Content::get().mob(MobKind::Skeleton);
    let mut rng = Rng::new(689);
    let mut mob = Mob::new(MobKind::Skeleton, Content::get(), &mut rng);
    let walk = (Vec3::new(0.0, 0.0, 1.0), def.movement_speed);
    // It has not seen him for a second yet.
    for _ in 0..19 {
      mob.archer.watch(EntityId::PLAYER, true);
      assert_eq!(mob.circle(5.0, def, &mut rng), walk);
    }
    mob.archer.watch(EntityId::PLAYER, true);
    // Between 7.5 and 13 it goes both ways, in time.
    let mut ways = Vec::new();
    for _ in 0..2_000 {
      let (input, speed) = mob.circle(10.0, def, &mut rng);
      assert_eq!(speed, 0.5 * def.movement_speed);
      ways.push((input.x, input.z));
    }
    for side in [-1.0, 1.0] {
      for ahead in [-1.0, 1.0] {
        assert!(ways.contains(&(side, ahead)), "{side}, {ahead}");
      }
    }
    // It changes at 30 of 100 of the hundred times, each by itself.
    let turns = |pick: fn(&(f64, f64)) -> f64| {
      ways.windows(2).filter(|w| pick(&w[0]) != pick(&w[1])).count()
    };
    for count in [turns(|way| way.0), turns(|way| way.1)] {
      assert!((12..=48).contains(&count), "{count} turns in 100");
    }
    // Farther away it only comes closer, and nearer it only backs away.
    for _ in 0..200 {
      assert_eq!(mob.circle(13.5, def, &mut rng).0.z, 1.0);
    }
    for _ in 0..200 {
      assert_eq!(mob.circle(7.4, def, &mut rng).0.z, -1.0);
    }
    assert_eq!(mob.circle(15.1, def, &mut rng), walk);
    // Out of sight for a moment, and it walks to him again.
    mob.archer.watch(EntityId::PLAYER, false);
    assert_eq!(mob.circle(10.0, def, &mut rng), walk);
  }
}
