//! The wave out of the well of a tower, 10 seconds after its glass broke,
//! and the flight of whoever it pushes off the crown
//! (docs/dragon_design.md, 24.2; R702). Its light is in `score_glow.rs`, its
//! sound in `score_rows.rs`, and what each of his steps is in
//! `crate::thrown`.
//!
//! WHO IS PUSHED. Whoever is still in the crown, from the gallery up, on a
//! plank, on a stair, on the rim of the glass, and in a boat too. Not one
//! who flies. Nor one on the stairs inside: the wave goes past him, in a
//! well that is railed, and round him are walls into which it could only
//! throw him. He sees it, he feels it shake, and the blast finds him there.
//!
//! WHERE HE COMES DOWN. As far from the tower as the harm of the blast is
//! whole, on the side to which he stood, unless a wall is in the way there
//! or the edge of the island is near. The way is flown in thought first, by
//! the same steps and through the same blocks, so what he has built counts.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{DimensionId, Vec3};
use haiku_gen::TowerSite;

use super::crystals::outward;
use super::Session;
use crate::skyfall::after_air;
use crate::thrown::Thrown;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from the middle of the tower he comes down, in blocks: 16 from
/// its walls, 11 from a corner of them (APPROX, R702).
const COMES_DOWN: f64 = 27.0;

/// How far from the edge of the island that is at the least, in blocks: the
/// blast throws him 7 blocks further (APPROX, R702).
const FROM_THE_EDGE: f64 = 14.0;

/// In so many directions a way off the crown is looked for, the one nearest
/// to straight outward first: 15 degrees from one to the next (APPROX,
/// R702).
const WAYS: u32 = 24;

/// A way on which something holds him for more ticks than this is taken only
/// where there is no better one (APPROX, R702). A parapet beside which he
/// stands holds him for 3.
const HELD_AT_MOST: u32 = 4;

/// How far beside the wanted place he may come down in thought, and how high
/// over the floor of the well, in blocks (APPROX, R702): a pillar is no
/// matter, a bridge from tower to tower is.
const LANDS: (f64, f64) = (2.0, 16.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// The wave of the crystal of the tower `tower` comes out of its well: it
  /// lifts whoever is on the crown and throws him off. Who has walled
  /// himself in there stays where he is.
  pub(super) fn surge(&mut self, tower: usize) {
    let site = self.generator.stage_plan().tower(tower);
    let is_up_there = site.crown().contains(self.feet_at(&site));
    if !is_up_there || !self.is_there() || self.flies() {
      return;
    }
    self.player.leave_boat(&self.world);
    let Some(goal) = self.way_off(&site) else {
      return;
    };
    let feet = self.player.body.pos;
    self.story.thrown = Some(Thrown::new(feet, goal));
  }

  /// Tick step right before the player moves, beside `guide_fall`: gives one
  /// whom the wave has thrown the velocity of his next step. His flight is
  /// over when he has come down, and when he opens his wings, falls into
  /// water, or is taken elsewhere, and when she blows up, since `guide_fall`
  /// leads him from then on. Water that he has poured out on the crown is no
  /// refuge: it counts only once the wave has let go of him.
  pub(super) fn lead_throw(&mut self) {
    let Some(mut thrown) = self.story.thrown.take() else {
      return;
    };
    let body = &self.player.body;
    let swims = (body.in_water || body.in_lava) && !thrown.is_held();
    let goes_on = self.dimension == DimensionId::End
      && self.is_there()
      && !self.is_falling()
      && !self.flies()
      && self.player.vehicle.is_none()
      && !swims;
    if !goes_on {
      return;
    }
    let step = thrown.step(body.pos, body.velocity.y, body.on_ground);
    if let Some(step) = step {
      let body = &mut self.player.body;
      body.velocity = step;
      // Or one who sneaks would be held at the edge of the planks.
      body.on_ground = false;
      self.story.thrown = Some(thrown);
    }
  }

  /// Over which place he comes down who stands on the crown of the tower at
  /// `site`: in the direction nearest to outward by which he flies free. If
  /// something holds him on every way it is the one on which it does so
  /// least. `None` when no way leads off.
  pub(super) fn way_off(&self, site: &TowerSite) -> Option<Vec3> {
    let plan = self.generator.stage_plan();
    let middle = site.floor().center();
    let out = outward(middle, self.player.body.pos);
    let straight = out.z.atan2(out.x);
    let each = TAU / f64::from(WAYS);
    let mut best: Option<(u32, Vec3)> = None;
    for k in 0..WAYS {
      // 0, then to the one side and to the other, ever further.
      let turn = each * f64::from(k.div_ceil(2));
      let angle = straight + if k % 2 == 1 { turn } else { -turn };
      let (sin, cos) = angle.sin_cos();
      let goal = middle + Vec3::new(cos, 0.0, sin) * COMES_DOWN;
      if plan.to_rim(goal.x, goal.z) < FROM_THE_EDGE {
        continue;
      }
      let Some(held) = self.held_on_the_way(goal, middle.y) else {
        continue;
      };
      if held <= HELD_AT_MOST {
        return Some(goal);
      }
      if best.is_none_or(|(least, _)| held < least) {
        best = Some((held, goal));
      }
    }
    best.map(|(_, goal)| goal)
  }

  /// Flies the way to `goal` in thought, from where he is. Returns for how
  /// many ticks something holds him, or `None` when he does not come down
  /// there. `floor` is the height of the floor of the well.
  fn held_on_the_way(&self, goal: Vec3, floor: f64) -> Option<u32> {
    let pull = self.pull();
    let body = &self.player.body;
    let (mut at, mut area) = (body.pos, body.aabb());
    let mut thrown = Thrown::new(at, goal);
    let (mut up, mut rests) = (0.0, false);
    let mut held = 0;
    while let Some(step) = thrown.step(at, up, rests) {
      let moved = self.world.move_aabb(area, step, 0.0);
      at = at + moved.motion;
      area = area.offset(moved.motion);
      rests = moved.on_ground;
      up = after_air(if moved.hit_y { 0.0 } else { step.y }, pull);
      held += u32::from(moved.hit_x || moved.hit_z);
    }
    let (beside, over) = LANDS;
    let there = (at - goal).horizontal_length() < beside;
    (there && rests && at.y < floor + over).then_some(held)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::BlockKind;
  use haiku_core::{BlockPos, ChunkPos, EntityId, Tower, TowerStage};
  use haiku_player::{GameMode, PlayerInput};

  use super::super::stage_fixture::{
    at_the_glass, load, put, rim, round, story_tick, story_ticks,
  };
  use super::super::stronghold_fixture::{scratch, stand};
  use super::super::travel::block_feet;
  use super::*;

  /// The number of the Stack among the towers.
  const STACK: usize = 3;

  /// A session on the crown of the tower `tower`, whose glass has just
  /// broken, with all the land on which one comes down who is thrown off it.
  fn on_the_crown(dir: &Path, tower: usize) -> (Session, TowerSite) {
    let (mut session, site) = at_the_glass(dir, tower);
    let near: Vec<ChunkPos> = round(site.floor(), 3).collect();
    load(&mut session, near);
    assert!(session.level.dragon.break_glass(tower));
    session.tick_story();
    (session, site)
  }

  /// Has the wave of the tower `tower` come in the next tick.
  fn before_the_wave(session: &mut Session, tower: usize) {
    session.level.dragon.towers[tower] = Tower {
      stage: TowerStage::Broken,
      clock: Tower::SURGES - 1,
      struck: 0,
    };
  }

  /// Every cell of the crown of the tower at `site` in which he can stand.
  fn places(session: &mut Session, site: &TowerSite) -> Vec<Vec3> {
    let mut out = Vec::new();
    for cell in site.crown().cells() {
      let feet = block_feet(cell);
      stand(session, feet);
      let body = session.player.body.aabb();
      let under = body.offset(Vec3::new(0.0, -0.1, 0.0));
      let fits = session.world.collisions(body).is_empty();
      if fits && !session.world.collisions(under).is_empty() {
        out.push(feet);
      }
    }
    out
  }

  /// How far from the middle of the tower at `site` he is, counted level.
  fn away(session: &Session, site: &TowerSite) -> f64 {
    let way = session.player.body.pos - site.floor().center();
    way.horizontal_length()
  }

  #[test]
  fn r702_from_every_place_on_the_four_crowns_a_way_leads_off() {
    for tower in 0..4 {
      let dir = scratch(&format!("r702_ways_{tower}"));
      let (mut session, site) = on_the_crown(&dir, tower);
      let plan = session.generator.stage_plan();
      let all = places(&mut session, &site);
      assert!(all.len() > 400, "{} places on {tower}", all.len());
      // One of five, or this takes a minute.
      for feet in all.iter().skip(tower).step_by(5) {
        stand(&mut session, *feet);
        let goal = session.way_off(&site);
        let goal = goal.unwrap_or_else(|| panic!("none from {feet:?}"));
        let out = (goal - site.floor().center()).horizontal_length();
        assert!((out - COMES_DOWN).abs() < 1e-6, "{out}");
        let edge = plan.to_rim(goal.x, goal.z);
        assert!(edge >= FROM_THE_EDGE, "{edge} from the edge: {feet:?}");
      }
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r702_he_is_pushed_off_lands_unhurt_and_then_the_blast_finds_him() {
    for tower in 0..4 {
      let dir = scratch(&format!("r702_push_{tower}"));
      let (mut session, site) = on_the_crown(&dir, tower);
      let all = places(&mut session, &site);
      let mut input = PlayerInput::default();
      for (n, feet) in all.iter().enumerate().skip(tower).step_by(90) {
        before_the_wave(&mut session, tower);
        stand(&mut session, *feet);
        // He runs all the time, each into another direction.
        input = PlayerInput {
          forward: 1.0,
          sprint: true,
          yaw: (n * 40 % 360) as f32,
          ..PlayerInput::default()
        };
        story_tick(&mut session, &input);
        assert!(session.story.thrown.is_some(), "the wave takes him");
        let lands = (Tower::SURGES + 1..Tower::BLAST).find(|_| {
          story_tick(&mut session, &input);
          session.story.thrown.is_none()
        });
        let lands = lands.expect("he comes down before the blast");
        assert!(lands < Tower::BLAST - 7, "{feet:?}: at {lands}");
        assert_eq!(session.player.health, 20.0, "no fall hurts here");
        let out = away(&session, &site);
        assert!((out - COMES_DOWN).abs() < 1.5, "{feet:?}: {out}");
        let high = session.player.body.pos.y;
        assert!(high < 210.0, "{feet:?}: he is on the ground, at {high}");
      }
      // The last of them runs on, and the ring of the blast meets him.
      while session.level.dragon.towers[tower].stage == TowerStage::Broken {
        assert_eq!(session.player.health, 20.0);
        story_tick(&mut session, &input);
      }
      story_ticks(&mut session, 5);
      let health = session.player.health;
      assert!((9.5..15.0).contains(&health), "tower {tower}: {health}");
      assert_eq!(session.story.blasts, [None; 4]);
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r702_whoever_is_not_on_the_crown_stays_where_he_is() {
    let dir = scratch("r702_stays");
    let (mut session, site) = on_the_crown(&dir, STACK);
    // In the hall, on a storey, and beside the tower.
    let (hall, storey, ground) = ((1, 1, 1), (6, 49, 6), (20, -3, 0));
    for (x, y, z) in [hall, storey, ground] {
      let cell = site.floor().add(x, y, z);
      before_the_wave(&mut session, STACK);
      stand(&mut session, block_feet(cell));
      session.tick_story();
      assert!(session.story.thrown.is_none(), "{cell:?}");
      assert_eq!(session.player.body.velocity, Vec3::ZERO, "{cell:?}");
      assert_eq!(session.player.health, 20.0);
    }
    // Nor does it take one who looks on, or flies.
    let thrown = |session: &mut Session| {
      before_the_wave(session, STACK);
      stand(session, rim(&site));
      session.tick_story();
      session.story.thrown.take().is_some()
    };
    assert!(thrown(&mut session));
    session.player.set_game_mode(GameMode::Spectator);
    assert!(!thrown(&mut session));
    session.player.set_game_mode(GameMode::Creative);
    session.player.abilities.flying = true;
    assert!(!thrown(&mut session));
    session.player.abilities.flying = false;
    assert!(thrown(&mut session), "Creative or not");
    // A boat is no shelter.
    session.player.vehicle = Some(EntityId(77));
    assert!(thrown(&mut session));
    assert_eq!(session.player.vehicle, None);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r702_water_that_he_pours_out_up_there_does_not_hold_him() {
    let dir = scratch("r702_water");
    let (mut session, site) = on_the_crown(&dir, STACK);
    let feet = rim(&site);
    put(&mut session, BlockPos::containing(feet), BlockKind::Water);
    before_the_wave(&mut session, STACK);
    session.level.dragon.towers[STACK].clock -= 1;
    stand(&mut session, feet);
    story_ticks(&mut session, 1);
    assert!(session.player.body.in_water, "he stands in it");
    story_ticks(&mut session, 1);
    assert!(session.story.thrown.is_some(), "the wave takes him");
    // He is on the ground by 291, and the blast comes at 300.
    story_ticks(&mut session, 95);
    assert!(session.story.thrown.is_none());
    let out = away(&session, &site);
    assert!((out - COMES_DOWN).abs() < 1.5, "{out}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r702_the_wreck_of_the_stage_takes_over_who_is_still_in_the_air() {
    let dir = scratch("r702_wreck");
    let (mut session, site) = on_the_crown(&dir, STACK);
    before_the_wave(&mut session, STACK);
    stand(&mut session, rim(&site));
    story_ticks(&mut session, 3);
    assert!(session.story.thrown.is_some(), "he flies");
    // `dragon wreck` in the middle of it.
    session.begin_fall();
    assert!(session.is_falling());
    let velocity = session.player.body.velocity;
    session.lead_throw();
    assert!(session.story.thrown.is_none(), "one leads him, and not two");
    assert_eq!(session.player.body.velocity, velocity);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r702_who_has_walled_himself_in_is_not_thrown_against_his_walls() {
    let dir = scratch("r702_walls");
    let (mut session, site) = on_the_crown(&dir, STACK);
    let feet = BlockPos::containing(rim(&site));
    stand(&mut session, block_feet(feet));
    for (x, z) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
      for up in 0..2 {
        put(&mut session, feet.add(x, up, z), BlockKind::Obsidian);
      }
    }
    put(&mut session, feet.add(0, 2, 0), BlockKind::Obsidian);
    assert_eq!(session.way_off(&site), None);
    session.surge(STACK);
    assert!(session.story.thrown.is_none(), "he stays in his cell");
    // Without the roof the wave lifts him, and still he stays in it.
    put(&mut session, feet.add(0, 2, 0), BlockKind::Air);
    assert!(session.way_off(&site).is_some(), "over the wall");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
