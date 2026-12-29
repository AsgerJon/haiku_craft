//! The crystals of the four towers in the session: the glass that is
//! watched, the arrows and the blows that meet glass and crystal, the one
//! that falls on somebody, and the harm of the blast (docs/dragon_design.md,
//! 7.1, 7.2 and 24.2; R644, R703). The clock of a crystal lies in the record
//! of the story (`Tower::clock`). The wave before the blast is in
//! `surge.rs`.
//!
//! THE GLASS IS WATCHED AND NOT HOOKED. In each tick the panes are looked
//! at, and one that is gone breaks the glass of its tower, whatever took it.
//! Panes that are not there yet are no answer: new land holds air at their
//! place until the stage is raised in it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, DamageSource, DamageType, DyeColor,
};
use haiku_core::{
  Aabb, BlockPos, EntityId, StonePatch, Tower, TowerStage, Vec3,
};
use haiku_gen::{CellBox, TowerSite};
use haiku_mobs::CrystalPose;
use haiku_player::GameMode;
use haiku_world::SetBlockFlags;

use super::score_ring::BURST_SPEED;
use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The brittle glass, which stands nowhere else on the stage.
const BRITTLE: BlockKind = BlockKind::StainedGlass(DyeColor::Magenta);

/// How near he is, in blocks, when the story looks at a glass (section 7.2
/// of the design; APPROX, R644).
const WATCHED: f64 = 160.0;

/// Which share of its speed an arrow keeps that rings on crystal or glass
/// (section 7.1; APPROX, R644).
const KEEPS: f64 = 0.4;

/// The least speed with which it is thrown off, in blocks a tick, so that
/// none comes to lie on the glass (APPROX, R644).
const LEAST_SPEED: f64 = 0.6;

/// How far beside the box of the crystal it is set down for that, and how
/// far from the pane that it stuck in (APPROX, R644).
const BESIDE: f64 = 0.1;

/// Half the width and half the height of a crystal, in blocks (section 7.1:
/// 2.9 wide and 3.9 high; APPROX, R644).
const CRYSTAL_HALF: (f64, f64) = (1.45, 1.95);

/// The points for one on whom a crystal falls (section 7.2; APPROX, R644).
const FALLS_ON_HIM: f32 = 6.0;

/// The blocks from the middle of the floor beyond which the blast does
/// nothing (the owner; section 7.2, R644).
const BLAST_REACH: f64 = 40.0;

/// The points of the blast: five hearts, as the owner has it (R703).
const BLAST_HARM: f64 = 10.0;

/// The blocks up to which they are whole. Between there and `BLAST_REACH`
/// they fall evenly to nothing. Whoever the wave has thrown comes down at 27
/// (`surge.rs`), and if he sprints away at once the ring meets him 36 blocks
/// from the middle at the most, so he is within them (APPROX, R703).
const BLAST_WHOLE: f64 = 37.0;

/// The points of health that the blast leaves him at the least: half a heart
/// (the owner, R703).
const BLAST_LEAVES: f32 = 1.0;

/// The push of the blast in its middle, in blocks a tick, level. Half as
/// much goes up (section 7.2; APPROX, R644).
const BLAST_PUSH: f64 = 2.0;

/// The well is a chimney: whoever is still in the tower is no further from
/// the blast than this, at whatever height (section 7.2; APPROX, R644).
const CHIMNEY: f64 = 20.0;

/// The layers over the box of a tower in which the feet of one are who
/// stands or jumps on its highest cell (APPROX, R644).
const JUMPS: i32 = 2;

/// How he is thrown out of the tower, in blocks a tick: level, away from its
/// middle, and up (section 7.2; APPROX, R644).
const THROWN_OUT: (f64, f64) = (1.6, 0.6);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An arrow that flew in the last tick, with the middle of its box before
/// and after (`EntityStore::flying_arrows`).
type Flight = (EntityId, Vec3, Vec3);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The box of the world that `cells` fill.
pub(super) fn space_of(cells: &CellBox) -> Aabb {
  let corner = |[x, y, z]: [i32; 3]| {
    Vec3::new(f64::from(x), f64::from(y), f64::from(z))
  };
  let one = Vec3::new(1.0, 1.0, 1.0);
  Aabb::new(corner(cells.lo), corner(cells.hi) + one)
}

/// The level way from `middle` to `at`, 1 long. One right over the middle is
/// sent south.
pub(super) fn outward(middle: Vec3, at: Vec3) -> Vec3 {
  let way = Vec3::new(at.x - middle.x, 0.0, at.z - middle.z);
  if way.length() < 1e-6 {
    Vec3::new(0.0, 0.0, 1.0)
  } else {
    way.normalized()
  }
}

/// Where the way from `from` to `to` meets `area`: at once for one that
/// begins in it.
fn meets(area: &Aabb, from: Vec3, to: Vec3) -> Option<Vec3> {
  if area.contains(from) {
    return Some(from);
  }
  area.ray(from, to).map(|(share, _)| from.lerp(to, share))
}

/// The crystal of the tower at `site`, whose record is `tower`, at `now`,
/// the game time with the share of the running tick. `None` when it has
/// blown up.
pub(super) fn crystal_of(
  site: &TowerSite,
  tower: &Tower,
  now: f64,
) -> Option<CrystalPose> {
  let seat = space_of(&site.crystal()).center();
  let pit = site.floor().center() + Vec3::new(0.0, 0.5, 0.0);
  CrystalPose::of(seat, pit, tower, now)
}

/// The points of the blast `away` blocks from the middle of the floor
/// (section 24.2 of the design; R703). Nothing from `BLAST_REACH` on.
fn blast_harm(away: f64) -> f64 {
  let share = (BLAST_REACH - away) / (BLAST_REACH - BLAST_WHOLE);
  BLAST_HARM * share.clamp(0.0, 1.0)
}

impl Session {
  /// Part of the tick step of the story: looks at the glasses and the
  /// crystals that he is near. It is not called behind the loading screen
  /// nor while an arrival waits.
  pub(super) fn watch_crystals(&mut self) {
    if !self.level.dragon.stage_stands() {
      return;
    }
    let plan = self.generator.stage_plan();
    let flights = self.entities.flying_arrows();
    for tower in 0..self.level.dragon.towers.len() {
      let site = plan.tower(tower);
      let glass = space_of(&site.glass()).center();
      if (self.player.body.pos - glass).length() > WATCHED {
        continue;
      }
      match self.level.dragon.towers[tower].stage {
        TowerStage::Whole if self.is_raised(&site) => {
          self.ring_crystal(tower, &site, &flights);
          self.ring_glass(tower, &site, &flights);
          if self.lacks_a_pane(&site) {
            self.level.dragon.break_glass(tower);
            self.story.grazed &= !(1 << tower);
            self.clear_panes(&site);
            self.let_arrows_fall(space_of(&site.glass()));
          }
        }
        TowerStage::Broken => {
          self.clear_panes(&site);
          self.fall_on_him(tower, &site);
        }
        TowerStage::Whole | TowerStage::Torn | TowerStage::Down => {}
      }
    }
  }

  /// Whether the four chunks of the tower at `site` are `Full` and the stage
  /// was written into each, with the tower whole.
  fn is_raised(&self, site: &TowerSite) -> bool {
    let undone = [StonePatch::RAZED, StonePatch::ANEW, StonePatch::BLOWN];
    site.chunks().into_iter().all(|pos| {
      let patch = self.level.dragon.patch(pos);
      self.is_full(pos)
        && patch.has(StonePatch::RAISED)
        && !undone.into_iter().any(|bit| patch.has(bit))
    })
  }

  /// Whether one of the 25 cells of the glass at `site` holds no brittle
  /// glass any more, whatever took it. A cell that is not loaded is no
  /// answer, nor is one in which something of his stood before the stage was
  /// raised (APPROX, R644).
  fn lacks_a_pane(&self, site: &TowerSite) -> bool {
    let blocks = &self.world.content().blocks;
    site.glass().cells().any(|at| {
      let Some(state) = self.world.block(at) else {
        return false;
      };
      let kind = blocks.kind_of(state);
      if kind == BRITTLE {
        return false;
      }
      let patch = self.level.dragon.patch(at.chunk());
      kind == BlockKind::Air || !patch.has(StonePatch::MIXED)
    })
  }

  /// Takes away the panes that are still there of a glass that is broken:
  /// all of them go at once. They drop nothing.
  fn clear_panes(&mut self, site: &TowerSite) {
    let c = self.world.content();
    for at in site.glass().cells() {
      let state = self.world.block(at).filter(|_| self.is_full(at.chunk()));
      if state.is_none_or(|state| c.blocks.kind_of(state) != BRITTLE) {
        continue;
      }
      self
        .world
        .set_block(at, BlockStateId::AIR, SetBlockFlags::LIGHT)
        .unwrap_or_else(|e| panic!("a loaded pane {at:?} stays: {e:?}"));
      // Water of his on it runs down the well.
      self.look_at_fluids_anew(at.chunk());
    }
  }

  /// Has the arrows fall that stuck in the blocks of `area` that are gone.
  /// They would hang in the air until their life ends.
  pub(super) fn let_arrows_fall(&mut self, area: Aabb) {
    for (id, cell) in self.entities.arrows_stuck_in(area) {
      if self.world.block(cell) != Some(BlockStateId::AIR) {
        continue;
      }
      let thing = self.entities.get(id).expect("it was listed just now");
      let at = thing.body.aabb().center();
      let down = Vec3::new(0.0, -BESIDE, 0.0);
      self.entities.turn_arrow(id, at, down);
    }
  }

  /// The crystal of the tower `tower` that floats over its glass answers to
  /// an arrow and to a blow: it rings, and nothing else happens. The arrow
  /// is thrown out of the lantern.
  fn ring_crystal(
    &mut self,
    tower: usize,
    site: &TowerSite,
    flights: &[Flight],
  ) {
    let area = space_of(&site.crystal());
    let middle = area.center();
    for &(id, from, to) in flights {
      let Some(at) = meets(&area, from, to) else {
        continue;
      };
      self.story.rings.push((tower as u8, at));
      let out = outward(middle, at);
      // Where the way outward leaves the box, and a little further.
      let half = area.max.x - middle.x;
      let edge = half / out.x.abs().max(out.z.abs());
      let beside = Vec3::new(middle.x, at.y, middle.z);
      let beside = beside + out * (edge + BESIDE);
      self.throw_off(id, beside, out, (to - from).length());
    }
    if let Some(at) = self.blow_at(&area) {
      self.story.rings.push((tower as u8, at));
    }
  }

  /// Where a blow of the last tick meets `area`: he struck, his look goes
  /// through it within reach, and no block is nearer.
  fn blow_at(&self, area: &Aabb) -> Option<Vec3> {
    let player = &self.player;
    let struck = player.ticks_since_swing == 0
      && !player.dead
      && player.game_mode != GameMode::Spectator;
    if !struck {
      return None;
    }
    let (eye, look) = (player.eye_pos(), player.look());
    let at = meets(area, eye, eye + look * player.entity_reach())?;
    let nearer = self.block_nearer(eye, look, (at - eye).length());
    (!nearer).then_some(at)
  }

  /// The arrows that stick in the glass of the tower `tower`: one breaks it
  /// while he stands in the crown of that same tower. From anywhere else it
  /// rings and is thrown off, or one climb would do for three towers.
  fn ring_glass(
    &mut self,
    tower: usize,
    site: &TowerSite,
    flights: &[Flight],
  ) {
    let area = space_of(&site.glass());
    let stuck = self.entities.arrows_stuck_in(area);
    if stuck.is_empty() {
      return;
    }
    if self.is_in_crown(site) {
      // The cells are looked at right after this.
      self.clear_panes(site);
      return;
    }
    for (id, cell) in stuck {
      let thing = self.entities.get(id).expect("it was listed just now");
      let at = thing.body.aabb().center();
      self.story.rings.push((tower as u8, at));
      let flown = flights.iter().find(|flight| flight.0 == id);
      let speed = flown.map_or(0.0, |(_, from, to)| (*to - *from).length());
      let free = at + (at - cell.center()) * BESIDE;
      let out = outward(area.center(), at);
      self.throw_off(id, free, out, speed);
    }
  }

  /// Whether he stands in the crown of the tower at `site`, from the gallery
  /// up, where an arrow at its glass counts. Not one who is dead.
  fn is_in_crown(&self, site: &TowerSite) -> bool {
    let feet = BlockPos::containing(self.player.body.pos);
    !self.player.dead && site.crown().contains(feet)
  }

  /// Has the arrow `id`, which came with `speed`, fly on from `at` along
  /// `out`, slower and never downward.
  fn throw_off(&mut self, id: EntityId, at: Vec3, out: Vec3, speed: f64) {
    let speed = (speed * KEEPS).max(LEAST_SPEED);
    self.entities.turn_arrow(id, at, out * speed);
  }

  /// The crystal of the tower `tower`, whose glass is broken, hurts him once
  /// if he is in its way as it falls.
  fn fall_on_him(&mut self, tower: usize, site: &TowerSite) {
    let state = self.level.dragon.towers[tower];
    let done = self.story.grazed & (1 << tower) != 0;
    if state.clock >= Tower::LANDS || done || !self.is_there() {
      return;
    }
    let Some(pose) = crystal_of(site, &state, 0.0) else {
      return;
    };
    let (half, high) = CRYSTAL_HALF;
    let size = Vec3::new(half, high, half);
    let crystal = Aabb::new(pose.at - size, pose.at + size);
    if !crystal.intersects(&self.player.body.aabb()) {
      return;
    }
    self.story.grazed |= 1 << tower;
    let source = DamageSource::new(DamageType::FallingBlock).at(pose.at);
    self
      .player
      .hurt(&source, FALLS_ON_HIM, &mut self.world, &mut self.rng);
  }

  /// Whether there is a body that anything can meet: he lives and is no
  /// spectator.
  pub(super) fn is_there(&self) -> bool {
    !self.player.dead && self.player.game_mode != GameMode::Spectator
  }

  /// The cell of his feet, by which it is asked whether he is in the tower
  /// at `site`. The tower ends with the highest layer of the End, on which
  /// he can build. Who stands there, or jumps, is over the chimney too.
  pub(super) fn feet_at(&self, site: &TowerSite) -> BlockPos {
    let mut feet = BlockPos::containing(self.player.body.pos);
    let [_, top, _] = site.body().hi;
    if (top + 1..=top + JUMPS).contains(&feet.y) {
      feet.y = top;
    }
    feet
  }

  /// The crystal of the tower `tower` blows up on the floor of its well. The
  /// ring of its fire runs outward from there, and the harm comes with it
  /// (`run_blasts`; R703).
  pub(super) fn blast(&mut self, tower: usize) {
    self.story.blasts[tower] = Some(0);
  }

  /// Tick step of the story: the rings of the blasts run on by a tick, as
  /// fast as the one that is drawn. Each reaches him once, and none goes
  /// further than `BLAST_REACH` (R703).
  pub(super) fn run_blasts(&mut self) {
    for tower in 0..self.story.blasts.len() {
      let Some(ticks) = self.story.blasts[tower] else {
        continue;
      };
      let ticks = ticks + 1;
      // The tick in which the ring is nearest to him, and not the next one.
      let far = f64::from(BURST_SPEED) * (f64::from(ticks) + 0.5);
      let site = self.generator.stage_plan().tower(tower);
      let reached = self.is_there() && self.blast_way(&site) <= far;
      if reached {
        self.meet_blast(&site);
      }
      let over = reached || far >= BLAST_REACH;
      self.story.blasts[tower] = (!over).then_some(ticks);
    }
  }

  /// The blocks from the middle of the floor of the tower at `site` to the
  /// middle of his body. The well is a chimney: whoever is still in the
  /// tower is no further from its fire than `CHIMNEY`.
  fn blast_way(&self, site: &TowerSite) -> f64 {
    let from = self.player.body.aabb().center();
    let away = (from - site.floor().center()).length();
    if site.body().contains(self.feet_at(site)) {
      away.min(CHIMNEY)
    } else {
      away
    }
  }

  /// The ring of the blast of the tower at `site` reaches him (section 24.2
  /// of the design; R703). It hurts him by his distance, whatever wall is
  /// between, and throws him away. One who is still in the tower is thrown
  /// out of it.
  ///
  /// The harm is magic: neither armour nor what it is enchanted with nor a
  /// shield does anything against it, only Resistance. No difficulty changes
  /// it, and it never takes his last half heart.
  fn meet_blast(&mut self, site: &TowerSite) {
    let away = self.blast_way(site);
    if away >= BLAST_REACH {
      return;
    }
    let inside = site.body().contains(self.feet_at(site));
    let from = self.player.body.aabb().center();
    self.player.leave_boat(&self.world);
    let before = self.player.body.velocity;
    let player = &mut self.player;
    let has = player.health + player.absorption;
    let harm = (blast_harm(away) as f32).min(has - BLAST_LEAVES);
    if harm > 0.0 {
      let magic = DamageSource::new(DamageType::Magic).past_enchantments();
      player.hurt(&magic, harm, &mut self.world, &mut self.rng);
    }
    let out = outward(site.floor().center(), from);
    let up = |by: f64| Vec3::new(0.0, by, 0.0);
    let body = &mut self.player.body;
    body.velocity = if inside {
      let (level, high) = THROWN_OUT;
      out * level + up(high)
    } else {
      let push = BLAST_PUSH * (1.0 - away / BLAST_REACH);
      before + out * push + up(push / 2.0)
    };
    body.on_ground = false;
    self.story.thrown = None;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    ArmorMaterial, ArmorPiece, Content, Enchantment, ItemKind, RockKind,
    StatusEffect,
  };
  use haiku_items::ItemStack;
  use haiku_player::EffectInstance;
  use haiku_world::Difficulty;

  use super::super::stage_fixture::{
    at_the_glass, in_the_end, kind, load, put, rim, saved,
  };
  use super::super::stronghold_fixture::{scratch, stand};
  use super::super::travel::block_feet;
  use super::*;

  /// The number of the tower that these tests climb: the Stack.
  const STACK: usize = 3;

  /// How far that tower is.
  fn stage_of(session: &Session) -> TowerStage {
    session.level.dragon.towers[STACK].stage
  }

  /// One tick of the story and after it one of the entities, in the order in
  /// which the session has them. Returns how often a crystal rang.
  fn tick(session: &mut Session, site: &TowerSite) -> usize {
    session.tick_story();
    session.tick_entities(&site.chunks());
    session.story.rings.len()
  }

  /// Shoots an arrow of the player from `from` with `velocity`.
  fn shoot(session: &mut Session, from: Vec3, velocity: Vec3) -> EntityId {
    let owner = Some(EntityId::PLAYER);
    session.entities.shoot_arrow(from, velocity, false, owner)
  }

  /// The middle of the box of the arrow `id`.
  fn place_of(session: &Session, id: EntityId) -> Vec3 {
    let thing = session.entities.get(id).expect("the arrow is there");
    thing.body.aabb().center()
  }

  #[test]
  fn r644_a_glass_breaks_when_one_pane_is_gone_whatever_took_it() {
    let dir = scratch("r644_pane");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let panes: Vec<BlockPos> = site.glass().cells().collect();
    assert_eq!(panes.len(), 25);
    assert!(panes.iter().all(|at| kind(&session, *at) == BRITTLE));
    for _ in 0..5 {
      session.tick_story();
    }
    assert_eq!(stage_of(&session), TowerStage::Whole);
    put(&mut session, panes[7], BlockKind::Air);
    // Behind the loading screen nobody looks.
    session.curtain = true;
    session.tick_story();
    assert_eq!(stage_of(&session), TowerStage::Whole);
    session.curtain = false;
    session.tick_story();
    let tower = session.level.dragon.towers[STACK];
    assert_eq!((tower.stage, tower.clock), (TowerStage::Broken, 1));
    let gone = |at: &BlockPos| kind(&session, *at) == BlockKind::Air;
    assert!(panes.iter().all(gone), "all of them go at once");
    let others = &session.level.dragon.towers[..STACK];
    assert!(others.iter().all(|tower| tower.stage == TowerStage::Whole));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_glass_that_is_not_there_yet_breaks_nothing() {
    let dir = scratch("r644_no_glass_yet");
    let (mut session, plan) = in_the_end(&dir);
    let site = plan.tower(STACK);
    stand(&mut session, rim(&site));
    let [a, b, c, last] = site.chunks();
    session.tick_story();
    load(&mut session, [a, b, c]);
    session.tick_story();
    // New land is `Full` a moment before the stage is raised in it, or so it
    // would be if somebody took it in by another way.
    let bare = saved(last, &[], Vec::new()).chunk;
    session.world.insert_chunk(bare);
    session.tick_story();
    // And after `dragon reset` the old stones are still to go.
    let patch = StonePatch(StonePatch::RAISED | StonePatch::ANEW);
    session.level.dragon.set_patch(last, patch);
    session.tick_story();
    assert_eq!(session.level.dragon.glasses_broken(), 0);
    // Raised it counts, and it lacks its panes.
    let patch = StonePatch(StonePatch::RAISED);
    session.level.dragon.set_patch(last, patch);
    session.tick_story();
    assert_eq!(stage_of(&session), TowerStage::Broken);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_an_arrow_breaks_the_glass_from_the_crown_of_its_own_tower_alone() {
    for place in ["own", "next", "hall"] {
      let dir = scratch(&format!("r644_arrow_{place}"));
      let (mut session, site) = at_the_glass(&dir, STACK);
      let next = session.generator.stage_plan().tower(2);
      stand(
        &mut session,
        match place {
          "own" => rim(&site),
          "next" => rim(&next),
          _ => block_feet(site.floor().add(0, 1, 0)),
        },
      );
      // Onto a pane in the corner, beside the crystal.
      let glass = space_of(&site.glass());
      let over = glass.min + Vec3::new(0.5, 4.0, 0.5);
      shoot(&mut session, over, Vec3::new(0.0, -2.0, 0.0));
      let rang: usize = (0..30).map(|_| tick(&mut session, &site)).sum();
      if place == "own" {
        assert_eq!(stage_of(&session), TowerStage::Broken);
        assert_eq!(rang, 0);
      } else {
        assert_eq!(stage_of(&session), TowerStage::Whole, "{place}");
        assert_eq!(rang, 1, "{place}: it answers");
      }
      let stuck = session.entities.arrows_stuck_in(glass);
      assert!(stuck.is_empty(), "{place}: none stays in the glass");
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r644_an_arrow_at_the_crystal_rings_once_and_is_thrown_off() {
    let dir = scratch("r644_ring");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let area = space_of(&site.crystal());
    let middle = area.center();
    let from = middle - Vec3::new(7.5, 0.25, 0.0);
    let id = shoot(&mut session, from, Vec3::new(2.5, 0.0, 0.0));
    let mut met = Vec::new();
    for _ in 0..40 {
      tick(&mut session, &site);
      met.extend(session.story.rings.iter().copied());
    }
    assert_eq!(met.len(), 1, "{met:?}");
    let (tower, at) = met[0];
    assert_eq!(usize::from(tower), STACK);
    assert!((at.x - area.min.x).abs() < 1e-6, "on its west side: {at:?}");
    assert!(place_of(&session, id).x < area.min.x, "it went back");
    // One that drops onto it from above comes down beside the glass.
    let over = Vec3::new(middle.x, area.max.y + 3.0, middle.z);
    shoot(&mut session, over, Vec3::new(0.0, -0.3, 0.0));
    let rang: usize = (0..80).map(|_| tick(&mut session, &site)).sum();
    assert!(rang >= 1);
    assert_eq!(stage_of(&session), TowerStage::Whole, "he is in the crown");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_blow_at_the_crystal_rings_when_nothing_is_between() {
    let dir = scratch("r644_blow");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let area = space_of(&site.crystal());
    session.player.body.yaw = 90.0;
    session.player.body.pitch = 0.0;
    session.player.ticks_since_swing = 3;
    session.tick_story();
    assert!(session.story.rings.is_empty(), "he has not struck");
    session.player.ticks_since_swing = 0;
    session.tick_story();
    let [(tower, at)] = session.story.rings[..] else {
      panic!("it rings once, but {:?}", session.story.rings);
    };
    assert_eq!(usize::from(tower), STACK);
    assert!((at.x - area.max.x).abs() < 1e-6, "{at:?}");
    // A stone of his between them takes the blow, and a look to the other
    // side meets nothing.
    let eye = BlockPos::containing(session.player.eye_pos());
    let stone = BlockKind::Rock(RockKind::Cobblestone);
    put(&mut session, eye.add(-1, 0, 0), stone);
    session.tick_story();
    assert!(session.story.rings.is_empty());
    put(&mut session, eye.add(-1, 0, 0), BlockKind::Air);
    session.player.body.yaw = 270.0;
    session.tick_story();
    assert!(session.story.rings.is_empty());
    assert_eq!(stage_of(&session), TowerStage::Whole);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_falling_crystal_strikes_him_once() {
    let dir = scratch("r644_falls_on_him");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let state = Tower {
      stage: TowerStage::Broken,
      clock: 38,
      struck: 0,
    };
    session.level.dragon.towers[STACK] = state;
    let pose = crystal_of(&site, &state, 0.0).expect("it falls");
    let full = session.player.health;
    stand(&mut session, pose.at + Vec3::new(3.0, 0.0, 0.0));
    session.fall_on_him(STACK, &site);
    assert_eq!(session.player.health, full, "it falls past him");
    stand(&mut session, pose.at - Vec3::new(0.0, 1.0, 0.0));
    session.fall_on_him(STACK, &site);
    let left = session.player.health;
    assert!((full - left - FALLS_ON_HIM).abs() < 1e-3, "{left}");
    session.player.damage_window.invul_ticks = 0;
    session.fall_on_him(STACK, &site);
    assert_eq!(session.player.health, left, "once");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// Has the crystal of the Stack blow up now, and lets the ring of it run
  /// until it is past everybody. Returns the ticks after which it has
  /// reached him: 7 when it did not.
  fn blow_up(session: &mut Session) -> u32 {
    session.blast(STACK);
    (1..=6)
      .find(|_| {
        session.player.body.velocity = Vec3::ZERO;
        session.player.body.on_ground = true;
        session.run_blasts();
        !session.player.body.on_ground
      })
      .unwrap_or(7)
  }

  #[test]
  fn r703_the_points_of_the_blast_are_whole_up_to_37_blocks() {
    for (away, points) in [
      (0.0, 10.0),
      (20.0, 10.0),
      (27.0, 10.0),
      (37.0, 10.0),
      (38.5, 5.0),
      (39.7, 1.0),
      (40.0, 0.0),
      (200.0, 0.0),
    ] {
      let harm = blast_harm(away);
      assert!((harm - points).abs() < 1e-9, "{harm} at {away}");
    }
  }

  #[test]
  fn r644_the_well_is_a_chimney_and_beyond_40_there_is_nothing() {
    let dir = scratch("r644_blast");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let full = session.player.health;
    let floor = site.floor();
    let mut at = |feet: Vec3, mode: GameMode| {
      session.player.set_game_mode(mode);
      session.player.health = full;
      session.player.damage_window.invul_ticks = 0;
      stand(&mut session, feet);
      let ticks = blow_up(&mut session);
      assert_eq!(session.story.blasts, [None; 4], "it is past him");
      let player = &session.player;
      assert!(!player.dead);
      (full - player.health, player.body.velocity, ticks)
    };
    let survives = GameMode::Survival;
    // On the rim, 113 blocks over the floor: as from 20, and thrown out.
    let (harm, velocity, ticks) = at(rim(&site), survives);
    assert!((harm - 10.0).abs() < 1e-3, "{harm}: five hearts");
    assert!((velocity - Vec3::new(1.6, 0.6, 0.0)).length() < 1e-9);
    assert_eq!(ticks, 3, "20 blocks at 7 in a tick");
    // Nor is there a refuge on the highest layer of the End, onto which he
    // has built four blocks from the rim, nor in a jump there.
    for up in [4.0, 5.2] {
      let high = rim(&site) + Vec3::new(0.0, up, 0.0);
      let (harm, velocity, _) = at(high, survives);
      assert!((harm - 10.0).abs() < 1e-3, "{harm}, {up} over the rim");
      assert!(velocity.x > 1.5, "{velocity:?}");
    }
    // Who flies over it is out of reach.
    let nothing = (0.0, Vec3::ZERO, 7);
    let high = rim(&site) + Vec3::new(0.0, 7.0, 0.0);
    assert_eq!(at(high, survives), nothing);
    // Beside the crystal it is five hearts too, and at once.
    let (harm, _, ticks) = at(block_feet(floor.add(1, 1, 0)), survives);
    assert!((harm - 10.0).abs() < 1e-3 && ticks == 1, "{harm}, {ticks}");
    // On the ground outside it goes by the distance: whole where the wave
    // sets him down, less at the edge of it.
    for (blocks, wanted) in [(27, 4), (38, 5)] {
      let feet = block_feet(floor.add(blocks, -3, 0));
      let body = feet + Vec3::new(0.0, 0.9, 0.0);
      let away = (body - floor.center()).length();
      let (harm, velocity, ticks) = at(feet, survives);
      let points = blast_harm(away);
      assert!((f64::from(harm) - points).abs() < 1e-3, "{harm}");
      assert_eq!(points >= 10.0, blocks == 27, "{points}");
      let push = 2.0 * (1.0 - away / 40.0);
      let thrown = Vec3::new(push, push / 2.0, 0.0);
      assert!((velocity - thrown).length() < 1e-9, "{velocity:?}");
      assert_eq!(ticks, wanted, "{blocks} blocks away");
    }
    let feet = block_feet(floor.add(41, -3, 0));
    assert_eq!(at(feet, survives), nothing);
    // In Creative it throws and does not hurt, and a spectator is not there.
    let (harm, velocity, _) = at(rim(&site), GameMode::Creative);
    assert_eq!(harm, 0.0);
    assert!(velocity.x > 1.5);
    assert_eq!(at(rim(&site), GameMode::Spectator), nothing);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r703_the_blast_leaves_half_a_heart_and_only_resistance_helps() {
    let dir = scratch("r703_harm");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let feet = block_feet(site.floor().add(27, -3, 0));
    let c = Content::get();
    let mut left = |health: f32, absorption: f32, difficulty: Difficulty| {
      session.world.difficulty = difficulty;
      session.player.health = health;
      session.player.absorption = absorption;
      session.player.damage_window.invul_ticks = 0;
      stand(&mut session, feet);
      assert_eq!(blow_up(&mut session), 4);
      assert!(!session.player.dead);
      (session.player.health, session.player.absorption)
    };
    // No difficulty changes it, and it never kills.
    let normal = Difficulty::Normal;
    for hard in
      [Difficulty::Peaceful, Difficulty::Easy, normal, Difficulty::Hard]
    {
      assert_eq!(left(20.0, 0.0, hard), (10.0, 0.0), "{hard:?}");
      assert_eq!(left(10.0, 0.0, hard), (1.0, 0.0), "{hard:?}");
      assert_eq!(left(3.0, 0.0, hard), (1.0, 0.0), "{hard:?}");
      assert_eq!(left(1.0, 0.0, hard), (1.0, 0.0), "{hard:?}");
      assert_eq!(left(0.5, 0.0, hard), (0.5, 0.0), "{hard:?}");
      // The yellow hearts go first.
      assert_eq!(left(2.0, 4.0, hard), (1.0, 0.0), "{hard:?}");
      assert_eq!(left(20.0, 16.0, hard), (20.0, 6.0), "{hard:?}");
    }
    // Armour, enchanted as well as may be, does nothing against it.
    for piece in ArmorPiece::ALL {
      let kind = ItemKind::Armor(piece, ArmorMaterial::Netherite);
      let ward = vec![(Enchantment::Protection, 4)];
      let stack = ItemStack::of(kind, 1, c).with_enchants(ward, c);
      *session.player.inventory.worn_mut(piece) = Some(stack);
    }
    let mut left = |health: f32| {
      session.world.difficulty = normal;
      session.player.health = health;
      session.player.absorption = 0.0;
      session.player.damage_window.invul_ticks = 0;
      stand(&mut session, feet);
      blow_up(&mut session);
      session.player.health
    };
    assert_eq!(left(20.0), 10.0, "armour does nothing");
    let two = EffectInstance::timed(StatusEffect::Resistance, 1, 200);
    session.player.effects.add(two);
    let mut left = |health: f32| {
      session.player.health = health;
      session.player.damage_window.invul_ticks = 0;
      stand(&mut session, feet);
      blow_up(&mut session);
      session.player.health
    };
    assert!((left(20.0) - 14.0).abs() < 1e-4, "Resistance II");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_blast_takes_him_out_of_a_boat_and_throws_him() {
    let dir = scratch("r644_blast_boat");
    let (mut session, _) = at_the_glass(&dir, STACK);
    session.player.vehicle = Some(EntityId(77));
    assert!(blow_up(&mut session) < 7);
    assert_eq!(session.player.vehicle, None);
    assert!(session.player.body.velocity.horizontal_length() > 1.5);
    assert!(!session.player.body.on_ground);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
