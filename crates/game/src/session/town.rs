//! The town at the harbour in the session: its lots, what waits for the
//! death of the dragon, and the gift (docs/dragon_design.md, 8.4 and 9;
//! R640, R642).
//!
//! NEW LAND has the town from the generator. Land that was saved before
//! there was one gets it here, one chunk a tick: first every lot is looked
//! through, chunk by chunk, and one with anything of a player's in it stays
//! empty for good (`town_lot.rs`). What is known of it stands in the level
//! (`TownRecord`), so a chunk is written once, and what he takes away later
//! stays away.
//!
//! WHAT WAITS FOR HER DEATH is asked of the record of the dragon and of the
//! blocks, never of a moment, so no quit and no detour loses it: lamps, the
//! last page of the log, the twelfth candle, the old gate, and the gift.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, ItemKind, PropertyKey, RockKind, StateFlags,
};
use haiku_core::{
  Aabb, BlockPos, ChunkPos, DimensionId, DragonAct, EndGate, PosSet, Vec3,
};
use haiku_gen::{CellBox, HarbourTown};
use haiku_items::{BlockEntity, BookId, ItemStack};
use haiku_world::{ChestLoot, SetBlockFlags};

use super::{block_feet, Session};
use crate::town_lot::{
  chunks_of, is_free, lots_in, stands, stones_for, Plans,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the town reaches from the middle of the harbour, in chunks: 111
/// blocks, to the boats at the low quay (APPROX, R642).
const REACH: i32 = 8;

/// The ticks between two looks at what waits for her death, but for the
/// lamps (APPROX, R642): one second.
const PERIOD: u64 = 20;

/// The tick of the fall at which the great light comes on. From then on one
/// lamp follows in each tick (APPROX, R642).
const WAKES_AT: u32 = 75;

/// The places that each of the two gates has, of which it takes the first
/// one that is free.
const GATE_PLACES: usize = 3;

/// The mark in the record for a gate that found all of its places taken.
const NO_GATE: u8 = 4;

/// The layers over the floor of a gate that have to be free too: the height
/// of the four posts round the gate home.
const GATE_HIGH: i32 = 4;

/// The experience of the gift, in points (APPROX, R642).
const GIFT_POINTS: u32 = 12_000;

/// How near to the middle of the cloth he has to be for the gift, in blocks,
/// and for how many ticks (APPROX, R642).
const GIFT_NEAR: (f64, u32) = (40.0, 40);

/// How high over the cloth the experience comes down, in blocks (APPROX,
/// R642).
const GIFT_HIGH: f64 = 8.0;

/// How far from its place the egg looks for another cell, in blocks (APPROX,
/// R642).
const EGG_REACH: i32 = 12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the town needs from tick to tick (R640, R642). Runtime only.
#[derive(Debug, Default)]
pub(super) struct TownWatch {
  /// The loaded chunks that were saved before there was a town.
  old: PosSet<ChunkPos>,
  /// The lot that is looked through, and its chunks that are left.
  looking: Option<(usize, Vec<ChunkPos>)>,
  /// The lamps that wait for her death, in their order; empty as long as
  /// nobody has asked.
  lamps: Vec<BlockPos>,
  /// For how many ticks the gift has been due.
  due: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step after that of the ships: looks through the lots, writes one
  /// chunk of the town, lets happen what waits for her death, and hands over
  /// the gift.
  pub(super) fn tick_town(&mut self) {
    if self.dimension != DimensionId::End || self.is_far_from_town() {
      self.town.due = 0;
      return;
    }
    self.build_town();
    self.place_gates();
    self.wake_town();
    self.give_gift();
  }

  /// Whether no part of the town is within the load radius, so that nothing
  /// can be done to it.
  fn is_far_from_town(&self) -> bool {
    let middle = self.generator.harbour().centre().chunk();
    middle.chebyshev(self.land_chunk()) > self.load_radius() + REACH
  }

  /// The two plans of the harbour.
  fn harbour_plans(&self) -> Plans {
    (self.generator.harbour_plan(), self.generator.harbour_town())
  }

  /// Whether the chunk at `pos` can be looked at for the town: it is `Full`,
  /// and it has its part of the harbour of before (`lay_harbour`).
  fn is_ready(&self, pos: ChunkPos) -> bool {
    let harbour = self.generator.harbour_plan().chunks();
    self.is_full(pos)
      && (!harbour.contains(pos) || self.level.end.harbour.contains(&pos))
  }

  /// One step toward the whole town in the loaded land, the nearest chunk
  /// first: it notes that a chunk has its part from the generator, looks
  /// through one chunk of a lot, or writes one chunk.
  fn build_town(&mut self) {
    let plans = self.harbour_plans();
    let laid = &self.level.dragon.town.laid;
    let all: Vec<ChunkPos> = plans.1.chunks().positions().collect();
    if laid.len() == all.len() {
      return;
    }
    let here = self.land_chunk();
    let mut left: Vec<ChunkPos> = all
      .into_iter()
      .filter(|pos| self.is_ready(*pos) && !laid.contains(pos))
      .collect();
    if left.is_empty() {
      return;
    }
    left.sort_unstable_by_key(|pos| (pos.chebyshev(here), pos.x, pos.z));
    let new = left.iter().find(|pos| !self.town.old.contains(*pos));
    if let Some(&pos) = new {
      if stands(&self.world, &plans, pos) {
        self.level.dragon.town.laid.push(pos);
      } else {
        self.town.old.insert(pos);
      }
      return;
    }
    if !self.look_through_a_lot(&plans, &left) {
      self.lay_a_chunk(&plans.1, &left);
    }
  }

  /// Looks through one chunk of a lot that has no answer yet and that
  /// reaches into one of the chunks `left`. A lot is begun once all of its
  /// chunks are ready. Returns whether there was one.
  ///
  /// One chunk with anything of a player's in it shuts the lot for good.
  fn look_through_a_lot(
    &mut self,
    plans: &Plans,
    left: &[ChunkPos],
  ) -> bool {
    let run = self.town.looking.take();
    let Some((lot, mut unseen)) =
      run.or_else(|| self.next_lot(&plans.1, left))
    else {
      return false;
    };
    let area = plans.1.lot(lot);
    let Some((area, chunk)) = area.zip(unseen.pop()) else {
      return false;
    };
    // One that has left in the meantime: the lot is begun anew later.
    if !self.is_ready(chunk) {
      return true;
    }
    let bit = 1 << lot;
    if !is_free(&self.world, plans, &area, chunk) {
      self.level.dragon.town.shut |= bit;
    } else if unseen.is_empty() {
      self.level.dragon.town.open |= bit;
    } else {
      self.town.looking = Some((lot, unseen));
    }
    true
  }

  /// The first lot without an answer that reaches into one of the chunks
  /// `left` and all of whose chunks are ready, with those chunks. In new
  /// land none is asked for: all of it stands.
  fn next_lot(
    &self,
    town: &HarbourTown,
    left: &[ChunkPos],
  ) -> Option<(usize, Vec<ChunkPos>)> {
    let mut lots = (0..HarbourTown::LOTS).filter(|&n| !self.has_answer(n));
    lots.find_map(|lot| {
      let area = town.lot(lot)?;
      let chunks: Vec<ChunkPos> = chunks_of(&area).positions().collect();
      let wanted = chunks.iter().any(|pos| left.contains(pos));
      let ready = wanted && chunks.iter().all(|pos| self.is_ready(*pos));
      ready.then_some((lot, chunks))
    })
  }

  /// Whether the record says of the lot `lot` that it may stand or that it
  /// never will.
  fn has_answer(&self, lot: usize) -> bool {
    let town = &self.level.dragon.town;
    (town.open | town.shut) & (1 << lot) != 0
  }

  /// Writes the town into the nearest of the chunks `left` all of whose lots
  /// have their answer, fills its containers, and puts it on the list, for
  /// good.
  ///
  /// A chunk of which a stone would lie in his body waits until he is out of
  /// it. The blocks are written with their light and without the work of
  /// their neighbours, as the decoration does. A stock goes only into a
  /// container that was written here, so none is given twice.
  fn lay_a_chunk(&mut self, town: &HarbourTown, left: &[ChunkPos]) {
    let open = self.level.dragon.town.open;
    let next = left.iter().find_map(|&pos| {
      let known =
        lots_in(town, pos).iter().all(|lot| self.has_answer(*lot));
      if !known {
        return None;
      }
      let stones = stones_for(&self.world, town, open, pos);
      let walls = stones.iter().any(|(at, state, _)| {
        *state != BlockStateId::AIR && self.is_in_his_body(*at)
      });
      (!walls).then_some((pos, stones))
    });
    let Some((pos, stones)) = next else {
      return;
    };
    for &(at, state, _) in &stones {
      self.set_town_block(at, state);
    }
    for (at, _, stock) in stones {
      if let Some(stock) = stock {
        self.fill_at(at, ChestLoot::Ship(stock));
      }
    }
    self.level.dragon.town.laid.push(pos);
  }

  /// Writes a block of the town into a loaded chunk.
  fn set_town_block(&mut self, at: BlockPos, state: BlockStateId) {
    self
      .world
      .set_block(at, state, SetBlockFlags::LIGHT)
      .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
  }

  /// Whether his body is in the cell `at`.
  fn is_in_his_body(&self, at: BlockPos) -> bool {
    let cell = Aabb::of_body(block_feet(at), 1.0, 1.0);
    self.player.body.aabb().intersects(&cell)
  }

  /// Finds a place for the gate home and for the gate to the old island,
  /// once, and opens the second one when it is time. They are ways out, so
  /// neither is ever refused for what lies in one place
  /// (docs/dragon_design.md, 9.1).
  fn place_gates(&mut self) {
    for (which, gate) in [(0, EndGate::Home), (1, EndGate::Old)] {
      let place = match self.level.dragon.town.gates[which] {
        0 => self.place_gate(gate),
        _ => None,
      };
      if let Some(place) = place {
        self.level.dragon.town.gates[which] = place;
      }
    }
    if self.world.game_time.is_multiple_of(PERIOD) {
      self.open_old_gate();
    }
  }

  /// The number of the place that `gate` takes, 1 to 3, or `NO_GATE`; `None`
  /// as long as the land of the next one is not there or he stands in it.
  ///
  /// A place where it stands already, from the generator, is taken as it is.
  /// Else the first one that holds nothing of his, on the ground or in it,
  /// gets it. The portal cells of the old gate come later (`open_old_gate`).
  fn place_gate(&mut self, gate: EndGate) -> Option<u8> {
    let plans = self.harbour_plans();
    let c = self.world.content();
    let kind = |state: BlockStateId| c.blocks.kind_of(state);
    for (place, number) in (0..GATE_PLACES).zip(1_u8..) {
      let cells = plans.1.gate(gate, place, c);
      // The box round it and not its cells alone: the court is round, so a
      // corner of the box may lie in a chunk that holds no cell of it.
      let area = court_of(&cells);
      if !chunks_of(&area).positions().all(|pos| self.is_ready(pos)) {
        return None;
      }
      let is_there = |at: BlockPos, state: BlockStateId| {
        self.world.block(at).map(kind) == Some(kind(state))
      };
      let waits = |state: BlockStateId| {
        gate == EndGate::Old && kind(state) == BlockKind::EndPortal
      };
      let stands = cells
        .iter()
        .filter(|(_, state)| !waits(*state))
        .all(|(at, state)| is_there(*at, *state));
      if stands {
        return Some(number);
      }
      let free = chunks_of(&area)
        .positions()
        .all(|pos| is_free(&self.world, &plans, &area, pos));
      if !free {
        continue;
      }
      if area.cells().any(|at| self.is_in_his_body(at)) {
        return None;
      }
      for (at, state) in cells {
        if !waits(state) {
          self.set_town_block(at, state);
        }
      }
      return Some(number);
    }
    Some(NO_GATE)
  }

  /// Puts the portal cells into the old gate, when he had been in the End
  /// before the stage was there, or she is gone. They lie in the floor
  /// (R673), so they take the place of the ground there, and of nothing
  /// else.
  fn open_old_gate(&mut self) {
    let record = &self.level.dragon;
    let open =
      record.old_way == Some(true) || record.act == DragonAct::Gone;
    let place = usize::from(record.town.gates[1]);
    if !open || !(1..=GATE_PLACES).contains(&place) {
      return;
    }
    let c = self.world.content();
    let town = self.generator.harbour_town();
    for (at, state) in town.gate(EndGate::Old, place - 1, c) {
      let portal = c.blocks.kind_of(state) == BlockKind::EndPortal;
      let now = self.world.block(at).map(|now| c.blocks.kind_of(now));
      let ground = matches!(
        now,
        Some(
          BlockKind::Air
            | BlockKind::Rock(RockKind::EndStone | RockKind::EndStoneBricks)
        )
      );
      if portal && ground && self.is_full(at.chunk()) {
        self.set_town_block(at, state);
      }
    }
  }

  /// Lights the town once she has blown up: one lamp a tick, the great light
  /// first. When she is gone the twelfth candle burns too, and the log has
  /// its last page.
  fn wake_town(&mut self) {
    let record = &self.level.dragon;
    let gone = record.act == DragonAct::Gone;
    let falls = record.act == DragonAct::Falling;
    let wakes = gone || (falls && record.clock >= WAKES_AT);
    if !wakes {
      return;
    }
    if self.town.lamps.is_empty() {
      self.town.lamps = self.generator.harbour_town().sleeping_lamps();
    }
    let mut lamps = self.town.lamps.iter().copied();
    let next = lamps.find_map(|at| {
      let lit = self.lit(at, BlockKind::ShipLamp)?;
      Some((at, lit))
    });
    if let Some((at, lit)) = next {
      self.set_town_block(at, lit);
    }
    if gone && self.world.game_time.is_multiple_of(PERIOD) {
      let candle = self.generator.harbour_town().twelfth_candle();
      if let Some(lit) = self.lit(candle, BlockKind::Candle) {
        self.set_town_block(candle, lit);
      }
      self.end_the_log();
    }
  }

  /// The block at `at` with its light on, when a dark block of `kind` stands
  /// there in a `Full` chunk.
  fn lit(&self, at: BlockPos, kind: BlockKind) -> Option<BlockStateId> {
    let blocks = &self.world.content().blocks;
    let now = self.world.block(at).filter(|_| self.is_full(at.chunk()))?;
    let dark = blocks.kind_of(now) == kind
      && blocks.value(now, PropertyKey::Lit) == Some(0);
    dark.then(|| blocks.with_value(now, PropertyKey::Lit, 1))
  }

  /// Gives the log its last page: he came down.
  fn end_the_log(&mut self) {
    let at = self.generator.harbour_town().log();
    if !self.is_full(at.chunk()) {
      return;
    }
    let entity = self.block_entities.get_mut(at);
    let Some(BlockEntity::Lectern(stand)) = entity else {
      return;
    };
    if stand.book == Some(BookId::HarbourLog) {
      stand.book = Some(BookId::HarbourLogEnd);
      self.mark_changed(at.chunk());
    }
  }

  /// Hands over the gift when it has been due for long enough: experience
  /// comes down on the cloth, and the Dragon Egg stands on the southern post
  /// round it, once in a world (docs/dragon_design.md, 8.4).
  fn give_gift(&mut self) {
    if !self.gift_is_due() {
      self.town.due = 0;
      return;
    }
    self.town.due += 1;
    if self.town.due < GIFT_NEAR.1 {
      return;
    }
    self.town.due = 0;
    let town = self.generator.harbour_town();
    let over = town.cloth().center() + Vec3::new(0.0, GIFT_HIGH, 0.0);
    self.entities.drop_xp(over, GIFT_POINTS);
    let c = self.world.content();
    let kind = BlockKind::DragonEgg;
    if let Some(at) = self.place_for_the_egg(town.egg()) {
      self.set_town_block(at, c.blocks.default_state(kind));
    } else {
      let egg = ItemStack::of(ItemKind::Block(kind), 1, c);
      self.entities.drop_stacks(over, vec![egg], &mut self.rng);
    }
    self.level.dragon.town.gift = true;
    self.begin_save();
  }

  /// Whether he may have the gift now. It is a state and no moment, so no
  /// quit, no death and no detour loses it.
  fn gift_is_due(&self) -> bool {
    let record = &self.level.dragon;
    let free = !self.is_away();
    if record.act != DragonAct::Gone
      || record.town.gift
      || self.player.dead
      || !free
    {
      return false;
    }
    let town = self.generator.harbour_town();
    let away = (self.place() - town.cloth().center()).length();
    // The cloth and its ring of posts, on one of which the egg stands.
    let lot = town.lot_of(town.cloth());
    let area = town.lot(lot).expect("the cloth has a lot of its own");
    let laid = &record.town.laid;
    let there = |pos: ChunkPos| self.is_full(pos) && laid.contains(&pos);
    away <= GIFT_NEAR.0 && chunks_of(&area).positions().all(there)
  }

  /// The cell for the egg: `wanted`, or else the nearest one in which there
  /// is air over a full block and nobody; `None` when he has left no such
  /// cell within `EGG_REACH`.
  fn place_for_the_egg(&self, wanted: BlockPos) -> Option<BlockPos> {
    let blocks = &self.world.content().blocks;
    let carries = |at: BlockPos| {
      self.world.block(at).is_some_and(|state| {
        blocks.info(state).flags.contains(StateFlags::FULL_CUBE)
      })
    };
    let is_open = |at: &BlockPos| {
      self.world.block(*at) == Some(BlockStateId::AIR)
        && carries(at.add(0, -1, 0))
        && !self.is_in_his_body(*at)
    };
    let BlockPos { x, y, z } = wanted;
    let round = CellBox::new([x, y, z], [x, y, z]).expand(EGG_REACH);
    round
      .cells()
      .filter(is_open)
      .min_by_key(|at| (at.distance_sq(wanted), at.y, at.z, at.x))
  }
}

/// The box round the cells of a gate, with the room over its floor.
///
/// # Panics
///
/// When there is no cell.
fn court_of(cells: &[(BlockPos, BlockStateId)]) -> CellBox {
  let (first, _) = cells.first().expect("a gate has cells");
  let mut lo = [first.x, first.y, first.z];
  let mut hi = lo;
  for (at, _) in cells {
    for (axis, v) in [at.x, at.y, at.z].into_iter().enumerate() {
      lo[axis] = lo[axis].min(v);
      hi[axis] = hi[axis].max(v);
    }
  }
  hi[1] = lo[1] + GATE_HIGH;
  CellBox::new(lo, hi)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;
  use std::sync::Arc;

  use haiku_content::Content;
  use haiku_core::{ChunkRect, DimensionHeights};
  use haiku_gen::{Generator, GreatShip, ShipPlan, HARBOUR_SHIP};
  use haiku_items::Lectern;
  use haiku_mobs::EntityKind;
  use haiku_save::VoyageStage;
  use haiku_world::{Chunk, ChunkStatus};

  use super::super::stronghold_fixture::{open, reopen, scratch, stand};
  use super::*;

  /// A session in the End with no chunk loaded, and the plan of its town.
  fn in_the_end(dir: &Path) -> (Session, HarbourTown) {
    let mut session = open(dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let town = session.generator.harbour_town();
    (session, town)
  }

  /// Puts `chunk` into the world as one that is `Full` and has its part of
  /// the harbour of before.
  fn insert(session: &mut Session, mut chunk: Chunk) {
    chunk.status = ChunkStatus::Full;
    session.level.end.harbour.push(chunk.pos);
    session.world.insert_chunk(chunk);
  }

  /// Loads the chunk at `pos` as new land has it.
  fn load_new(session: &mut Session, pos: ChunkPos) {
    let chunk = session.generator.generate_terrain(pos);
    insert(session, chunk);
  }

  /// Loads the chunk at `pos` as it was saved before there was a town.
  fn load_old(session: &mut Session, pos: ChunkPos) {
    let c = Content::get();
    let mut chunk = Chunk::new(pos, DimensionHeights::END);
    let plan = session.generator.harbour_plan();
    for (at, state, _) in plan.cells_in(pos, c) {
      let lx = (at.x - pos.min_block_x()) as u8;
      let lz = (at.z - pos.min_block_z()) as u8;
      chunk.set_raw(lx, at.y, lz, state, c);
    }
    insert(session, chunk);
  }

  /// Writes `kind` at `at`, without light or neighbours.
  fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// The kind of the block at `at`, whose chunk is loaded.
  fn kind(session: &Session, at: BlockPos) -> BlockKind {
    let state = session.world.block(at).expect("the chunk is loaded");
    Content::get().blocks.kind_of(state)
  }

  /// The points in all orbs of the session.
  fn points(session: &Session) -> u32 {
    let things = session.entities.things().into_iter();
    things
      .filter_map(|(id, _)| session.entities.get(id))
      .map(|thing| match &thing.kind {
        EntityKind::ExperienceOrb(orb) => orb.value,
        _ => 0,
      })
      .sum()
  }

  /// The chunks round the cloth, as far as its ring of posts reaches.
  fn cloth_chunks(town: &HarbourTown) -> ChunkRect {
    let lot = town.lot_of(town.cloth());
    chunks_of(&town.lot(lot).expect("the cloth has a lot"))
  }

  /// A session with new land round the cloth, on which he stands, in a world
  /// in which the dragon is gone.
  fn on_the_cloth(dir: &Path) -> (Session, HarbourTown) {
    let (mut session, town) = in_the_end(dir);
    for pos in cloth_chunks(&town).positions() {
      load_new(&mut session, pos);
    }
    stand(&mut session, block_feet(town.cloth()));
    let loaded = session.world.chunk_positions().len();
    while session.level.dragon.town.laid.len() < loaded {
      session.build_town();
    }
    session.level.dragon.act = DragonAct::Gone;
    (session, town)
  }

  /// Ends the session and removes its folder.
  fn end(session: Session, dir: &Path) {
    drop(session);
    std::fs::remove_dir_all(dir).expect("scratch dir removed");
  }

  #[test]
  fn r642_the_town_comes_into_old_land_lot_by_lot_and_once() {
    let c = Content::get();
    let dir = scratch("r642_old_land");
    let (mut session, town) = in_the_end(&dir);
    let chunks: Vec<ChunkPos> = town.chunks().positions().collect();
    for &pos in &chunks {
      load_old(&mut session, pos);
    }
    // A stone of his lies where the waiting hall belongs.
    let hall = town.lot(6).expect("the waiting hall");
    let [x, y, z] = hall.lo;
    let his = BlockPos::new(x + 3, y + 1, z + 3);
    let stone = BlockKind::Rock(RockKind::Cobblestone);
    put(&mut session, his, stone);
    stand(&mut session, block_feet(town.cloth()));
    let mut ticks = 0;
    while session.level.dragon.town.laid.len() < chunks.len() {
      assert!(ticks < 1_000, "it takes too long");
      // As in a tick of the game, where the gates are there first.
      session.build_town();
      session.place_gates();
      ticks += 1;
    }
    assert_eq!(session.level.dragon.town.gates, [1, 1]);
    let record = &session.level.dragon.town;
    assert_eq!(record.shut, 1 << 6, "the hall alone");
    assert_eq!(record.open | record.shut, (1 << 17) - 1);
    // All of it stands but the hall, his stone lies where it was, and each
    // container has its contents.
    let gates: PosSet<BlockPos> = [EndGate::Home, EndGate::Old]
      .into_iter()
      .flat_map(|gate| town.gate(gate, 0, c))
      .map(|(at, _)| at)
      .collect();
    let mut stocks = 0;
    for &pos in &chunks {
      for (at, state, stock) in town.cells_in(pos, c) {
        if gates.contains(&at) || hall.contains(at) {
          continue;
        }
        assert_eq!(session.world.block(at), Some(state), "{at:?}");
        if stock.is_some() {
          assert!(session.block_entities.get(at).is_some(), "{at:?}");
          stocks += 1;
        }
      }
    }
    assert_eq!(stocks, 6);
    assert_eq!(kind(&session, his), stone);
    let over = his.add(0, 1, 0);
    assert_eq!(kind(&session, over), BlockKind::Air, "no hall round it");
    // The log is there and cannot be taken.
    let log = Lectern {
      book: Some(BookId::HarbourLog),
      fixed: true,
    };
    let entity = session.block_entities.get(town.log());
    assert_eq!(entity, Some(&BlockEntity::Lectern(log)));
    // What he takes away stays away, and what he leaves in the shut lot is
    // never looked at again.
    put(&mut session, town.bell(), BlockKind::Air);
    put(&mut session, his, BlockKind::Air);
    for _ in 0..300 {
      session.build_town();
    }
    assert_eq!(kind(&session, town.bell()), BlockKind::Air);
    assert_eq!(session.level.dragon.town.shut, 1 << 6, "for good");
    end(session, &dir);
  }

  #[test]
  fn r642_new_land_changes_nothing_but_the_list() {
    let dir = scratch("r642_new_land");
    let (mut session, town) = in_the_end(&dir);
    let pos = town.log().chunk();
    load_new(&mut session, pos);
    let chunk = session.world.chunk_mut(pos).expect("it is loaded");
    chunk.dirty = false;
    let before = chunk.clone();
    for _ in 0..5 {
      session.build_town();
    }
    assert_eq!(session.level.dragon.town.laid, [pos]);
    assert_eq!(session.level.dragon.town.shut, 0);
    assert_eq!(session.world.chunk(pos), Some(&before));
    end(session, &dir);
  }

  #[test]
  fn r642_a_stone_that_would_lie_in_his_body_waits() {
    let dir = scratch("r642_his_body");
    let (mut session, town) = in_the_end(&dir);
    let area = town.lot(15).expect("the bell");
    let around = chunks_of(&area).grown(1);
    for pos in around.positions() {
      load_old(&mut session, pos);
    }
    session.level.dragon.town.open = (1 << 17) - 1;
    let post = town.bell().add(-1, -2, 0);
    let list = |session: &Session| {
      session.level.dragon.town.laid.contains(&post.chunk())
    };
    stand(&mut session, block_feet(post));
    for _ in 0..60 {
      session.build_town();
    }
    assert!(!list(&session), "he stands where a post belongs");
    assert_eq!(kind(&session, post), BlockKind::Air);
    // The chunks beside him do not wait for him.
    let laid = session.level.dragon.town.laid.len();
    assert!(laid >= 8, "only {laid} of the nine or more");
    stand(&mut session, block_feet(post.add(0, 0, -3)));
    for _ in 0..3 {
      session.build_town();
    }
    assert!(list(&session));
    let pillar = BlockKind::Rock(RockKind::PurpurPillar);
    assert_eq!(kind(&session, post), pillar);
    end(session, &dir);
  }

  /// The chunks that have to be there before `gate` can have its place
  /// `place`: those of the box round it.
  fn gate_chunks(
    town: &HarbourTown,
    gate: EndGate,
    place: usize,
  ) -> ChunkRect {
    chunks_of(&court_of(&town.gate(gate, place, Content::get())))
  }

  /// Loads old land under every place of both gates.
  fn load_gates(session: &mut Session, town: &HarbourTown) {
    let mut chunks: Vec<ChunkPos> = Vec::new();
    for gate in [EndGate::Home, EndGate::Old] {
      for place in 0..GATE_PLACES {
        chunks.extend(gate_chunks(town, gate, place).positions());
      }
    }
    chunks.sort_unstable();
    chunks.dedup();
    for pos in chunks {
      load_old(session, pos);
    }
  }

  /// The cells of `gate` in its place `place` that hold their block, and the
  /// number of all.
  fn standing(
    session: &Session,
    town: &HarbourTown,
    gate: EndGate,
    place: usize,
  ) -> (usize, usize) {
    let cells = town.gate(gate, place, Content::get());
    let there = cells
      .iter()
      .filter(|(at, state)| session.world.block(*at) == Some(*state));
    (there.count(), cells.len())
  }

  #[test]
  fn r642_a_gate_whose_place_is_taken_stands_in_the_next_one() {
    let dir = scratch("r642_gates");
    let (mut session, town) = in_the_end(&dir);
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates, [0, 0], "no land yet");
    load_gates(&mut session, &town);
    // Something of his in the first place of the gate home.
    let (arrival, _) = town.arrival(0);
    let torch = arrival.add(1, 0, -4);
    put(&mut session, torch, BlockKind::Torch);
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates, [2, 1]);
    assert_eq!(kind(&session, torch), BlockKind::Torch);
    let (there, all) = standing(&session, &town, EndGate::Home, 1);
    assert_eq!(there, all, "the gate home in its second place");
    // The way to the old island has no portal yet.
    let (there, all) = standing(&session, &town, EndGate::Old, 0);
    assert_eq!(there, all - 9);
    session.level.dragon.old_way = Some(false);
    session.place_gates();
    assert_eq!(standing(&session, &town, EndGate::Old, 0).0, all - 9);
    session.level.dragon.act = DragonAct::Gone;
    session.place_gates();
    assert_eq!(standing(&session, &town, EndGate::Old, 0).0, all);
    // It is kept, whatever he does in the first place.
    put(&mut session, torch, BlockKind::Air);
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates, [2, 1]);
    end(session, &dir);
  }

  /// A seed in whose harbour a corner of the box round the gate home, in its
  /// first place, lies in a chunk without a cell of the gate, and this
  /// chunk. It is so in 48 of the 256 ways in which the chunks can lie.
  fn lonely_corner() -> (i64, ChunkPos) {
    (0..200)
      .find_map(|seed| {
        let town = HarbourTown::of_seed(seed);
        let cells = town.gate(EndGate::Home, 0, Content::get());
        let holds = |pos: ChunkPos| {
          cells.iter().any(|(at, _)| at.chunk() == pos)
        };
        let mut round = gate_chunks(&town, EndGate::Home, 0).positions();
        round.find(|pos| !holds(*pos)).map(|corner| (seed, corner))
      })
      .expect("one harbour in five has such a corner")
  }

  #[test]
  fn r642_a_gate_waits_for_the_chunk_at_the_corner_of_its_court() {
    let dir = scratch("r642_corner");
    let (mut session, _) = in_the_end(&dir);
    let (seed, corner) = lonely_corner();
    let c = Content::get();
    let other = Generator::for_dimension(DimensionId::End, seed, c);
    session.generator = Arc::new(other);
    let town = session.generator.harbour_town();
    for pos in gate_chunks(&town, EndGate::Home, 0).positions() {
      if pos != corner {
        load_old(&mut session, pos);
      }
    }
    // Every cell of the gate has its land, but not all that he looks at.
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates[0], 0, "it waits");
    load_old(&mut session, corner);
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates[0], 1);
    let (there, all) = standing(&session, &town, EndGate::Home, 0);
    assert_eq!(there, all);
    end(session, &dir);
  }

  #[test]
  fn r642_a_gate_is_no_lid_over_his_cellar() {
    let dir = scratch("r642_cellar");
    let (mut session, town) = in_the_end(&dir);
    load_gates(&mut session, &town);
    // A shaft in the middle of the first place, and at its foot a chest.
    let (arrival, _) = town.arrival(0);
    let mouth = arrival.add(0, -1, -7);
    for down in 0..3 {
      put(&mut session, mouth.add(0, -down, 0), BlockKind::Air);
    }
    let chest = mouth.add(0, -3, 0);
    put(&mut session, chest, BlockKind::Chest);
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates, [2, 1]);
    assert_eq!(kind(&session, mouth), BlockKind::Air, "it stays open");
    assert_eq!(kind(&session, chest), BlockKind::Chest);
    end(session, &dir);
  }

  #[test]
  fn r642_one_who_was_in_the_end_before_finds_the_old_gate_open() {
    let dir = scratch("r642_old_way");
    let (mut session, town) = in_the_end(&dir);
    load_gates(&mut session, &town);
    session.level.dragon.old_way = Some(true);
    session.place_gates();
    let (there, all) = standing(&session, &town, EndGate::Old, 0);
    assert_eq!(there, all, "while she lives");
    end(session, &dir);
  }

  #[test]
  fn r642_three_places_that_are_taken_leave_no_gate() {
    let dir = scratch("r642_no_gate");
    let (mut session, town) = in_the_end(&dir);
    load_gates(&mut session, &town);
    for place in 0..GATE_PLACES {
      let (arrival, _) = town.arrival(place);
      put(&mut session, arrival.add(0, 0, -4), BlockKind::Torch);
    }
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates, [NO_GATE, 1]);
    for place in 0..GATE_PLACES {
      let (arrival, _) = town.arrival(place);
      let middle = arrival.add(0, -1, -7);
      assert_ne!(kind(&session, middle), BlockKind::EndPortal, "{place}");
    }
    end(session, &dir);
  }

  #[test]
  fn r642_the_gates_of_new_land_are_taken_as_they_stand() {
    let dir = scratch("r642_new_gates");
    let (mut session, town) = in_the_end(&dir);
    let mut chunks: Vec<ChunkPos> = Vec::new();
    for gate in [EndGate::Home, EndGate::Old] {
      chunks.extend(gate_chunks(&town, gate, 0).positions());
    }
    chunks.sort_unstable();
    chunks.dedup();
    for &pos in &chunks {
      load_new(&mut session, pos);
    }
    // He has put up a torch in the court before anybody asked.
    let (arrival, _) = town.arrival(0);
    put(&mut session, arrival.add(1, 0, -4), BlockKind::Torch);
    session.place_gates();
    assert_eq!(session.level.dragon.town.gates, [1, 1]);
    end(session, &dir);
  }

  #[test]
  fn r642_the_lamps_come_on_one_a_tick_the_great_light_first() {
    let dir = scratch("r642_lamps");
    let (mut session, town) = in_the_end(&dir);
    let c = Content::get();
    for pos in ChunkRect::around(town.light().chunk(), 1).positions() {
      load_new(&mut session, pos);
    }
    stand(&mut session, block_feet(town.light()));
    let is_lit = |session: &Session, at: BlockPos| {
      let state = session.world.block(at)?;
      Some(c.blocks.value(state, PropertyKey::Lit) == Some(1))
    };
    let lit = |session: &Session| {
      let lamps = town.sleeping_lamps().into_iter();
      lamps.filter(|at| is_lit(session, *at) == Some(true)).count()
    };
    session.level.dragon.act = DragonAct::Falling;
    session.level.dragon.clock = WAKES_AT - 1;
    session.tick_town();
    assert_eq!(lit(&session), 0);
    session.level.dragon.clock = WAKES_AT;
    session.tick_town();
    assert_eq!(lit(&session), 1);
    assert_eq!(is_lit(&session, town.light()), Some(true));
    // Far away nothing is looked at, and nothing is lost.
    let far = block_feet(town.light().add(0, 0, 2_000));
    stand(&mut session, far);
    session.tick_town();
    assert_eq!(lit(&session), 1);
    stand(&mut session, block_feet(town.light()));
    session.tick_town();
    assert_eq!(lit(&session), 2);
    // The seven storeys and the great light: all that is loaded here.
    for _ in 0..60 {
      session.tick_town();
    }
    assert_eq!(lit(&session), 27 + 14);
    end(session, &dir);
  }

  #[test]
  fn r642_the_candle_and_the_last_page_wait_until_she_is_gone() {
    let dir = scratch("r642_last_page");
    let (mut session, town) = in_the_end(&dir);
    let c = Content::get();
    let candle = town.twelfth_candle();
    for at in [candle, town.log()] {
      load_new(&mut session, at.chunk());
    }
    stand(&mut session, block_feet(town.cloth()));
    let stand_with = |book| {
      BlockEntity::Lectern(Lectern {
        book: Some(book),
        fixed: true,
      })
    };
    let log = stand_with(BookId::HarbourLog);
    session.block_entities.insert(town.log(), log.clone());
    let burns = |session: &Session| {
      let state = session.world.block(candle).expect("it is loaded");
      c.blocks.value(state, PropertyKey::Lit) == Some(1)
    };
    for act in [DragonAct::Unmet, DragonAct::Circling, DragonAct::Falling] {
      session.level.dragon.act = act;
      session.tick_town();
      assert!(!burns(&session), "{act:?}");
      let entity = session.block_entities.get(town.log());
      assert_eq!(entity, Some(&log), "{act:?}");
    }
    session.level.dragon.act = DragonAct::Gone;
    session.tick_town();
    assert!(burns(&session));
    let entity = session.block_entities.get(town.log());
    assert_eq!(entity, Some(&stand_with(BookId::HarbourLogEnd)));
    end(session, &dir);
  }

  #[test]
  fn r642_the_gift_comes_after_two_seconds_and_once() {
    let dir = scratch("r642_gift");
    let (mut session, town) = on_the_cloth(&dir);
    let tick = |session: &mut Session, ticks: u32| {
      for _ in 0..ticks {
        session.tick_town();
      }
    };
    tick(&mut session, 39);
    assert!(!session.level.dragon.town.gift);
    assert_eq!(points(&session), 0);
    // He walks off, and the two seconds begin anew.
    stand(&mut session, block_feet(town.cloth().add(0, 0, -41)));
    tick(&mut session, 1);
    stand(&mut session, block_feet(town.cloth()));
    tick(&mut session, 39);
    assert!(!session.level.dragon.town.gift);
    tick(&mut session, 1);
    assert!(session.level.dragon.town.gift);
    assert_eq!(points(&session), GIFT_POINTS);
    assert_eq!(kind(&session, town.egg()), BlockKind::DragonEgg);
    assert!(session.saving.is_some(), "a save begins");
    put(&mut session, town.egg(), BlockKind::Air);
    tick(&mut session, 200);
    assert_eq!(points(&session), GIFT_POINTS, "once in a world");
    assert_eq!(kind(&session, town.egg()), BlockKind::Air);
    end(session, &dir);
  }

  #[test]
  fn r642_the_gift_waits_for_her_death_for_him_and_for_the_land() {
    let dir = scratch("r642_gift_waits");
    let (mut session, town) = on_the_cloth(&dir);
    assert!(session.gift_is_due());
    session.level.dragon.act = DragonAct::Falling;
    assert!(!session.gift_is_due(), "she is not gone yet");
    session.level.dragon.act = DragonAct::Gone;
    session.player.dead = true;
    assert!(!session.gift_is_due(), "he is dead");
    session.player.dead = false;
    stand(&mut session, block_feet(town.cloth().add(0, 41, 0)));
    assert!(!session.gift_is_due(), "he flies high over it");
    stand(&mut session, block_feet(town.cloth().add(0, 39, 0)));
    assert!(session.gift_is_due());
    // The land of the cloth is not whole: it is due when it comes.
    let chunk = town.egg().chunk();
    let gone = session.world.chunk_mut(chunk).expect("it is loaded");
    gone.status = ChunkStatus::Decorated;
    assert!(!session.gift_is_due());
    let back = session.world.chunk_mut(chunk).expect("it is loaded");
    back.status = ChunkStatus::Full;
    assert!(session.gift_is_due());
    end(session, &dir);
  }

  #[test]
  fn r642_a_quit_a_tick_after_the_landing_loses_no_gift() {
    let dir = scratch("r642_gift_quit");
    let (mut session, town) = on_the_cloth(&dir);
    session.tick_town();
    assert_eq!(session.town.due, 1);
    session.close().expect("the world is saved");
    let mut again = reopen(&dir);
    assert_eq!(again.level.dragon.act, DragonAct::Gone);
    assert!(!again.level.dragon.town.gift);
    let chunks = cloth_chunks(&town);
    assert!(chunks.positions().all(|pos| {
      again.level.dragon.town.laid.contains(&pos)
    }));
    for pos in chunks.positions() {
      load_new(&mut again, pos);
    }
    stand(&mut again, block_feet(town.cloth()));
    for _ in 0..GIFT_NEAR.1 {
      again.tick_town();
    }
    assert!(again.level.dragon.town.gift);
    end(again, &dir);
  }

  #[test]
  fn r642_the_egg_takes_the_next_cell_when_its_own_is_taken() {
    let dir = scratch("r642_egg");
    let (mut session, town) = on_the_cloth(&dir);
    let egg = town.egg();
    assert_eq!(session.place_for_the_egg(egg), Some(egg));
    let stone = BlockKind::Rock(RockKind::Cobblestone);
    put(&mut session, egg, stone);
    let next = session.place_for_the_egg(egg).expect("there is room");
    assert_eq!(next, egg.add(0, 1, 0), "on top of what he has set there");
    for _ in 0..GIFT_NEAR.1 {
      session.tick_town();
    }
    assert_eq!(kind(&session, egg), stone, "his block stays");
    assert_eq!(kind(&session, next), BlockKind::DragonEgg);
    end(session, &dir);
  }

  /// The ship of the harbour with free land at the quay, in range of a
  /// player at her mooring.
  fn at_the_quay(dir: &Path) -> (Session, GreatShip) {
    let (mut session, _) = in_the_end(dir);
    let ship = session
      .generator
      .great_ship(HARBOUR_SHIP)
      .expect("the harbour has a ship");
    session.level.end.sites.push((ship.id(), true));
    look_round(&mut session, ship.mooring());
    (session, ship)
  }

  /// Sets the player down in the cell `at`, and has the fleet look who is
  /// near.
  fn look_round(session: &mut Session, at: BlockPos) {
    let feet = block_feet(at);
    stand(session, feet);
    let reach = session.load_radius();
    let end = &session.level.end;
    session.fleet.gather(&session.generator, end, feet, reach);
  }

  #[test]
  fn r642_the_site_of_the_harbours_ship_is_free_with_the_town_beside_it() {
    let dir = scratch("r642_site");
    let (mut session, _) = in_the_end(&dir);
    let ship = session.generator.great_ship(HARBOUR_SHIP);
    let ship = ship.expect("the harbour has a ship");
    look_round(&mut session, ship.mooring());
    let near = session.fleet.ship(ship.id()).expect("she is in range");
    assert!(!near.open && !near.unseen.is_empty());
    let chunks: Vec<ChunkPos> = near.unseen.clone();
    for &pos in &chunks {
      load_new(&mut session, pos);
    }
    for _ in 0..chunks.len() {
      session.look_through_a_site();
    }
    assert_eq!(session.level.end.site(ship.id()), Some(true));
    end(session, &dir);
  }

  #[test]
  fn r642_the_harbours_ship_sails_out_and_is_back_after_the_dream() {
    let dir = scratch("r642_voyage");
    let (mut session, ship) = at_the_quay(&dir);
    let deck = ship.dock_cell(ShipPlan::DECK_START);
    look_round(&mut session, deck);
    assert_eq!(session.aboard(), Some(ship.id()));
    let moored = session.place();
    session.sail_ship(&ship, 1_150).expect("she sails");
    let out = session.place() - moored;
    assert!(out.x > 900.0 && out.z.abs() < 10.0, "she is {out:?} away");
    // He falls asleep now, and she is home when he has left the End.
    assert!(session.leave_the_ship());
    let voyage = session.level.end.voyage.expect("until he has left");
    assert_eq!(voyage.stage, VoyageStage::Docked);
    session.leave_ships();
    session.fleet.settle(&session.level.end);
    assert!((session.place() - moored).length() < 1e-6, "at her quay");
    let near = session.fleet.ship(ship.id()).expect("she is in range");
    assert!(near.open && near.shown);
    end(session, &dir);
  }
}
