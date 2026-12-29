//! The stones of the stage of the dragon in land that is loaded: its towers
//! and its island as they go, their lamps and their light, the pieces that
//! fall, and the crystals as they are drawn (docs/dragon_design.md, 7.3 and
//! 8.3; R640, R644).
//!
//! THE STONES FOLLOW THE RECORD and nothing else. This compares what the
//! record says of a tower with the look that its stones have, in every tick.
//! So it is all one whether a blast, a blow, 900 quiet ticks or a command
//! has brought the tower down. A chunk that comes from the files is brought
//! into agreement before it is here (`agree_loaded`). One that goes in the
//! middle of the work keeps the note of its old look, so the rest is done
//! when it is read again.
//!
//! WHAT FALLS IS SEEN AND NOT CALCULATED. The top of a tower is copied into
//! the yard and drawn in its place with a drift, as an End ship is. The true
//! stones go in the tick in which the copy lets go. The eight outer pieces
//! of the island lie in the yard a second time from the breaking of the lock
//! on.
//!
//! What lies in the containers of the stones that go falls where it was, and
//! once she has blown up it comes down round the cloth (`send_to_cloth`).
//! What his springs up there have fed dries up (`look_at_fluids_anew`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;
use std::f64::consts::TAU;
use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, ChunkRect, DimensionHeights, DimensionId,
  DragonAct, Drift, PosSet, ShipSight, StonePatch, Tower, TowerLook,
  TowerStage, Vec3, CHUNK_WIDTH,
};
use haiku_gen::{StagePiece, StagePlan, TowerSite};
use haiku_mobs::EndSight;
use haiku_world::SetBlockFlags;

use super::crystals::{crystal_of, space_of};
use super::voyage::FULL_RINGS;
use super::Session;
use crate::arrival::Landing;
use crate::stone_agree::{cell_at, further};
use crate::tower_fall::TowerFall;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The towers of the stage.
const TOWERS: usize = 4;

/// The ticks after the blast in which the copy of the top lets go and the
/// true top is taken away, and in which the copy has gone into the ground
/// (section 7.3 of the design; APPROX, R644).
const LETS_GO: u32 = 6;

/// See `LETS_GO`.
const HAS_FALLEN: u32 = 66;

/// How far the top falls: so many layers times the square of the ticks since
/// it let go, which is as fast as he falls (section 7.3; APPROX, R644).
const TOP_FALLS: f64 = 0.032;

/// The stones of a tower that change in a tick after the blast, from above,
/// and those that all go in one, as the 775 of the hardest blow do (section
/// 7.3; APPROX, R644).
const STONES_A_TICK: (usize, usize) = (500, 800);

/// How fast the ring runs outward behind which the island goes, in blocks a
/// tick (section 8.3; APPROX, R644).
const RING_SPEED: f64 = 2.4;

/// The time that the razing of the island may take in one tick (section 8.3;
/// APPROX, R644). A chunk that has begun is finished.
const RAZE_LIMIT: Duration = Duration::from_millis(4);

/// The tick after the explosion from which on the light of the land under
/// the island evens out, and the chunks of it in a tick (section 8.3;
/// APPROX, R644).
const LIGHT_FROM: u32 = 75;

/// See `LIGHT_FROM`.
const LIGHT_A_TICK: usize = 5;

/// The ticks after the explosion in which the outer pieces of the island let
/// go, and in which they are gone (section 8.3; APPROX, R644).
const PIECES: (u32, u32) = (62, 282);

/// How a piece flies: its speed level in the end, in blocks a tick, the
/// ticks in which it comes to it, and the share of the square of the ticks
/// that it has sunk by (section 8.3; APPROX, R644).
const FLUNG: (f64, f64, f64) = (1.8, 12.0, 0.004);

/// The blocks by which a piece lies too deep until its moment comes. So it
/// gets its meshes and is not seen (section 8.3; APPROX, R644).
const TOO_DEEP: f64 = 2_000.0;

/// How far off the crystals are drawn, in blocks, counted level (APPROX,
/// R644): the far towers from the near rim, with a hundred to spare.
const CRYSTALS_SEEN: f64 = 400.0;

/// How a crystal swings that was struck: by how many degrees, in how many
/// ticks once to and fro, and after how many it is still (section 7.1;
/// APPROX, R644).
const SWINGS: (f64, f64, u32) = (8.0, 10.0, 20);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What there is still to do on the stones, and what falls (R640, R644).
/// Runtime only: a chunk that comes from the files is brought into agreement
/// with the record of the story.
#[derive(Debug, Default)]
pub(super) struct StoneWatch {
  /// The four towers, in the order of the record.
  towers: [TowerFall; TOWERS],
  /// The ticks since the island began to go, `None` while it stands.
  since: Option<u32>,
  /// The loaded chunks that are still to be razed, the next one last.
  razing: Vec<ChunkPos>,
  /// Those whose light is still to even out, the next one first.
  dark: VecDeque<ChunkPos>,
  /// Which of the outer pieces lay ready as she blew up, one bit each by
  /// their numbers. The others are not shown: they would come out of
  /// nothing.
  pieces: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far the top of a tower has fallen `ticks` after it was lifted.
fn top_down(ticks: u32) -> f64 {
  TOP_FALLS * f64::from(ticks.saturating_sub(LETS_GO)).powi(2)
}

/// How far out and how far down the outer piece `number` is, `ticks` after
/// the explosion. A piece sinks up to a tenth faster or slower than the next
/// one, by its number.
fn flung(number: usize, ticks: u32) -> (f64, f64) {
  let (speed, slow, sinks) = FLUNG;
  let ticks = f64::from(ticks.saturating_sub(PIECES.0));
  let out = speed * (ticks - slow + slow * (-ticks / slow).exp());
  let share = 0.9 + 0.2 * ((number * 3) % 8) as f64 / 7.0;
  (out, share * sinks * ticks * ticks)
}

/// How far a crystal leans aside by its swing, in radians, `ticks` after it
/// was struck.
fn swing(ticks: f64) -> f64 {
  let (degrees, period, still) = SWINGS;
  let share = (1.0 - ticks / f64::from(still)).max(0.0);
  degrees.to_radians() * share * (TAU * ticks / period).sin()
}

/// The level distance of the middle of the chunk `pos` from `middle`.
fn away_from(middle: BlockPos, pos: ChunkPos) -> f64 {
  let half = CHUNK_WIDTH / 2;
  let at = BlockPos::new(
    pos.min_block_x() + half - middle.x,
    0,
    pos.min_block_z() + half - middle.z,
  );
  f64::from(at.x).hypot(f64::from(at.z))
}

/// The bit of the piece `number` in `StoneWatch::pieces`.
fn bit_of(number: usize) -> u32 {
  1 << number
}

/// The outer pieces of the island by their numbers, without the four places
/// for the tops of the towers.
fn outer_pieces() -> impl Iterator<Item = usize> {
  TOWERS..StagePiece::COUNT
}

// The towers.
impl Session {
  /// Tick step after that of the story: the lamps, the towers, the island
  /// and the light. It goes on behind the loading screen too, since the
  /// clocks of the story stand still there and the land does not wait.
  pub(super) fn tick_stones(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    self.note_rings();
    if self.level.dragon.stage_stands() {
      self.stones.since = None;
      self.stones.razing.clear();
      self.stones.dark.clear();
      self.stones.pieces = 0;
      for tower in 0..TOWERS {
        self.put_out_lamps(tower);
        self.tick_tower(tower);
      }
    } else {
      self.tick_island();
    }
  }

  /// Does all the work on the stones that is left, at once and without a
  /// show: for the last save of a session, right before its light is
  /// finished, and when he leaves the End.
  pub(super) fn settle_stones(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    if self.level.dragon.stage_stands() {
      for tower in 0..TOWERS {
        self.settle_tower(tower);
      }
      return;
    }
    if self.stones.since.is_none() {
      self.begin_to_raze();
    }
    while let Some(pos) = self.stones.razing.pop() {
      self.raze_chunk(pos);
    }
    while let Some(pos) = self.stones.dark.pop_front() {
      self.world.even_light(pos);
    }
  }

  /// Brings the stones to their end and forgets them: he leaves the End.
  /// Where he comes back every chunk is read anew, and no piece falls any
  /// more.
  pub(super) fn leave_stones(&mut self) {
    self.settle_stones();
    self.stones = StoneWatch::default();
  }

  /// Has the crystals swing that rang in this tick.
  fn note_rings(&mut self) {
    for fall in &mut self.stones.towers {
      let (_, _, still) = SWINGS;
      let swings = fall.rung.map(|ticks| ticks + 1);
      fall.rung = swings.filter(|ticks| *ticks < still);
    }
    for (tower, _) in &self.story.rings {
      self.stones.towers[usize::from(*tower)].rung = Some(0);
    }
  }

  /// Puts out the lamps of the tower `tower` that its falling crystal has
  /// passed, and all of them once it lies on the floor. They stay out in the
  /// ruin too, also in one that is raised as a ruin.
  fn put_out_lamps(&mut self, tower: usize) {
    let state = self.level.dragon.towers[tower];
    if state.stage == TowerStage::Whole {
      return;
    }
    let c = self.world.content();
    let site = self.generator.stage_plan().tower(tower);
    let falls = state.clock < Tower::LANDS;
    let pose = crystal_of(&site, &state, 0.0).filter(|_| falls);
    let passed = pose.map_or(f64::NEG_INFINITY, |pose| pose.at.y);
    for (layer, [u, h, v]) in site.lamps() {
      if f64::from(*layer) < passed {
        continue;
      }
      let at = site.floor().add(*u, *h, *v);
      let lamp = self.world.block(at).filter(|_| self.is_full(at.chunk()));
      let shines = lamp.is_some_and(|lamp| {
        c.blocks.kind_of(lamp) == BlockKind::ShipLamp
          && c.blocks.value(lamp, PropertyKey::Lit) == Some(1)
      });
      if let Some(lamp) = lamp.filter(|_| shines) {
        let dead = c.blocks.with_value(lamp, PropertyKey::Lit, 0);
        self.write_stone(at, dead);
      }
    }
  }

  /// Writes `state` into the loaded cell `at` with its light, and nothing
  /// that stands beside it takes notice.
  ///
  /// # Panics
  ///
  /// When the cell is not loaded.
  fn write_stone(&mut self, at: BlockPos, state: BlockStateId) {
    self
      .world
      .set_block(at, state, SetBlockFlags::LIGHT)
      .unwrap_or_else(|e| panic!("a loaded stone {at:?} stays: {e:?}"));
  }

  /// One tick of the tower `tower`. When the record has it fall further than
  /// its stones show, its top is lifted, goes, and comes down as one piece,
  /// and what stands under it follows from above.
  fn tick_tower(&mut self, tower: usize) {
    let want = self.level.dragon.towers[tower].look();
    let fall = &mut self.stones.towers[tower];
    if fall.look == want && fall.top.is_none() && is_done(fall) {
      return;
    }
    if want == TowerLook::default() {
      // The stage was raised anew.
      self.drop_copy(tower);
      let rung = self.stones.towers[tower].rung;
      let whole = TowerFall::default();
      self.stones.towers[tower] = TowerFall { rung, ..whole };
      return;
    }
    if let Some(ticks) = fall.top {
      let ticks = ticks + 1;
      fall.top = Some(ticks);
      if ticks == LETS_GO {
        self.raze_top(tower);
      } else if ticks >= HAS_FALLEN {
        self.drop_copy(tower);
      }
    } else if !fall.look.blown && self.has_top(tower) {
      self.lift_top(tower);
      return;
    }
    let fall = &self.stones.towers[tower];
    if fall.top.is_some_and(|ticks| ticks < LETS_GO) {
      return;
    }
    if fall.left.is_empty() && fall.look != want {
      self.begin_stones(tower, want);
    }
    let (some, all) = STONES_A_TICK;
    let few = self.stones.towers[tower].left.len() <= all;
    self.go_on_with(tower, if few { all } else { some });
  }

  /// Brings the loaded stones of the tower `tower` to where the record has
  /// them, all at once.
  fn settle_tower(&mut self, tower: usize) {
    let want = self.level.dragon.towers[tower].look();
    self.drop_copy(tower);
    if want == TowerLook::default() {
      return;
    }
    if self.has_top(tower) {
      self.raze_top(tower);
    }
    // What is under way comes first: the next look is counted from the one
    // that it leads to.
    self.go_on_with(tower, usize::MAX);
    if self.stones.towers[tower].look != want {
      self.begin_stones(tower, want);
      self.go_on_with(tower, usize::MAX);
    }
  }

  /// The chunks of the tower at `site` that are loaded with its top on.
  fn topped(&self, site: &TowerSite) -> Vec<ChunkPos> {
    let has_it = |pos: &ChunkPos| {
      let patch = self.level.dragon.patch(*pos);
      self.is_full(*pos) && is_raised(patch) && !patch.look().blown
    };
    site.chunks().into_iter().filter(has_it).collect()
  }

  /// Whether some of the top of the tower `tower` stands in loaded land.
  fn has_top(&self, tower: usize) -> bool {
    let site = self.generator.stage_plan().tower(tower);
    !self.topped(&site).is_empty()
  }

  /// Copies the top of the tower `tower` into the yard as it stands now, and
  /// lets the time begin to run in which it falls. Is some of its land or of
  /// the yard not there, it goes without a copy.
  ///
  /// # Panics
  ///
  /// When a chunk of the yard is gone that was `Full` just now.
  fn lift_top(&mut self, tower: usize) {
    let site = self.generator.stage_plan().tower(tower);
    let place = StagePiece::new(tower).chunks();
    let whole = self.topped(&site).len() == site.chunks().len();
    let ready = whole && place.positions().all(|pos| self.is_full(pos));
    if ready {
      let [low, ..] = site.chunks();
      for from in site.chunks() {
        let (dx, dz) = (from.x - low.x, from.z - low.z);
        let to = ChunkPos::new(place.lo.x + dx, place.lo.z + dz);
        let room = self.world.chunk(to).expect("it is full");
        if !room.is_bare_in(TowerSite::TOP) {
          // What is left of an older one.
          self.world.raze(to, TowerSite::TOP, &[]);
        }
        self.world.lift(from, to, TowerSite::TOP);
      }
    }
    let fall = &mut self.stones.towers[tower];
    fall.top = Some(0);
    fall.copied = ready;
  }

  /// Forgets the copy of the top of the tower `tower`. Its place in the yard
  /// is empty again.
  fn drop_copy(&mut self, tower: usize) {
    let fall = &mut self.stones.towers[tower];
    fall.top = None;
    if !std::mem::take(&mut fall.copied) {
      return;
    }
    for pos in StagePiece::new(tower).chunks().positions() {
      if self.world.chunk(pos).is_some() {
        self.world.raze(pos, TowerSite::TOP, &[]);
      }
    }
  }

  /// Takes the true top of the tower `tower` away: all over 40 layers up, in
  /// a mixed chunk but for what is not of the plan.
  fn raze_top(&mut self, tower: usize) {
    let site = self.generator.stage_plan().tower(tower);
    let chunks = self.topped(&site);
    for &pos in &chunks {
      self.clear_sections(pos, TowerSite::TOP);
    }
    for &pos in &chunks {
      self.world.even_light(pos);
      self.look_at_fluids_anew(pos);
    }
    self.let_arrows_fall(space_of(&site.body()));
  }

  /// Works out which stones of the tower `tower` change in the loaded chunks
  /// until it looks as `want` says. What waited of an older look is out of
  /// date.
  fn begin_stones(&mut self, tower: usize, want: TowerLook) {
    let c = self.world.content();
    let plan = self.generator.stage_plan();
    let site = plan.tower(tower);
    let over = cell_at(site.floor().chunk(), *TowerSite::TOP.start(), 0).y;
    let mut left = Vec::new();
    let mut chunks = Vec::new();
    for pos in plan.chunks() {
      if plan.tower_of(pos) != Some(tower) || !self.is_full(pos) {
        continue;
      }
      let patch = self.level.dragon.patch(pos);
      let (from, to) = (patch.look(), further(patch.look(), want));
      if !is_raised(patch) || from == to {
        continue;
      }
      // Its top is gone already, and nothing falls beside the tower.
      let topped = site.chunks().contains(&pos);
      let cells = plan.changes(pos, from, to, c).into_iter();
      left.extend(cells.filter(|(at, ..)| !topped || at.y < over));
      chunks.push(pos);
    }
    left.sort_by_key(|(at, ..)| (at.y, at.z, at.x));
    let fall = &mut self.stones.towers[tower];
    fall.look = want;
    fall.left = left;
    fall.chunks = chunks;
    fall.waits.clear();
  }

  /// Changes the next stones of the tower `tower`, `most` of them, and notes
  /// in the record that its chunks look as it does when none is left.
  ///
  /// A cell changes only while it holds the kind of block that the plan had
  /// there: what he has built or dug below stays his. A stone that would lie
  /// in his body waits until he is out of it.
  fn go_on_with(&mut self, tower: usize, most: usize) {
    let fall = &mut self.stones.towers[tower];
    if is_done(fall) {
      return;
    }
    let from = fall.left.len().saturating_sub(most);
    let mut due = fall.left.split_off(from);
    due.reverse();
    let mut waits = Vec::new();
    let again = std::mem::take(&mut fall.waits);
    for (at, was, is) in due.into_iter().chain(again) {
      if is != BlockStateId::AIR && self.is_in_him(at) {
        waits.push((at, was, is));
      } else {
        self.change_stone(at, was, is);
      }
    }
    let fall = &mut self.stones.towers[tower];
    fall.waits = waits;
    if !fall.left.is_empty() || fall.chunks.is_empty() {
      return;
    }
    let look = fall.look;
    for pos in std::mem::take(&mut fall.chunks) {
      // One that has gone meanwhile keeps its note, and is done as it comes
      // back.
      if self.is_full(pos) {
        let patch = self.level.dragon.patch(pos);
        let look = further(patch.look(), look);
        self.level.dragon.set_patch(pos, patch.with_look(look));
        self.look_at_fluids_anew(pos);
      }
    }
    let site = self.generator.stage_plan().tower(tower);
    self.let_arrows_fall(space_of(&site.body()));
  }

  /// Whether the cell `at` meets his body.
  fn is_in_him(&self, at: BlockPos) -> bool {
    let low = Vec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z));
    let cell = Aabb::new(low, low + Vec3::new(1.0, 1.0, 1.0));
    self.is_there() && self.player.body.aabb().intersects(&cell)
  }

  /// Writes `is` into the cell `at` when it still holds the kind of block of
  /// `was`. What lay in that spills.
  fn change_stone(
    &mut self,
    at: BlockPos,
    was: BlockStateId,
    is: BlockStateId,
  ) {
    let blocks = &self.world.content().blocks;
    let now = self.world.block(at).filter(|_| self.is_full(at.chunk()));
    let kept = now.is_some_and(|now| {
      blocks.kind_of(now) == blocks.kind_of(was) && now != is
    });
    if kept {
      self.spill(at);
      self.write_stone(at, is);
    }
  }

  /// Takes what lies in the container at `at`, whose block goes, if there is
  /// one. While the stage stands it falls where it was, and else it waits
  /// for the cloth.
  fn spill(&mut self, at: BlockPos) {
    if self.level.dragon.stage_stands() {
      self.lose_entry(at);
    } else {
      let stacks = self.take_entry(at);
      self.send_to_cloth(stacks);
    }
  }

  /// Empties `sections` of the loaded chunk `pos`, in a mixed chunk but for
  /// the cells that hold what the plan has there in none of its looks. What
  /// lay in the containers spills.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  fn clear_sections(
    &mut self,
    pos: ChunkPos,
    sections: RangeInclusive<usize>,
  ) {
    let patch = self.level.dragon.patch(pos);
    let left = if patch.has(StonePatch::MIXED) {
      self.foreign_in(pos, sections.clone())
    } else {
      Vec::new()
    };
    let kept: PosSet<BlockPos> = left.iter().map(|(at, _)| *at).collect();
    let low = cell_at(pos, *sections.start(), 0).y;
    let held = self.block_entities.in_chunk(pos).into_iter();
    let held: Vec<BlockPos> = held
      .map(|(at, _)| at)
      .filter(|at| at.y >= low && !kept.contains(at))
      .collect();
    for at in held {
      self.spill(at);
    }
    self.world.raze(pos, sections, &left);
  }

  /// The cells of `sections` of the loaded chunk `pos` that hold what the
  /// plan has there in none of its looks: it is his.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  fn foreign_in(
    &self,
    pos: ChunkPos,
    sections: RangeInclusive<usize>,
  ) -> Vec<(BlockPos, BlockStateId)> {
    let blocks = &self.world.content().blocks;
    let plan = self.generator.stage_plan();
    let chunk = self.world.chunk(pos).expect("a chunk to clear is loaded");
    let mut out = Vec::new();
    for si in sections {
      let states = chunk.section(si).states().into_iter().flatten();
      for (i, &state) in states.enumerate() {
        let at = cell_at(pos, si, i);
        let his = state != BlockStateId::AIR
          && !plan.owns(at, blocks.kind_of(state));
        if his {
          out.push((at, state));
        }
      }
    }
    out
  }
}

/// Whether the stage lies in a chunk with this patch.
fn is_raised(patch: StonePatch) -> bool {
  patch.has(StonePatch::RAISED)
    && !patch.has(StonePatch::RAZED)
    && !patch.has(StonePatch::ANEW)
}

/// Whether no stone of the tower is left to change.
fn is_done(fall: &TowerFall) -> bool {
  fall.left.is_empty() && fall.chunks.is_empty() && fall.waits.is_empty()
}

// The island.
impl Session {
  /// One tick of the island as it goes: behind the ring that runs outward
  /// its chunks are razed, the nearest first, and then the light of the land
  /// under it evens out.
  fn tick_island(&mut self) {
    let since = match self.stones.since {
      Some(ticks) => ticks.saturating_add(1),
      None => {
        self.begin_to_raze();
        0
      }
    };
    self.stones.since = Some(since);
    let middle = self.generator.stage_plan().middle();
    // Without the show it goes as fast as the time allows.
    let shows = self.level.dragon.act == DragonAct::Falling;
    let ring = if shows {
      RING_SPEED * f64::from(since)
    } else {
      f64::INFINITY
    };
    let limit = self.chunk_budget.map(|_| RAZE_LIMIT);
    let mark = Instant::now();
    while let Some(&pos) = self.stones.razing.last() {
      if away_from(middle, pos) > ring {
        break;
      }
      self.stones.razing.pop();
      self.raze_chunk(pos);
      if limit.is_some_and(|limit| mark.elapsed() >= limit) {
        break;
      }
    }
    // Light that comes to stones that go in a moment is made for nothing.
    let early = shows && since < LIGHT_FROM;
    if early || !self.stones.razing.is_empty() {
      return;
    }
    for _ in 0..LIGHT_A_TICK {
      let Some(pos) = self.stones.dark.pop_front() else {
        break;
      };
      self.world.even_light(pos);
    }
  }

  /// Lists the loaded chunks of the island that have still to go, and which
  /// of its outer pieces lie ready in the yard to be seen. It is known at
  /// the explosion alone: a world that opens in the middle of the fall has
  /// no island any more.
  fn begin_to_raze(&mut self) {
    for tower in 0..TOWERS {
      self.drop_copy(tower);
      self.stones.towers[tower] = TowerFall::default();
    }
    let middle = self.generator.stage_plan().middle();
    let mut razing: Vec<ChunkPos> = self
      .level
      .dragon
      .stones
      .iter()
      .filter(|(pos, patch)| is_raised(*patch) && self.is_full(*pos))
      .map(|(pos, _)| *pos)
      .collect();
    let far = |pos: &ChunkPos| away_from(middle, *pos);
    razing.sort_by(|a, b| far(b).total_cmp(&far(a)));
    let record = &self.level.dragon;
    let now = record.act == DragonAct::Falling && record.clock <= 1;
    let is_there = |number: &usize| {
      let mut chunks = StagePiece::new(*number).chunks().positions();
      now && chunks.all(|pos| self.is_full(pos))
    };
    let ready = outer_pieces().filter(is_there);
    let pieces = ready.fold(0, |all, number| all | bit_of(number));
    self.stones.razing = razing;
    self.stones.pieces = pieces;
    self.stones.dark.clear();
    self.stones.since = Some(0);
  }

  /// Razes the chunk `pos` of the island, whose stones go for good: all of
  /// it from section 9 up but for what is his in a mixed chunk. What lies in
  /// it waits for the cloth. One that has gone meanwhile is razed as it
  /// comes back.
  fn raze_chunk(&mut self, pos: ChunkPos) {
    let patch = self.level.dragon.patch(pos);
    if !self.is_full(pos) || !is_raised(patch) {
      return;
    }
    let last = DimensionHeights::END.section_count() - 1;
    self.clear_sections(pos, StagePlan::LID..=last);
    let razed = StonePatch(patch.0 | StonePatch::RAZED);
    self.level.dragon.set_patch(pos, razed);
    self.take_up(Some(pos));
    let low = cell_at(pos, StagePlan::LID, 0);
    let from = Vec3::new(
      f64::from(low.x),
      f64::from(low.y),
      f64::from(low.z),
    );
    let wide = f64::from(CHUNK_WIDTH);
    let high = f64::from(DimensionHeights::END.height);
    self.let_arrows_fall(Aabb::new(
      from,
      Vec3::new(from.x + wide, high, from.z + wide),
    ));
    self.stones.dark.push_back(pos);
    self.look_at_fluids_anew(pos);
  }
}

// What of it is seen, and what is loaded for it.
impl Session {
  /// The pieces of the stage that a frame draws at their drift
  /// (`ship_sights`): the tops of the towers as they fall, and the outer
  /// pieces of the island, which lie `TOO_DEEP` until she blows up. Behind
  /// the loading screen there is none, or the screen would wait for them.
  pub(super) fn piece_sights(&self) -> Vec<ShipSight> {
    let hidden = self.curtain || self.arrival.is_some();
    if hidden || self.dimension != DimensionId::End {
      return Vec::new();
    }
    let plan = self.generator.stage_plan();
    let sight = |piece: StagePiece, prev: Vec3, now: Vec3| {
      let home = piece.home(&plan);
      let drift = Drift {
        prev: home + prev,
        now: home + now,
      };
      ShipSight {
        id: piece.id(),
        chunks: piece.chunks(),
        drift,
      }
    };
    let mut out = Vec::new();
    for (tower, fall) in self.stones.towers.iter().enumerate() {
      let Some(ticks) = fall.top.filter(|_| fall.copied) else {
        continue;
      };
      let at = |ticks: u32| Vec3::new(0.0, -top_down(ticks), 0.0);
      let piece = StagePiece::new(tower);
      out.push(sight(piece, at(ticks.saturating_sub(1)), at(ticks)));
    }
    if self.waits_with_pieces() {
      let deep = Vec3::new(0.0, -TOO_DEEP, 0.0);
      let pieces = outer_pieces().map(StagePiece::new);
      out.extend(pieces.map(|piece| sight(piece, deep, deep)));
    }
    let Some(since) = self.stones.since.filter(|ticks| *ticks < PIECES.1)
    else {
      return out;
    };
    for number in outer_pieces() {
      if self.stones.pieces & bit_of(number) == 0 {
        continue;
      }
      let piece = StagePiece::new(number);
      let at = |ticks: u32| {
        let (far, down) = flung(number, ticks);
        piece.way() * far - Vec3::new(0.0, down, 0.0)
      };
      out.push(sight(piece, at(since.saturating_sub(1)), at(since)));
    }
    out
  }

  /// Whether the outer pieces are kept ready: from the breaking of the lock
  /// to the explosion, for one who is near.
  fn waits_with_pieces(&self) -> bool {
    let act = self.level.dragon.act;
    (DragonAct::LockBreaks..DragonAct::Falling).contains(&act)
      && self.near_stage()
  }

  /// The land that the story keeps loaded in the End, whatever the distance
  /// (`kept_rects`): the stage while he is on it, on his way or over the
  /// net, with the yard for the tops of the towers that stand, the outer
  /// pieces from the breaking of the lock on, and from then to his landing
  /// the cloth at the harbour with its neighbours.
  pub(super) fn story_rects(&self) -> Vec<ChunkRect> {
    let mut out = Vec::new();
    if self.dimension != DimensionId::End {
      return out;
    }
    let plan = self.generator.stage_plan();
    let whole = |number: usize| {
      StagePiece::new(number).chunks().grown(FULL_RINGS)
    };
    let trip = self.arrival.as_ref();
    let comes = trip.is_some_and(|trip| trip.landing == Landing::Stage);
    let up_there = comes
      || self.is_over_the_net()
      || plan.holds(self.player.body.pos);
    let record = &self.level.dragon;
    let shows = record.stage_stands() && up_there;
    if shows {
      // To the chunks that the light of its lamps reaches.
      let reach = StagePlan::REACH + CHUNK_WIDTH - 2;
      let middle = plan.middle();
      let stage = ChunkRect {
        lo: middle.add(-reach, 0, -reach).chunk(),
        hi: middle.add(reach, 0, reach).chunk(),
      };
      out.push(stage.grown(FULL_RINGS));
    }
    for (number, fall) in self.stones.towers.iter().enumerate() {
      let stands = record.towers[number].stage != TowerStage::Down;
      if fall.copied || (shows && stands) {
        out.push(whole(number));
      }
    }
    let falls = self.stones.since.is_some_and(|ticks| ticks < PIECES.1);
    if self.waits_with_pieces() {
      out.extend(outer_pieces().map(whole));
    } else if falls {
      let shown = |n: &usize| self.stones.pieces & bit_of(*n) != 0;
      out.extend(outer_pieces().filter(shown).map(whole));
    }
    let ends = (DragonAct::LockBreaks..=DragonAct::Falling)
      .contains(&record.act)
      && self.near_stage();
    if ends || self.is_falling() {
      let cloth = self.generator.harbour_town().cloth().chunk();
      out.push(ChunkRect::around(cloth, 1).grown(FULL_RINGS));
    }
    out
  }

  /// Puts the crystals that are left into `sight`, in the order of their
  /// towers, as they are `partial` of the way to the next tick: those whose
  /// tower is there to be seen. One that was struck swings.
  pub(super) fn show_crystals(&self, sight: &mut EndSight, partial: f32) {
    if !self.level.dragon.stage_stands() {
      return;
    }
    let plan = self.generator.stage_plan();
    let partial = f64::from(partial);
    let now = self.world.game_time as f64 + partial;
    let eye = self.place();
    for (number, tower) in self.level.dragon.towers.iter().enumerate() {
      let site = plan.tower(number);
      let floor = site.floor();
      let away = (eye - floor.center()).horizontal_length();
      if away > CRYSTALS_SEEN || !self.is_full(floor.chunk()) {
        continue;
      }
      let Some(mut pose) = crystal_of(&site, tower, now) else {
        continue;
      };
      if let Some(ticks) = self.stones.towers[number].rung {
        pose.lean += swing(f64::from(ticks) + partial);
      }
      sight.crystals.push(pose);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{Content, CookingStation, ItemKind};
  use haiku_items::{BlockEntity, Furnace, ItemStack};

  use super::super::menu_tests::dropped;
  use super::super::stage_fixture::{
    assert_same_land, at_the_glass, begin, chest_with, go_and_come,
    in_the_end, kind, kinds, land_of, load, nothing_hangs, put, read, round,
    saved,
  };
  use super::super::stronghold_fixture::{reopen, scratch, stand};
  use super::super::travel::{block_feet, end_arrival};
  use super::*;
  use crate::dragon_op::DragonOp;
  use crate::tower_deed::TowerDeed;

  /// The number of the tower that falls in these tests: the Stack.
  const STACK: usize = 3;

  /// What he has put into his chests.
  const GEM: ItemKind = ItemKind::Diamond;

  /// One tick of the story and of the stones. Their light is settled, and he
  /// does not move.
  fn tick(session: &mut Session) {
    session.tick_story();
    session.tick_stones();
    session.world.process_light(usize::MAX);
  }

  /// `count` times `tick`.
  fn ticks(session: &mut Session, count: u32) {
    for _ in 0..count {
      tick(session);
    }
  }

  /// The cell `by` steps from the middle of the floor of the tower at
  /// `site`.
  fn from_floor(site: &TowerSite, by: (i32, i32, i32)) -> BlockPos {
    let (x, y, z) = by;
    site.floor().add(x, y, z)
  }

  /// The barrel of the tower at `site`, whose chunks are loaded.
  fn barrel_of(session: &Session, site: &TowerSite) -> BlockPos {
    let mut cells = site.body().cells();
    cells
      .find(|at| kind(session, *at) == BlockKind::Barrel)
      .expect("the Stack has one")
  }

  /// A block of the top of the tower at `site`, which stands, and its kind.
  fn high_wall(
    session: &Session,
    site: &TowerSite,
  ) -> (BlockPos, BlockKind) {
    let [first, ..] = site.chunks();
    let high = left_in(session, first, *TowerSite::TOP.start());
    let at = *high.first().expect("a tower has a top");
    (at, kind(session, at))
  }

  /// A tower whose crystal blows up in the next tick.
  fn about_to_blow() -> Tower {
    Tower {
      stage: TowerStage::Broken,
      clock: Tower::BLAST - 1,
      struck: 0,
    }
  }

  /// A session at the arrival, with the whole land of the Stack loaded, and
  /// the place of that tower.
  fn before_the_stack(dir: &Path) -> (Session, TowerSite) {
    let (mut session, site) = at_the_glass(dir, STACK);
    let plan = session.generator.stage_plan();
    load(&mut session, land_of(&plan, STACK));
    stand(&mut session, block_feet(plan.arrival()));
    (session, site)
  }

  /// Panics unless the land of the Stack in `session` is that of a world in
  /// which it was as `tower` says before the first chunk came. Nothing but
  /// that land is loaded.
  fn is_as_if_raised_so(session: &Session, tower: Tower, tag: &str) {
    let dir = scratch(&format!("{tag}_fresh"));
    let (mut fresh, plan) = in_the_end(&dir);
    fresh.level.dragon.towers[STACK] = tower;
    load(&mut fresh, land_of(&plan, STACK));
    // The lamps of a ruin go out with the first look at it.
    fresh.tick_stones();
    fresh.world.process_light(usize::MAX);
    assert_same_land(session, &fresh, tag);
    drop(fresh);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The blocks that are left in the loaded chunk `pos` from the section
  /// `from` up, by their cells.
  fn left_in(
    session: &Session,
    pos: ChunkPos,
    from: usize,
  ) -> Vec<BlockPos> {
    let chunk = session.world.chunk(pos).expect("it is loaded");
    let mut out = Vec::new();
    for si in from..chunk.section_count() {
      let states = chunk.section(si).states().into_iter().flatten();
      let full = states
        .enumerate()
        .filter(|(_, state)| **state != BlockStateId::AIR);
      out.extend(full.map(|(i, _)| cell_at(pos, si, i)));
    }
    out
  }

  #[test]
  fn r644_the_tops_and_the_pieces_fall_as_the_design_has_it() {
    // It lets go 6 ticks after it was lifted, and is in the ground then.
    assert_eq!((top_down(0), top_down(LETS_GO)), (0.0, 0.0));
    let last = top_down(HAS_FALLEN);
    assert!((last - 115.2).abs() < 1e-9, "{last}");
    for number in outer_pieces() {
      assert_eq!(flung(number, PIECES.0), (0.0, 0.0), "piece {number}");
      let mut before = (0.0, 0.0);
      for since in PIECES.0 + 1..=PIECES.1 {
        let now = flung(number, since);
        assert!(now.0 > before.0 && now.1 > before.1, "{number} {since}");
        before = now;
      }
      // 220 ticks after it let go: far out, and deeper than the quays.
      let (out, down) = before;
      assert!((out - 374.4).abs() < 0.1, "{out}");
      assert!((174.0..214.0).contains(&down), "{down}");
    }
    let most = (0..40)
      .map(|half| swing(f64::from(half) * 0.5).abs())
      .fold(0.0, f64::max);
    assert!(most > 0.1 && most <= 8.0_f64.to_radians(), "{most}");
    assert_eq!((swing(0.0), swing(20.0)), (0.0, 0.0));
  }

  #[test]
  fn r644_the_lamps_go_out_as_the_crystal_passes_them() {
    let dir = scratch("r644_lamps");
    let (mut session, site) = before_the_stack(&dir);
    let blocks = &Content::get().blocks;
    let lamps: Vec<(i32, BlockPos)> = site
      .lamps()
      .iter()
      .map(|(layer, [u, h, v])| (*layer, from_floor(&site, (*u, *h, *v))))
      .collect();
    assert!(lamps.len() > 3);
    let lit = |session: &Session| -> Vec<i32> {
      let shines = |at: BlockPos| {
        let state = session.world.block(at).expect("it is loaded");
        blocks.value(state, PropertyKey::Lit) == Some(1)
      };
      let shine = lamps.iter().filter(|(_, at)| shines(*at));
      shine.map(|(layer, _)| *layer).collect()
    };
    assert_eq!(lit(&session).len(), lamps.len());
    assert!(session.level.dragon.break_glass(STACK));
    for clock in 1..=80_u32 {
      tick(&mut session);
      // 112 layers in 76 ticks, as anything falls.
      let share = f64::from(clock) / f64::from(Tower::LANDS);
      let crystal = 318.0 - 112.0 * share * share;
      let falls = clock < Tower::LANDS;
      let over = lamps.iter().map(|(layer, _)| *layer);
      let want: Vec<i32> = over
        .filter(|layer| falls && f64::from(*layer) < crystal)
        .collect();
      assert_eq!(lit(&session), want, "{clock} ticks after the glass");
    }
    for (_, at) in &lamps {
      assert_eq!(kind(&session, *at), BlockKind::ShipLamp, "it hangs on");
      assert_eq!(session.world.block_light(*at), Some(0), "and is dark");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_tower_comes_down_as_one_piece_and_leaves_its_ruin() {
    let dir = scratch("r644_comes_down");
    let (mut session, site) = before_the_stack(&dir);
    let plan = session.generator.stage_plan();
    let yard = StagePiece::new(STACK);
    load(&mut session, yard.chunks().positions());
    let home = yard.home(&plan);
    let (wall, stone) = high_wall(&session, &site);
    let copy = BlockPos::containing(wall.center() - home);
    assert_eq!(kind(&session, copy), BlockKind::Air);
    assert!(session.level.dragon.break_glass(STACK));
    ticks(&mut session, Tower::BLAST - 1);
    assert_eq!(kind(&session, wall), stone);
    assert!(session.piece_sights().is_empty());
    // It blows up now, and the copy stands in the place of the true top.
    for after in 0..=HAS_FALLEN {
      tick(&mut session);
      let there = (kind(&session, wall), kind(&session, copy));
      let sights = session.piece_sights();
      if after == HAS_FALLEN {
        assert_eq!(there, (BlockKind::Air, BlockKind::Air));
        assert!(sights.is_empty(), "it lies in its dust");
        break;
      }
      let wall_stands = after < LETS_GO;
      let stands = if wall_stands { stone } else { BlockKind::Air };
      assert_eq!(there, (stands, stone), "{after} ticks after it");
      let [sight] = sights[..] else {
        panic!("one top falls, and not {}", sights.len());
      };
      assert_eq!((sight.id, sight.chunks), (yard.id(), yard.chunks()));
      let down = Vec3::new(0.0, top_down(after), 0.0);
      assert_eq!(sight.drift.now, home - down, "{after} ticks after it");
    }
    let stock = dropped(&session);
    assert!(!stock.is_empty(), "its store lies in the rubble");
    nothing_hangs(&session);
    for pos in yard.chunks().positions() {
      assert!(session.unload_chunk(pos).is_none(), "it is never saved");
    }
    let torn = session.level.dragon.towers[STACK];
    assert_eq!((torn.stage, torn.struck), (TowerStage::Torn, 0));
    is_as_if_raised_so(&session, torn, "r644_torn");
    // Her blows, one after the other.
    for side in 0..6 {
      session.level.dragon.strike_tower(STACK, side);
      tick(&mut session);
      let look = session.level.dragon.towers[STACK].look();
      for pos in site.chunks() {
        assert_eq!(session.level.dragon.patch(pos).look(), look);
      }
    }
    let down = session.level.dragon.towers[STACK];
    assert_eq!(down, Tower::DOWN);
    is_as_if_raised_so(&session, down, "r644_down");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_whoever_quits_in_the_middle_of_it_finds_the_ruin() {
    // In the air, in the tick in which the stones go, and after it.
    for after in [2, 7, 80] {
      let tag = format!("r644_quits_after_{after}");
      let dir = scratch(&tag);
      let (mut session, _) = before_the_stack(&dir);
      load(&mut session, StagePiece::new(STACK).chunks().positions());
      session.level.dragon.towers[STACK] = about_to_blow();
      ticks(&mut session, after);
      session.close().expect("the world is saved");
      let mut again = reopen(&dir);
      let plan = again.generator.stage_plan();
      for pos in land_of(&plan, STACK) {
        read(&mut again, pos);
      }
      ticks(&mut again, 1);
      assert!(again.piece_sights().is_empty());
      nothing_hangs(&again);
      let torn = again.level.dragon.towers[STACK];
      assert_eq!(torn.stage, TowerStage::Torn);
      is_as_if_raised_so(&again, torn, &tag);
      drop(again);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r644_what_he_built_in_a_tower_goes_with_it_or_stays_his() {
    let dir = scratch("r644_his_things");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Circling);
    stand(&mut session, block_feet(plan.arrival()));
    let site = plan.tower(STACK);
    let c = Content::get();
    // A furnace of his hung in the air before there was a stage, in the
    // chunk of the lamps and of the barrel.
    let his = from_floor(&site, (2, 80, 2));
    let state = c.blocks.default_state(BlockKind::Furnace);
    let mut furnace = Furnace::new(CookingStation::Furnace);
    furnace.fuel = Some(ItemStack::of(ItemKind::Coal, 3, c));
    let entity = BlockEntity::Furnace(Box::new(furnace));
    let held = vec![(his, entity.clone())];
    let loaded = saved(his.chunk(), &[(his, state)], held);
    session.adopt(loaded).expect("the chunk is taken in");
    load(&mut session, site.chunks());
    let patch = session.level.dragon.patch(his.chunk());
    assert!(patch.has(StonePatch::MIXED));
    // Then he has built and dug in the tower, above and below.
    let chest = from_floor(&site, (-2, 56, -2));
    put(&mut session, chest, BlockKind::Chest);
    session.block_entities.insert(chest, chest_with(GEM));
    let beside = from_floor(&site, (6, 10, 0));
    put(&mut session, beside, BlockKind::Dirt);
    let dug = from_floor(&site, (4, 14, 0));
    put(&mut session, dug, BlockKind::Air);
    let filled = from_floor(&site, (4, 14, 1));
    put(&mut session, filled, BlockKind::Dirt);
    // And the barrel stands open.
    let barrel = barrel_of(&session, &site);
    let shut = session.world.block(barrel).expect("it is loaded");
    let open = c.blocks.with_value(shut, PropertyKey::Open, 1);
    session.write_stone(barrel, open);
    session.level.dragon.towers[STACK] = about_to_blow();
    ticks(&mut session, 20);
    assert_eq!(kind(&session, chest), BlockKind::Air);
    assert_eq!(session.block_entities.get(chest), None);
    let gems = |session: &Session| {
      let lie = kinds(&dropped(session));
      lie.iter().filter(|kind| **kind == GEM).count()
    };
    assert_eq!(gems(&session), 1, "it fell where it was");
    assert_eq!(kind(&session, barrel), BlockKind::Air, "open or not");
    assert_eq!(session.block_entities.get(his), Some(&entity));
    let top = *TowerSite::TOP.start();
    let high = site.chunks().map(|pos| left_in(&session, pos, top));
    assert_eq!(high.concat(), [his], "all else goes, dead lamps too");
    session.level.dragon.towers[STACK] = Tower::DOWN;
    ticks(&mut session, 10);
    for (at, stays) in [
      (his, BlockKind::Furnace),
      (beside, BlockKind::Dirt),
      (dug, BlockKind::Air),
      (filled, BlockKind::Dirt),
    ] {
      assert_eq!(kind(&session, at), stays, "{at:?}");
    }
    nothing_hangs(&session);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_stone_that_would_lie_in_his_body_waits_until_he_is_gone() {
    let dir = scratch("r644_waits");
    let (mut session, plan) = in_the_end(&dir);
    begin(&mut session, DragonAct::Circling);
    let torn = Tower {
      stage: TowerStage::Torn,
      clock: 1,
      struck: 0,
    };
    session.level.dragon.towers[STACK] = torn;
    let land = land_of(&plan, STACK);
    load(&mut session, land.iter().copied());
    // Where rubble comes to lie that is not there yet.
    let c = Content::get();
    let new = |pos: &ChunkPos| {
      plan.changes(*pos, torn.look(), TowerLook::RUIN, c)
    };
    let rubble: Vec<(BlockPos, BlockKind)> = land
      .iter()
      .flat_map(new)
      .filter(|(_, was, is)| {
        *was == BlockStateId::AIR && *is != BlockStateId::AIR
      })
      .map(|(at, _, is)| (at, c.blocks.kind_of(is)))
      .collect();
    let (under_him, stone) = *rubble.first().expect("rubble falls");
    let is_off = |at: BlockPos| {
      (at.x - under_him.x).abs() > 1 || (at.z - under_him.z).abs() > 1
    };
    let (beside, other) = *rubble
      .iter()
      .find(|(at, _)| is_off(*at))
      .expect("it falls in more than one place");
    stand(&mut session, block_feet(under_him));
    tick(&mut session);
    session.level.dragon.towers[STACK] = Tower::DOWN;
    ticks(&mut session, 10);
    assert_eq!(kind(&session, under_him), BlockKind::Air);
    assert_eq!(kind(&session, beside), other);
    stand(&mut session, block_feet(plan.arrival()));
    tick(&mut session);
    assert_eq!(kind(&session, under_him), stone);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_island_goes_behind_the_ring_and_leaves_no_shade() {
    let c = Content::get();
    let dir = scratch("r644_island_goes");
    let (mut session, plan) = in_the_end(&dir);
    let middle = plan.middle();
    let land: Vec<ChunkPos> = round(middle, 3).collect();
    // His furnace in the air is older than the stage, and his chest on the
    // ground is not.
    let his = middle.add(9, 20, 9);
    let state = c.blocks.default_state(BlockKind::Furnace);
    let furnace = Furnace::new(CookingStation::Furnace);
    let held = vec![(his, BlockEntity::Furnace(Box::new(furnace)))];
    let cells = [(his, state)];
    let loaded = saved(his.chunk(), &cells, held);
    session.adopt(loaded).expect("the chunk is taken in");
    load(&mut session, land.iter().copied());
    let chest = middle.add(-5, 0, -5);
    put(&mut session, chest, BlockKind::Chest);
    session.block_entities.insert(chest, chest_with(GEM));
    stand(&mut session, block_feet(middle.add(5, 60, 5)));
    session
      .story_command(DragonOp::Wreck)
      .expect("the stage stands");
    for since in 0..90 {
      tick(&mut session);
      let ring = RING_SPEED * f64::from(since);
      for pos in &land {
        let gone = session.level.dragon.patch(*pos).has(StonePatch::RAZED);
        let passed = away_from(middle, *pos) <= ring;
        assert_eq!(gone, passed, "{pos:?}, {since} ticks after it");
      }
    }
    let high = |pos: &ChunkPos| left_in(&session, *pos, StagePlan::LID);
    let left: Vec<BlockPos> = land.iter().flat_map(high).collect();
    assert_eq!(left, [his], "only what is his hangs on");
    nothing_hangs(&session);
    // The light is that of a world that never had a stage.
    let bare = scratch("r644_island_goes_bare");
    let (mut fresh, _) = in_the_end(&bare);
    fresh.level.dragon.act = DragonAct::Gone;
    for pos in &land {
      let own = cells.iter().filter(|(at, _)| at.chunk() == *pos);
      let own: Vec<(BlockPos, BlockStateId)> = own.copied().collect();
      let chunk = saved(*pos, &own, Vec::new()).chunk;
      fresh.world.insert_relit(chunk);
    }
    fresh.world.process_light(usize::MAX);
    assert_same_land(&session, &fresh, "no shade stays");
    drop(fresh);
    std::fs::remove_dir_all(&bare).expect("scratch dir removed");
    // What lay in the chests comes down round the cloth.
    let cloth = session.generator.harbour_town().cloth();
    load(&mut session, round(cloth, 1));
    tick(&mut session);
    let lie = kinds(&dropped(&session));
    assert_eq!(lie.iter().filter(|kind| **kind == GEM).count(), 1);
    assert!(lie.len() > 1, "and the stores of the island");
    for (_, feet) in session.entities.things() {
      let away = (feet - cloth.center()).horizontal_length();
      assert!(away < 8.0, "{away} blocks from the cloth");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_his_waterfall_dries_up_when_its_spring_goes_with_the_island() {
    let c = Content::get();
    let dir = scratch("r644_waterfall");
    let (mut session, plan) = in_the_end(&dir);
    session.world.rules.random_tick_speed = 0;
    let middle = plan.middle();
    let land: Vec<ChunkPos> = round(middle, 2).collect();
    load(&mut session, land.iter().copied());
    stand(&mut session, block_feet(plan.arrival()));
    // A spring of his on the ground of the island, and under it a shaft and
    // the fall, down into a trough that hangs ten layers under the stage.
    let spring = middle.add(5, 0, 5);
    let foot = BlockPos { y: 134, ..spring };
    let source = c.blocks.default_state(BlockKind::Water);
    let falls = c.blocks.with_value(source, PropertyKey::Level, 8);
    for y in foot.y..spring.y {
      session.write_stone(BlockPos { y, ..spring }, falls);
    }
    session.write_stone(spring, source);
    for (x, y, z) in
      [(0, -1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)]
    {
      put(&mut session, foot.add(x, y, z), BlockKind::Dirt);
    }
    let wet = |session: &Session| {
      let column = (foot.y..=spring.y).map(|y| BlockPos { y, ..spring });
      column.filter(|at| session.world.fluid(*at).is_some()).count()
    };
    assert_eq!(wet(&session), 67);
    session
      .story_command(DragonOp::Wreck)
      .expect("the stage stands");
    let mut ticks = 0;
    while wet(&session) > 0 {
      session.tick_story();
      session.tick_stones();
      session.wake_still_fluids(&land);
      session.world.tick_clock();
      session.world.tick_blocks(&land, &[]);
      ticks += 1;
      let hangs = wet(&session);
      assert!(ticks < 200, "{hangs} cells of it hang in the air");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_whoever_quits_while_the_island_goes_finds_no_half_of_it() {
    let dir = scratch("r644_half_an_island");
    let (mut session, plan) = in_the_end(&dir);
    let middle = plan.middle();
    let cloth = session.generator.harbour_town().cloth();
    load(&mut session, round(middle, 3).chain(round(cloth, 1)));
    let chest = middle.add(40, 0, 40);
    put(&mut session, chest, BlockKind::Chest);
    session.block_entities.insert(chest, chest_with(GEM));
    stand(&mut session, block_feet(middle.add(5, 60, 5)));
    session
      .story_command(DragonOp::Wreck)
      .expect("the stage stands");
    ticks(&mut session, 10);
    assert_eq!(kind(&session, chest), BlockKind::Chest, "it still stands");
    let land = session.world.chunk_positions();
    session.close().expect("the world is saved");
    let mut again = reopen(&dir);
    assert_eq!(again.level.dragon.act, DragonAct::Falling);
    for pos in &land {
      read(&mut again, *pos);
      let left = left_in(&again, *pos, StagePlan::LID);
      assert!(left.is_empty(), "{pos:?}: {left:?}");
    }
    nothing_hangs(&again);
    let lie = kinds(&dropped(&again));
    assert_eq!(lie.iter().filter(|kind| **kind == GEM).count(), 1);
    for (_, feet) in again.entities.things() {
      let away = (feet - cloth.center()).horizontal_length();
      assert!(away < 8.0, "{away} blocks from the cloth");
    }
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_down_anew_and_away_twice_and_nothing_is_left_in_the_sky() {
    let dir = scratch("r644_twice");
    let (mut session, site) = before_the_stack(&dir);
    let plan = session.generator.stage_plan();
    let land = land_of(&plan, STACK);
    let (wall, stone) = high_wall(&session, &site);
    let command = |session: &mut Session, op: DragonOp| {
      let told = session.story_command(op);
      told.unwrap_or_else(|e| panic!("{op:?}: {e}"));
    };
    // The stage is raised anew, and he is at the arrival at once.
    let reset = |session: &mut Session| {
      command(session, DragonOp::Reset);
      session.arrival = None;
      for pos in &land {
        read(session, *pos);
        let patch = session.level.dragon.patch(*pos);
        assert_eq!(patch, StonePatch(StonePatch::RAISED), "{pos:?}");
      }
      tick(session);
      assert_eq!(kind(session, wall), stone);
    };
    for time in 0..2 {
      let number = STACK as u8 + 1;
      command(&mut session, DragonOp::Tower(number, TowerDeed::Down));
      ticks(&mut session, 10);
      assert_eq!(kind(&session, wall), BlockKind::Air);
      reset(&mut session);
      command(&mut session, DragonOp::Wreck);
      ticks(&mut session, 80);
      for pos in &land {
        let left = left_in(&session, *pos, StagePlan::LID);
        assert!(left.is_empty(), "time {time}, {pos:?}: {left:?}");
      }
      nothing_hangs(&session);
      reset(&mut session);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_full_barrel_and_a_burning_furnace_outlive_every_act() {
    let c = Content::get();
    let dir = scratch("r644_every_act");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let plan = session.generator.stage_plan();
    let hearth = plan.middle().add(5, 0, 5);
    load(&mut session, [hearth.chunk()]);
    stand(&mut session, block_feet(plan.arrival()));
    let barrel = barrel_of(&session, &site);
    session.block_entities.remove(barrel);
    session.block_entities.insert(barrel, chest_with(GEM));
    let mut furnace = Furnace::new(CookingStation::Furnace);
    furnace.input = Some(ItemStack::of(ItemKind::RawIron, 9, c));
    furnace.fuel = Some(ItemStack::of(ItemKind::Coal, 2, c));
    put(&mut session, hearth, BlockKind::Furnace);
    let entity = BlockEntity::Furnace(Box::new(furnace));
    session.block_entities.insert(hearth, entity);
    let places = [barrel.chunk(), hearth.chunk()];
    // One tick, in which the furnace burns wherever it stands.
    let burn = |session: &mut Session| {
      tick(session);
      session.tick_furnaces(&places);
      nothing_hangs(session);
    };
    burn(&mut session);
    let state = session.world.block(hearth).expect("it is loaded");
    assert_eq!(c.blocks.value(state, PropertyKey::Lit), Some(1));
    for now in [
      DragonAct::Coming,
      DragonAct::Circling,
      DragonAct::LockBreaks,
      DragonAct::Angry,
      DragonAct::ByArrows,
      DragonAct::ByHand,
    ] {
      begin(&mut session, now);
      burn(&mut session);
      for pos in places {
        go_and_come(&mut session, pos);
      }
      burn(&mut session);
      assert_eq!(kind(&session, hearth), BlockKind::Furnace, "{now:?}");
      assert_eq!(kind(&session, barrel), BlockKind::Barrel, "{now:?}");
      assert!(dropped(&session).is_empty(), "{now:?}: nothing spills");
    }
    begin(&mut session, DragonAct::Falling);
    for _ in 0..60 {
      burn(&mut session);
    }
    assert!(session.block_entities.positions().is_empty());
    let cloth = session.generator.harbour_town().cloth();
    load(&mut session, round(cloth, 1));
    burn(&mut session);
    let lie = kinds(&dropped(&session));
    for his in [GEM, ItemKind::RawIron, ItemKind::Coal] {
      let count = lie.iter().filter(|kind| **kind == his).count();
      assert_eq!(count, 1, "{his:?}: one stack, in {lie:?}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_outer_pieces_wait_deep_down_and_fly_when_she_is_gone() {
    let dir = scratch("r644_pieces");
    let (mut session, plan) = in_the_end(&dir);
    stand(&mut session, block_feet(plan.arrival()));
    assert!(session.piece_sights().is_empty());
    begin(&mut session, DragonAct::LockBreaks);
    let piece = StagePiece::new(6);
    load(&mut session, piece.chunks().positions());
    tick(&mut session);
    let deep = session.piece_sights();
    assert_eq!(deep.len(), 8, "so all of them get their meshes");
    assert!(deep.iter().all(|sight| sight.drift.now.y < -1_000.0));
    session.curtain = true;
    let hidden = session.piece_sights();
    assert!(hidden.is_empty(), "or the loading screen would wait for them");
    session.curtain = false;
    begin(&mut session, DragonAct::Falling);
    // Only the one that is ready is shown, in its place at first.
    let home = piece.home(&plan);
    for since in 0..PIECES.1 {
      tick(&mut session);
      let [sight] = session.piece_sights()[..] else {
        panic!("one piece is there, {since} ticks after it");
      };
      assert_eq!(sight.id, piece.id());
      let (out, down) = flung(6, since);
      let way = piece.way() * out - Vec3::new(0.0, down, 0.0);
      assert_eq!(sight.drift.now, home + way, "{since} ticks after it");
    }
    tick(&mut session);
    assert!(session.piece_sights().is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_land_that_the_story_needs_is_kept_where_he_is() {
    let dir = scratch("r644_rects");
    let (mut session, plan) = in_the_end(&dir);
    let keeps = |session: &Session, at: ChunkPos| {
      session.story_rects().iter().any(|rect| rect.contains(at))
    };
    let cloth = session.generator.harbour_town().cloth().chunk();
    let top = StagePiece::new(0).chunks().hi;
    let outer = StagePiece::new(TOWERS).chunks().hi;
    begin(&mut session, DragonAct::Circling);
    stand(&mut session, block_feet(end_arrival()));
    assert!(session.story_rects().is_empty(), "he is far away");
    // On his way to the stage all of it is asked for, and the room for the
    // tops of the towers that stand.
    session.wait_for(Landing::Stage, plan.arrival());
    for up_there in [false, true] {
      let chunks = plan.chunks();
      assert!(chunks.iter().all(|pos| keeps(&session, *pos)));
      assert!(keeps(&session, top) && !keeps(&session, outer));
      // And whatever his setting is, the far towers are drawn (4.5).
      session.render_distance = 12;
      let seen = session.drawn_distance() as i32;
      let from = plan.arrival().chunk();
      for tower in 0..TOWERS {
        let mut chunks = plan.tower(tower).chunks().into_iter();
        assert!(chunks.all(|pos| pos.chebyshev(from) <= seen), "{tower}");
      }
      if !up_there {
        session.arrival = None;
        stand(&mut session, block_feet(plan.arrival()));
      }
    }
    session.level.dragon.towers[0] = Tower::DOWN;
    assert!(!keeps(&session, top), "nothing is left to fall");
    // From the breaking of the lock on also what she blows up, and the
    // cloth, for one who is near and not on the stage itself.
    stand(&mut session, block_feet(plan.middle().add(250, 0, 0)));
    assert!(session.story_rects().is_empty());
    begin(&mut session, DragonAct::Angry);
    assert!(keeps(&session, outer) && keeps(&session, cloth));
    let [far, ..] = plan.tower(0).chunks();
    assert!(!keeps(&session, far), "the stage itself is out of reach");
    stand(&mut session, block_feet(end_arrival()));
    assert!(session.story_rects().is_empty(), "he has flown away");
    assert_eq!(session.drawn_distance(), 12, "as he has set it");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_crystals_are_shown_and_one_that_was_struck_swings() {
    let dir = scratch("r644_shown");
    let (mut session, site) = at_the_glass(&dir, STACK);
    let shown = |session: &Session, partial: f32| {
      let mut sight = EndSight::default();
      session.show_crystals(&mut sight, partial);
      sight.crystals
    };
    let seat = space_of(&site.crystal()).center();
    let [crystal] = shown(&session, 0.0)[..] else {
      panic!("the land of one tower is there");
    };
    assert!((crystal.at - seat).length() < 0.2, "{crystal:?}");
    assert_eq!(crystal.lean, 0.0);
    session.story.rings.push((STACK as u8, seat));
    session.tick_stones();
    session.story.rings.clear();
    let leans = |session: &Session, partial: f32| {
      shown(session, partial).first().map(|pose| pose.lean)
    };
    assert_eq!(leans(&session, 0.0), Some(0.0), "it begins to swing");
    session.tick_stones();
    let lean = leans(&session, 0.5).expect("it is there");
    assert!(lean > 0.05 && lean < 0.14, "{lean}");
    for _ in 0..20 {
      session.tick_stones();
    }
    assert_eq!(leans(&session, 0.5), Some(0.0), "it is still again");
    session.level.dragon.towers[STACK] = Tower::DOWN;
    assert_eq!(leans(&session, 0.0), None, "it has blown up");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
