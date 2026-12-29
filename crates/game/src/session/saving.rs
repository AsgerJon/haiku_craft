//! What a session must not lose between a change and the file that keeps
//! it (R572): the loot of a decorated chunk, a chunk that counts as
//! unchanged when the session ends, a chunk whose entities do not decode,
//! and a save that the disk refuses.
//!
//! A save runs beside the game (R585). The main thread copies what has
//! changed, a little in each tick, and a thread of the world's save
//! encodes and writes it. `SaveRun` says how that stays one picture of
//! the world.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeSet, HashMap};
use std::time::{Duration, Instant};

use haiku_core::{BlockPos, ChunkPos, DimensionId, EntityId};
use haiku_gen::is_yard;
use haiku_items::BlockEntity;
use haiku_save::{ChunkCapture, SaveError};
use haiku_world::{ChunkRegion, ScheduledTick};

use super::{nearest_first, Session, SAVE_RETRY_TICKS};
use crate::chunk_budget::ChunkBudget;
use crate::game_error::GameError;
use crate::perf_counter::Counter;
use crate::perf_phase::Phase;
use crate::save_run::SaveRun;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The jobs of the save thread that may wait before a save copies more
/// chunks (R585), so that the copies do not pile up when the thread is
/// behind. The spec has at most 128 chunk writes in flight (L5266).
const COPY_BACKLOG: usize = 128;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Gives a region that was just decorated back to the world, and fills
  /// the chests and dispensers that its centre chunk got.
  ///
  /// They are filled here and not when the chunk is finished, because a
  /// chunk is saved with its status and its block entities (Spec 11.5.2,
  /// L5265): one that is saved as `Decorated` is never decorated again,
  /// and a list of chests to fill later would be gone with the session.
  /// The centre counts as changed even when decoration wrote no block in
  /// it, since its status changed.
  ///
  /// # Panics
  ///
  /// When a pending chest or arrow fill lies outside the centre chunk
  /// (`stash_pending_chests`), or a block entity already stands at one
  /// (`fill_pending_chests`).
  pub(super) fn keep_decorated(&mut self, mut region: ChunkRegion) {
    let centre = region.center();
    self.stash_pending_chests(&mut region);
    self.world.put_region(region);
    self.fill_pending_chests(centre);
    self.mark_changed(centre);
  }

  /// Marks every loaded chunk as changed, so that the save that ends the
  /// session writes all of them (Spec 11.5.3, L5274).
  ///
  /// The mark is set by block changes and by entities that come, go or
  /// cross a chunk border (R70), but not by a mob that moved or grew
  /// inside its chunk, nor by light. Those changes are saved here.
  pub(super) fn mark_all_changed(&mut self) {
    for pos in self.world.chunk_positions() {
      self.mark_changed(pos);
    }
  }

  /// Marks the loaded chunk at `pos` as changed since its last save.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub(super) fn mark_changed(&mut self, pos: ChunkPos) {
    let chunk = self
      .world
      .chunk_mut(pos)
      .unwrap_or_else(|| panic!("the chunk {pos:?} to mark is not loaded"));
    chunk.dirty = true;
  }

  /// Goes on without the entities of the chunk at `pos`, which was just
  /// read and whose entity blob `blob` does not decode for `reason`.
  ///
  /// A bad record is reported and skipped (Spec 11.5.6, L5291). The bytes
  /// go to the quarantine file, as those of a bad chunk do (R54), and the
  /// chunk is written again without them at the next save.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when the quarantine file cannot be written.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub(super) fn skip_entities(
    &mut self,
    pos: ChunkPos,
    blob: &[u8],
    reason: &str,
  ) -> Result<(), GameError> {
    let kept = self
      .save
      .quarantine_entities(pos, reason, blob)
      .map_err(GameError::Save)?;
    self.chat.push(format!(
      "The entities of chunk {}, {} were quarantined to {}: {reason}",
      pos.x,
      pos.z,
      kept.display()
    ));
    self.mark_changed(pos);
    Ok(())
  }

  /// Begins to save the changed chunks, every queued chunk, the level and
  /// the player, for a save that is not the last one (R585). `keep_saving`
  /// goes on with it, in every tick, and in every frame while the world
  /// stands still.
  ///
  /// When a save is under way, it takes in what has changed until now, and
  /// if it cannot any more, another one follows it. Nothing is saved while
  /// a portal trip waits for its destination (R572, see `save_all`).
  ///
  /// What the story of the dragon still holds of his is put down first, so
  /// that the save has it (`drop_waiting`; R640).
  pub(crate) fn begin_save(&mut self) {
    self.drop_waiting();
    if self.arrival.is_some() {
      return;
    }
    match &mut self.saving {
      Some(run) => run.ask_again(),
      None => self.saving = Some(SaveRun::new()),
    }
  }

  /// Begins the save that ends the session, for a world that stands still
  /// from here on. `close` finds the world saved once this save is over.
  pub(crate) fn begin_last_save(&mut self) {
    self.settle_for_good();
    self.begin_save();
    if let Some(run) = &mut self.saving {
      run.make_last();
    }
  }

  /// Brings the world into the state that the last save writes: no open
  /// menu, no land with the workers, no stones of the stage of the dragon
  /// that are still to go or to come (R640), no sculk that still grows
  /// (R679), no light on its way, and every chunk marked as changed.
  pub(super) fn settle_for_good(&mut self) {
    // R572: the save holds no menu, so what an open one holds goes back
    // to the inventory first, and the rest drops at the player.
    self.close_menu();
    // R584: before the marks below, since what is out cannot be marked.
    self.recall_land();
    // R640: no world opens with half an island.
    self.settle_stones();
    self.settle_sculk();
    // R572: the light queue is not saved, and a chunk that is saved as
    // `Full` is never lit from the start again, so the work is finished
    // before the last save.
    self.world.process_light(usize::MAX);
    self.mark_all_changed();
  }

  /// Hands the dimension that he leaves to the save thread, and does not
  /// wait for it (R653): every queued chunk, and then the level and the
  /// player as they are now, before he is anywhere else. For the change of
  /// dimension, when no chunk is loaded any more and no save is under way.
  ///
  /// It is a save like any other from there on. `keep_saving` takes in that
  /// it is written, or that it was refused, and then the chunks are still
  /// queued for the dimension that they were in. The next change of
  /// dimension waits for it, and so does the end of the session. Refused
  /// land is never written without the level and the player of this moment
  /// (`WorldSave::write_parting`; R704).
  ///
  /// In the middle of a trip the level and the player stay as the files have
  /// them (R572), and only the chunks are written.
  ///
  /// # Panics
  ///
  /// When a save is under way, or a chunk is still loaded.
  pub(super) fn write_behind(&mut self) {
    assert!(self.saving.is_none(), "one save after the other");
    let bare = self.world.loaded_chunks().next().is_none();
    assert!(bare, "all land is queued before it is written");
    if self.arrival.is_some() {
      self.save.write_queued(usize::MAX);
      return;
    }
    self.sync_level();
    self.save.write_parting(&self.level, &self.player);
    self.saving = Some(SaveRun::closed());
  }

  /// Whether a save is under way, or a write of unloaded chunks.
  pub(crate) fn is_saving(&self) -> bool {
    self.saving.is_some() || self.save.backlog() > 0
  }

  /// The share of the save under way that is done, from 0 to 1, for a bar.
  /// It is 1 once only the files are missing.
  pub(crate) fn save_share(&self) -> f32 {
    let backlog = self.save.backlog();
    self.saving.as_ref().map_or(1.0, |run| run.share(backlog))
  }

  /// Takes in what the save thread has answered, and goes on with the save
  /// under way, if there is one, for about `limit` (R585).
  ///
  /// When the disk refuses a write, play goes on and the write is tried
  /// again after `SAVE_RETRY_TICKS` (Spec 11.5.3, L5273). Nothing is lost
  /// by that: the chunks of the save count as changed again, and an
  /// unloaded chunk stays in the unload queue, until they are written.
  ///
  /// # Errors
  ///
  /// As `goes_on_without`.
  ///
  /// # Panics
  ///
  /// When the save thread panicked, with its message.
  pub(super) fn keep_saving(
    &mut self,
    limit: Duration,
  ) -> Result<(), GameError> {
    let outcome = self.save.poll();
    self.go_on_after(outcome, limit)
  }

  /// The step of `keep_saving` that follows a look at the answers of the
  /// save thread, which gave `outcome`.
  ///
  /// # Errors
  ///
  /// As `goes_on_without`.
  fn go_on_after(
    &mut self,
    outcome: Result<(), SaveError>,
    limit: Duration,
  ) -> Result<(), GameError> {
    if let Err(error) = self.take_progress(outcome) {
      return self.goes_on_without(GameError::Save(error));
    }
    self.copy_step(&mut ChunkBudget::timed(limit));
    Ok(())
  }

  /// `keep_saving` for a frame of a world that stands still, as behind the
  /// pause menu, whose save no tick goes on with (L5083, R585).
  ///
  /// When the save thread falls behind, what is left of `limit` goes into
  /// waiting for it and copying on. So a hidden window, which draws about
  /// one frame a second, copies more than `COPY_BACKLOG` chunks in each.
  /// The wait ends with `limit` too, however slow the disk is.
  ///
  /// # Errors
  ///
  /// As `goes_on_without`.
  ///
  /// # Panics
  ///
  /// As `keep_saving`.
  pub(crate) fn save_while_still(
    &mut self,
    limit: Duration,
  ) -> Result<(), GameError> {
    if !self.is_saving() {
      return Ok(());
    }
    let mark = Instant::now();
    let mut result = self.keep_saving(limit);
    while result.is_ok() && self.is_copying() && mark.elapsed() < limit {
      let rest = limit.saturating_sub(mark.elapsed());
      let outcome = self.save.wait_at_most(COPY_BACKLOG / 2, rest);
      let rest = limit.saturating_sub(mark.elapsed());
      result = self.go_on_after(outcome, rest);
    }
    self.perf.record(Phase::Save, mark.elapsed());
    result
  }

  /// Whether a save is under way whose closing step is still to come.
  fn is_copying(&self) -> bool {
    self.saving.as_ref().is_some_and(|run| !run.is_closed())
  }

  /// Waits until no save and no write of unloaded chunks is under way, and
  /// deals with a refused one as `keep_saving` does. A test that reads the
  /// files of a session calls this first.
  ///
  /// # Errors
  ///
  /// As `goes_on_without`.
  ///
  /// # Panics
  ///
  /// As `keep_saving`.
  pub fn finish_saving(&mut self) -> Result<(), GameError> {
    let Err(error) = self.drive_saving() else {
      return Ok(());
    };
    self.goes_on_without(GameError::Save(error))?;
    // The save thread still has to answer that it goes on after the refused
    // write.
    self.save.wait_until(0).map_err(GameError::Save)
  }

  /// Does the save under way without a break, and waits until everything
  /// that was handed to the save thread is written.
  ///
  /// # Errors
  ///
  /// The error of a refused write, which ends the save under way as
  /// `keep_saving` says.
  pub(super) fn drive_saving(&mut self) -> Result<(), SaveError> {
    loop {
      self.copy_step(&mut ChunkBudget::unlimited());
      let left = if self.is_copying() { COPY_BACKLOG / 2 } else { 0 };
      let outcome = self.save.wait_until(left);
      self.take_progress(outcome)?;
      if !self.is_saving() {
        return Ok(());
      }
    }
  }

  /// Takes in how far the save thread is: counts what it wrote, passes on
  /// its notices, and ends the save under way when all of it is written or
  /// when `outcome` says that a part was refused. Gives `outcome` back.
  fn take_progress(
    &mut self,
    outcome: Result<(), SaveError>,
  ) -> Result<(), SaveError> {
    let written = self.save.take_written();
    self.perf.add(Counter::ChunksSaved, written as u64);
    self.pass_on_notices();
    if outcome.is_err() {
      self.give_up_save();
      return outcome;
    }
    if self.save.backlog() > 0 {
      return Ok(());
    }
    if let Some(run) = self.saving.take() {
      if run.is_closed() {
        self.all_saved = run.is_last() && run.follower().is_none();
        self.saving = run.follower();
      } else {
        self.saving = Some(run);
      }
    }
    Ok(())
  }

  /// Passes the notices of the save on to the chat.
  ///
  /// Each of them tells of a file that was damaged and set aside. The chunks
  /// that lay in it are in no file any more, whatever `kept` says of them,
  /// so from here on every loaded chunk is written when it goes (R618).
  pub(super) fn pass_on_notices(&mut self) {
    let notes = self.save.take_notices();
    if !notes.is_empty() {
      self.kept.clear();
    }
    self.chat.extend(notes);
  }

  /// Ends the save under way, of which a part was refused. Its chunks count
  /// as changed again, and an autosave comes after `SAVE_RETRY_TICKS`.
  ///
  /// None of them counts as kept either (R618). One that a worker has gets
  /// its mark only at the next save, and could unload before that.
  fn give_up_save(&mut self) {
    let Some(run) = self.saving.take() else {
      return;
    };
    for pos in run.copied_chunks() {
      self.kept.remove(&pos);
      self.mark_if_loaded(pos);
    }
    self.autosave_in = SAVE_RETRY_TICKS;
  }

  /// Copies chunks for the save under way, as far as `budget` allows and
  /// the save thread keeps up, and closes the save when little is left.
  fn copy_step(&mut self, budget: &mut ChunkBudget) {
    let Some(mut run) = self.saving.take() else {
      return;
    };
    if !run.is_closed() && self.save.backlog() < COPY_BACKLOG {
      self.copy_changed(&mut run, budget);
    }
    self.saving = Some(run);
  }

  /// The copies of `copy_step`. The closing step runs in one go, whatever
  /// the budget says: all that changed since its copy, then the queued
  /// chunks, the level and the player. So a call with a limit that copies
  /// chunks of a round ends with them, and the look at what changed and
  /// the closing step come in the next one, with its whole limit.
  fn copy_changed(&mut self, run: &mut SaveRun, budget: &mut ChunkBudget) {
    let mut ticks = self.world.scheduled_by_chunk();
    let mut members = self.entities.saved_by_chunk();
    let mut copied = false;
    loop {
      while let Some(pos) = run.upcoming() {
        if self.save.backlog() >= COPY_BACKLOG || !budget.allows() {
          return;
        }
        run.pass();
        self.copy_chunk(pos, run, &ticks, &members);
        copied = true;
      }
      if (copied && budget.is_limited()) || !budget.allows() {
        return;
      }
      let mut changed = self.changed_since(run);
      if !run.wants_round(changed.len()) {
        // R584: land that a worker decorates reads as not loaded, so the
        // rounds pass over it. The save must hold all of the world as it is
        // in this tick, or a tree would be cut off where the land that was
        // out begins. It comes home in 5 to 12 ms.
        if !self.lent.is_empty() {
          self.recall_land();
          ticks = self.world.scheduled_by_chunk();
          members = self.entities.saved_by_chunk();
          changed = self.changed_since(run);
        }
        for pos in changed {
          self.copy_chunk(pos, run, &ticks, &members);
        }
        self.sync_level();
        self.save.write_world(&self.level, &self.player);
        run.close();
        return;
      }
      // The last one goes first: the far chunks, which change the least.
      nearest_first(&mut changed, self.player_chunk());
      run.begin_round(changed);
    }
  }

  /// Hands a copy of the chunk at `pos` to the save thread, with what
  /// belongs to it at this moment, and counts it as unchanged. `ticks` and
  /// `members` hold the scheduled ticks and the saved entities by chunk.
  ///
  /// A chunk that was unloaded since it was listed is passed over: it
  /// waits in the unload queue, which the closing step takes along.
  ///
  /// Once the save is over, the files hold the chunk as it is now. If it is
  /// bare, `kept` remembers that, and otherwise it forgets the chunk (R618).
  fn copy_chunk(
    &mut self,
    pos: ChunkPos,
    run: &mut SaveRun,
    ticks: &HashMap<ChunkPos, Vec<ScheduledTick>>,
    members: &HashMap<ChunkPos, Vec<EntityId>>,
  ) {
    let Some(chunk) = self.world.chunk_mut(pos) else {
      return;
    };
    chunk.dirty = false;
    let chunk = chunk.clone();
    let store: Vec<(BlockPos, BlockEntity)> = self
      .block_entities
      .in_chunk(pos)
      .into_iter()
      .map(|(at, entity)| (at, entity.clone()))
      .collect();
    let ids = members.get(&pos).map_or(&[][..], Vec::as_slice);
    let capture = ChunkCapture {
      chunk,
      block_entities: store.clone(),
      ticks: ticks.get(&pos).map_or_else(Vec::new, Vec::clone),
      game_time: self.world.game_time,
      entity_blob: self.entities.encode_ids(ids),
    };
    if self.is_bare(&store, &capture.ticks, &capture.entity_blob) {
      self.kept.insert(pos, capture.chunk.changes());
    } else {
      self.kept.remove(&pos);
    }
    self.save.copy_chunk(capture);
    run.note_copy(pos, store);
  }

  /// Whether a chunk with these block entities, scheduled ticks and entities
  /// is bare: it holds nothing but blocks, light and biomes, so its mark and
  /// its number tell every change of it (R618).
  pub(super) fn is_bare(
    &self,
    block_entities: &[(BlockPos, BlockEntity)],
    ticks: &[ScheduledTick],
    entity_blob: &[u8],
  ) -> bool {
    block_entities.is_empty()
      && ticks.is_empty()
      && entity_blob == self.entities.encode_ids(&[])
  }

  /// `capture_unload` for a chunk that the save may leave out: `None` when
  /// the files hold it already, just as it is (docs/aether_design.md, 8.5;
  /// R618). Most of the land is like that, and to encode and write all of
  /// it took the larger part of a change of dimension.
  ///
  /// This is the one place in which a change could be lost, so all of this
  /// must hold:
  ///
  /// - No save is under way. The copies of one may still be refused, and
  ///   then nobody could mark a chunk that has left the world.
  /// - The chunk lay bare in the files, and `kept` has its number of that
  ///   moment. Light raises that number.
  /// - It has the same number and no mark now. A block or a biome that is
  ///   written sets the mark, and not each of them raises the number.
  /// - It is bare now. A creature that came and went in between does not
  ///   matter, since the file knows of none. A chunk that was saved with one
  ///   in it has no number in `kept`.
  ///
  /// A chunk of the yard has no file at all, so there it is always `None`
  /// (docs/dragon_design.md, 8.3; R640).
  ///
  /// # Panics
  ///
  /// When the position is not loaded.
  pub(super) fn unload_chunk(
    &mut self,
    pos: ChunkPos,
  ) -> Option<ChunkCapture> {
    let kept = self.kept.remove(&pos);
    let capture = self.capture_unload(pos);
    self.needs_a_file(kept, &capture).then_some(capture)
  }

  /// The question of `unload_chunk` for the chunk in `capture`, which has
  /// just left the world: whether it has to be written. `kept` is what
  /// `Session::kept` had of it.
  fn needs_a_file(&self, kept: Option<u64>, capture: &ChunkCapture) -> bool {
    let ChunkCapture {
      chunk,
      block_entities,
      ticks,
      entity_blob,
      ..
    } = capture;
    let as_saved = self.saving.is_none()
      && !chunk.dirty
      && kept == Some(chunk.changes())
      && self.is_bare(block_entities, ticks, entity_blob);
    !as_saved && !self.is_in_yard(chunk.pos)
  }

  /// `unload_chunk` for all land at once, for a world and an entity store
  /// that are given up right after it: queues what has to be written, and
  /// returns the rest, which the files hold just as it is (R720).
  ///
  /// The waiting block ticks and the entities are walked once for all chunks
  /// and not twice for each. With 765 of the one kind in 4,894 chunks that
  /// alone took 0.2 s by the log of the owner. No screen may show a block or
  /// a villager any more (`close_menu`).
  pub(super) fn unload_land(&mut self) -> Vec<ChunkCapture> {
    let nobody = self.entities.encode_ids(&[]);
    let mut blobs = self.entities.blobs_by_chunk();
    let (land, mut ticks) = self.world.take_land();
    self.perf.add(Counter::ChunksUnloaded, land.len() as u64);
    let mut captures = Vec::with_capacity(land.len());
    let mut as_saved = Vec::new();
    for chunk in land {
      let pos = chunk.pos;
      let blob = blobs.remove(&pos);
      let capture = ChunkCapture {
        chunk,
        block_entities: self.block_entities.take_chunk(pos),
        ticks: ticks.remove(&pos).unwrap_or_default(),
        game_time: self.world.game_time,
        entity_blob: blob.unwrap_or_else(|| nobody.clone()),
      };
      self.unloaded.push(pos);
      let kept = self.kept.remove(&pos);
      if self.needs_a_file(kept, &capture) {
        captures.push(capture);
      } else {
        as_saved.push(capture);
      }
    }
    self.save.queue_unloaded(captures);
    as_saved
  }

  /// Whether `pos` is one of the chunks of the yard, in which the pieces of
  /// the stage of the dragon lie that fall. The generator makes them anew
  /// each time, and none of them is ever saved (docs/dragon_design.md, 8.3;
  /// R640). The yard is a place of the End alone.
  pub(super) fn is_in_yard(&self, pos: ChunkPos) -> bool {
    self.dimension == DimensionId::End && is_yard(pos)
  }

  /// The loaded chunks that `run` must copy: those that changed since it
  /// copied them, or since the last save when it did not.
  ///
  /// Block entities change through the player and the menus, which do not
  /// mark chunks. So a chunk that holds one counts as changed (architecture
  /// section 5, step 8), unless `run` has copied it with just these.
  ///
  /// A chunk that is lent to a worker is not among them. Its mark is owed
  /// and given when it is home again (`mark_if_loaded`, R584).
  fn changed_since(&mut self, run: &SaveRun) -> Vec<ChunkPos> {
    for pos in std::mem::take(&mut self.owed_marks) {
      self.mark_if_loaded(pos);
    }
    for pos in self.entities.take_dirty_chunks() {
      self.mark_if_loaded(pos);
    }
    let cells = self.block_entities.positions();
    let mut holders: BTreeSet<ChunkPos> =
      cells.iter().map(|at| at.chunk()).collect();
    holders.extend(run.store_chunks());
    for pos in holders {
      if !run.has_store(pos, &self.block_entities.in_chunk(pos)) {
        self.mark_if_loaded(pos);
      }
    }
    self.dirty_chunks()
  }

  /// Marks the chunk at `pos` as changed since its last save, if it is
  /// loaded.
  ///
  /// One that is lent to a worker gets its mark at the next look at what
  /// changed, since a creature may have walked into it, and nobody would
  /// say so again (R584). One that was unloaded needs none: it waits in the
  /// unload queue whole.
  pub(super) fn mark_if_loaded(&mut self, pos: ChunkPos) {
    if let Some(chunk) = self.world.chunk_mut(pos) {
      chunk.dirty = true;
    } else if self.lent.contains(&pos) {
      self.owed_marks.push(pos);
    }
  }

  /// Reports the save that failed with `error` in chat and in the log
  /// (Spec 11.5.3, L5273), and holds the unload queue back for
  /// `SAVE_RETRY_TICKS`.
  ///
  /// # Errors
  ///
  /// Returns `error` when it is not an I/O error of the save: anything
  /// corrupt while a session runs stays fatal (R50).
  pub(super) fn goes_on_without(
    &mut self,
    error: GameError,
  ) -> Result<(), GameError> {
    if !matches!(error, GameError::Save(SaveError::Io { .. })) {
      return Err(error);
    }
    let text = format!("Failed to save: {error}");
    eprintln!("haiku_craft: {text}");
    self.chat.push(text);
    self.save_retry_in = SAVE_RETRY_TICKS;
    Ok(())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};

  use haiku_content::{BlockKind, Content, ItemKind, RockKind};
  use haiku_core::{Axis, BlockPos, DimensionHeights, DimensionId, Vec3};
  use haiku_gen::YARD_FROM_CHUNK;
  use haiku_items::{BlockEntity, ItemStack};
  use haiku_player::RespawnPoint;
  use haiku_save::{ChunkLoad, LoadedChunk};
  use haiku_world::{ArrowFill, ChestLoot, Chunk, ChunkStatus, SetBlockFlags};

  use super::*;
  use crate::arrival::{Arrival, Landing};
  use crate::save_run::CLOSING_CHUNKS;
  use crate::session::stronghold_fixture::{open, reopen, scratch, stand};
  use crate::session::{
    autosave_interval, COPY_LIMIT, UNLOAD_WRITE_BATCH, WAITING_LIMIT,
  };

  /// The chunk that the tests look at.
  const ORIGIN: ChunkPos = ChunkPos::new(0, 0);

  /// Where the chunk at `ORIGIN` gets a generated chest.
  const CHEST: BlockPos = BlockPos::new(5, 64, 9);

  /// Where the chunk at `ORIGIN` gets a generated dispenser with arrows.
  const TRAP: BlockPos = BlockPos::new(9, 63, 9);

  /// Loads an empty `Decorated` chunk of the Overworld at `pos`.
  fn load_empty(session: &mut Session, pos: ChunkPos) {
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Decorated;
    session.world.insert_chunk(chunk);
  }

  /// Loads the nine chunks round `ORIGIN` and ends the decoration of the
  /// middle one, which leaves a chest and a trap to fill.
  fn decorate_origin(session: &mut Session) {
    for x in -1..=1 {
      for z in -1..=1 {
        load_empty(session, ChunkPos::new(x, z));
      }
    }
    let mut region = session
      .world
      .take_region(ORIGIN)
      .expect("the nine chunks are loaded");
    region.push_pending_chest(CHEST, ChestLoot::Igloo);
    region.push_pending_arrows(TRAP, ArrowFill::new(2, 4));
    session.keep_decorated(region);
  }

  /// Reads the chunk at `ORIGIN` back from the save, and no other.
  fn read_origin(session: &mut Session) {
    session
      .fill_missing(ORIGIN, 0, &mut ChunkBudget::unlimited())
      .expect("the read goes through");
    assert!(session.world.chunk(ORIGIN).is_some(), "it is not saved");
  }

  /// Whether the chunk at `ORIGIN` counts as changed.
  fn origin_changed(session: &Session) -> bool {
    session.world.chunk(ORIGIN).expect("loaded").dirty
  }

  /// Puts a file where the region folder of the Overworld belongs, so
  /// that no chunk can be written, and returns its path.
  fn block_writes(session: &Session) -> PathBuf {
    let folder = session
      .save
      .dir()
      .join(DimensionId::Overworld.folder())
      .join("region");
    std::fs::remove_dir(&folder).expect("no region was written yet");
    std::fs::write(&folder, b"in the way").expect("the file is written");
    folder
  }

  /// The chat lines of `session` that report a failed save.
  fn failures(session: &Session) -> usize {
    let failed = |line: &&String| line.starts_with("Failed to save: ");
    session.chat.iter().filter(failed).count()
  }

  /// Loads `count` empty chunks, from `ORIGIN` on along x, all of them
  /// changed, and returns the position of the last one.
  fn load_row(session: &mut Session, count: usize) -> ChunkPos {
    let count = i32::try_from(count).expect("a short row");
    for x in 0..count {
      load_empty(session, ChunkPos::new(x, 0));
    }
    session.mark_all_changed();
    ChunkPos::new(count - 1, 0)
  }

  /// Loads `count` chunks, from `first` on along x, and unloads them into
  /// the queue of the save.
  fn unload_row(session: &mut Session, first: usize, count: usize) {
    let first = i32::try_from(first).expect("a short row");
    let count = i32::try_from(count).expect("a short row");
    let row: Vec<ChunkPos> =
      (first..first + count).map(|x| ChunkPos::new(x, 0)).collect();
    for &pos in &row {
      load_empty(session, pos);
    }
    let captures = session.capture_unloads(row);
    session.save.queue_unloaded(captures);
  }

  /// A row of chunks too long for the closing step alone.
  const LONG_ROW: usize = CLOSING_CHUNKS + 6;

  /// Goes on with the save under way with a budget that is spent from the
  /// start: it lists what has changed, copies one chunk, or closes.
  fn small_step(session: &mut Session) {
    session.copy_step(&mut ChunkBudget::timed(Duration::ZERO));
  }

  /// Begins a save and copies the `LONG_ROW` chunks, one in a step.
  fn copy_long_row(session: &mut Session) {
    session.begin_save();
    small_step(session);
    for left in (0..LONG_ROW).rev() {
      small_step(session);
      assert_eq!(session.dirty_chunks().len(), left, "one in a step");
    }
    assert!(!closed(session), "the closing step is still to come");
  }

  /// Whether the save under way has done its closing step.
  fn closed(session: &Session) -> bool {
    let run = session.saving.as_ref().expect("a save is under way");
    run.is_closed()
  }

  /// The chunk at `pos` as the files hold it. It is loaded, so it waits in
  /// no queue.
  fn on_disk(session: &mut Session, pos: ChunkPos) -> LoadedChunk {
    assert!(session.world.chunk(pos).is_some(), "{pos:?} is not loaded");
    let now = session.world.game_time;
    match session.save.load_chunk(pos, now).expect("the region reads") {
      ChunkLoad::Loaded(loaded) => *loaded,
      other => panic!("{pos:?} is not saved: {other:?}"),
    }
  }

  /// Puts a lamp at (8, 64, 8) of the chunk at `ORIGIN`.
  fn put_lamp(session: &mut Session) {
    let lamp = Content::get().blocks.default_state(BlockKind::Glowstone);
    session
      .world
      .set_block(BlockPos::new(8, 64, 8), lamp, SetBlockFlags::RAW)
      .expect("a loaded block takes the lamp");
  }

  /// Whether `chunk` holds the lamp of `put_lamp`.
  fn has_lamp(chunk: &Chunk) -> bool {
    let blocks = &Content::get().blocks;
    blocks.kind_of(chunk.block(8, 64, 8)) == BlockKind::Glowstone
  }

  #[test]
  fn r585_a_save_spread_over_ticks_is_the_world_of_its_last_step() {
    let dir = scratch("r585_spread");
    let mut session = open(&dir);
    let last = load_row(&mut session, LONG_ROW);
    let c = Content::get();
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    let in_first = Vec3::new(8.5, 64.0, 8.5);
    let in_last = Vec3::new(f64::from(last.x * 16) + 8.5, 64.0, 8.5);
    session
      .entities
      .drop_stacks(in_first, vec![stick.clone()], &mut session.rng);
    let cell = BlockPos::new(last.x * 16 + 3, 64, 3);
    let store = BlockEntity::empty_for(BlockKind::Dispenser)
      .expect("a dispenser keeps a store");
    session.block_entities.insert(cell, store);
    copy_long_row(&mut session);
    // Every chunk is copied. Now the stick goes from the first to the
    // last one, and a menu puts a diamond in the dispenser, which marks no
    // chunk.
    let id = session.entities.ids()[0];
    assert!(session.entities.remove(id).is_some());
    session
      .entities
      .drop_stacks(in_last, vec![stick], &mut session.rng);
    match session.block_entities.get_mut(cell) {
      Some(BlockEntity::Dispenser(slots)) => {
        *slots.slot_mut(0) = Some(ItemStack::of(ItemKind::Diamond, 1, c));
      }
      other => panic!("the dispenser stays, not {other:?}"),
    }
    small_step(&mut session);
    assert!(closed(&session), "two chunks are for the closing step");
    session.finish_saving().expect("saves");
    assert!(!session.is_saving());
    let first = on_disk(&mut session, ORIGIN);
    assert_eq!(first.entity_blob, vec![0, 0, 0, 0], "the stick is gone");
    let end = on_disk(&mut session, last);
    assert_eq!(end.entity_blob, session.entities.encode_chunk(last));
    assert_ne!(end.entity_blob, first.entity_blob, "it lies here");
    let kept = session.block_entities.get(cell).cloned();
    assert_eq!(end.block_entities, vec![(cell, kept.expect("it stays"))]);
    let span = session.perf.take_interval();
    let saved = span.counter(Counter::ChunksSaved);
    assert_eq!(saved, LONG_ROW as u64, "each chunk is written once");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_a_tick_that_copies_leaves_the_closing_step_to_the_next() {
    let dir = scratch("r585_closing_tick");
    let mut session = open(&dir);
    load_row(&mut session, LONG_ROW);
    session.begin_save();
    // The time of this budget stands still, so it is never spent.
    let still = Box::new(|| Duration::ZERO);
    let mut budget = ChunkBudget::with_clock(COPY_LIMIT, still);
    session.copy_step(&mut budget);
    assert!(session.dirty_chunks().is_empty(), "the round is copied");
    assert!(!closed(&session), "that has a tick of its own");
    small_step(&mut session);
    assert!(closed(&session));
    session.finish_saving().expect("saves");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_a_long_frame_copies_more_than_the_thread_may_have_waiting() {
    let dir = scratch("r585_long_frame");
    let mut session = open(&dir);
    let last = load_row(&mut session, 2 * COPY_BACKLOG + 1);
    session.begin_save();
    // One frame of a hidden window, with time enough on any machine.
    let limit = Duration::from_secs(600);
    session.save_while_still(limit).expect("the save goes on");
    assert!(session.dirty_chunks().is_empty(), "it waited for the thread");
    assert!(closed(&session), "and came to the closing step");
    session.finish_saving().expect("saves");
    assert_eq!(on_disk(&mut session, last).chunk.pos, last);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_unloaded_chunks_wait_for_an_idle_thread_and_go_together() {
    let dir = scratch("r585_together");
    let mut session = open(&dir);
    let batch = UNLOAD_WRITE_BATCH;
    unload_row(&mut session, 0, batch);
    session.save.write_queued(usize::MAX);
    // That write counts as under way until its answer is taken in, which
    // the tick does after it has looked at the queue.
    unload_row(&mut session, batch, batch);
    session.save_schedule().expect("a tick");
    assert_eq!(session.save.unsent_len(), batch, "one write at a time");
    session.finish_saving().expect("writes");
    assert_eq!(session.save.queued_len(), batch, "the first is written");
    unload_row(&mut session, 2 * batch, 50);
    session.save_schedule().expect("a tick");
    assert_eq!(session.save.unsent_len(), 0, "all of them go at once");
    session.finish_saving().expect("writes");
    assert_eq!(session.save.queued_len(), 0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_a_chunk_that_unloads_during_a_save_is_saved_as_it_left() {
    let dir = scratch("r585_left");
    let mut session = open(&dir);
    load_row(&mut session, LONG_ROW);
    copy_long_row(&mut session);
    put_lamp(&mut session);
    let captures = session.capture_unloads(vec![ORIGIN]);
    session.save.queue_unloaded(captures);
    small_step(&mut session);
    assert!(closed(&session));
    session.finish_saving().expect("saves");
    assert_eq!(session.save.queued_len(), 0, "the save took it along");
    // It is read from its file now.
    read_origin(&mut session);
    assert!(has_lamp(session.world.chunk(ORIGIN).expect("loaded")));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_a_chunk_that_unloads_and_returns_during_a_save_is_saved() {
    let dir = scratch("r585_returned");
    let mut session = open(&dir);
    load_row(&mut session, LONG_ROW);
    copy_long_row(&mut session);
    put_lamp(&mut session);
    let captures = session.capture_unloads(vec![ORIGIN]);
    session.save.queue_unloaded(captures);
    read_origin(&mut session);
    assert_eq!(session.save.queued_len(), 0, "it came from the queue");
    assert!(has_lamp(session.world.chunk(ORIGIN).expect("loaded")));
    assert!(origin_changed(&session), "no file has it yet");
    session.finish_saving().expect("saves");
    assert!(has_lamp(&on_disk(&mut session, ORIGIN).chunk));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_a_save_asked_for_too_late_for_one_follows_it() {
    let dir = scratch("r585_follows");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    session.mark_all_changed();
    session.begin_save();
    small_step(&mut session);
    assert!(closed(&session), "one chunk is for the closing step");
    // The pause menu opens after this change, and the save that is on its
    // way to the disk does not hold it.
    put_lamp(&mut session);
    session.begin_save();
    session.finish_saving().expect("saves");
    assert!(!session.is_saving(), "both are done");
    assert!(has_lamp(&on_disk(&mut session, ORIGIN).chunk));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_a_refused_write_gives_the_copies_of_a_save_back() {
    let dir = scratch("r585_given_back");
    let mut session = open(&dir);
    let last = load_row(&mut session, LONG_ROW);
    let in_the_way = block_writes(&session);
    // A chunk that has left is on its way to the disk as the save begins.
    let captures = session.capture_unloads(vec![last]);
    session.save.queue_unloaded(captures);
    session.save.write_queued(UNLOAD_WRITE_BATCH);
    session.begin_save();
    small_step(&mut session);
    small_step(&mut session);
    let left = LONG_ROW - 1;
    assert_eq!(session.dirty_chunks().len(), left - 1, "one is copied");
    session.finish_saving().expect("play goes on");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert!(session.saving.is_none(), "the save is given up");
    assert_eq!(session.autosave_in, SAVE_RETRY_TICKS);
    assert_eq!(session.dirty_chunks().len(), left, "all wait again");
    assert_eq!(session.save.unsent_len(), 1, "and so does the other");
    std::fs::remove_file(&in_the_way).expect("the file goes");
    session.save_all().expect("saves");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert!(session.dirty_chunks().is_empty());
    assert_eq!(session.save.queued_len(), 0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_far_chunks_stay_while_too_many_wait_for_the_disk() {
    let dir = scratch("r585_full_queue");
    let mut session = open(&dir);
    let count = i32::try_from(WAITING_LIMIT).expect("a small limit") + 2;
    for x in 0..count {
      load_empty(&mut session, ChunkPos::new(100 + x, 0));
    }
    let centre = ORIGIN;
    session.unload_far(centre, 3, &mut ChunkBudget::unlimited());
    assert_eq!(session.save.queued_len(), WAITING_LIMIT);
    assert_eq!(session.world.chunk_positions().len(), 2, "no room");
    session.save.save_chunks(Vec::new()).expect("writes");
    session.unload_far(centre, 3, &mut ChunkBudget::unlimited());
    assert_eq!(session.save.queued_len(), 2);
    assert!(session.world.chunk_positions().is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r585_the_last_save_counts_until_the_world_moves_on() {
    let dir = scratch("r585_last");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    // A save is on its way as he leaves, and the last one follows it.
    session.begin_save();
    small_step(&mut session);
    session.begin_last_save();
    assert!(!session.all_saved);
    session.finish_saving().expect("saves");
    assert!(session.all_saved, "nothing is left for `close`");
    session.save_schedule().expect("a tick");
    assert!(!session.all_saved, "the world moved on");
    put_lamp(&mut session);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read_origin(&mut again);
    assert!(has_lamp(again.world.chunk(ORIGIN).expect("loaded")));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_generated_loot_outlives_the_session_that_placed_it() {
    let dir = scratch("r572_loot");
    let mut session = open(&dir);
    decorate_origin(&mut session);
    assert!(origin_changed(&session), "its new status is not saved");
    let chest = session.block_entities.get(CHEST).cloned();
    let trap = session.block_entities.get(TRAP).cloned();
    let Some(BlockEntity::Chest(slots)) = &chest else {
      panic!("the chest is not filled: {chest:?}");
    };
    let filled = (0..slots.len()).any(|i| slots.slot(i).is_some());
    assert!(filled, "an igloo chest is never empty (L1372)");
    assert!(matches!(&trap, Some(BlockEntity::Dispenser(_))), "{trap:?}");
    // The world ends while the chunk waits for its neighbours.
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read_origin(&mut again);
    let chunk = again.world.chunk(ORIGIN).expect("loaded");
    assert_eq!(chunk.status, ChunkStatus::Decorated);
    assert_eq!(again.block_entities.get(CHEST), chest.as_ref());
    assert_eq!(again.block_entities.get(TRAP), trap.as_ref());
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_generated_arrows_stay_in_the_dimension_of_their_dispenser() {
    let dir = scratch("r572_arrows");
    let mut session = open(&dir);
    decorate_origin(&mut session);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    assert!(session.pending_arrows.is_empty(), "a fill waits in the Nether");
    assert!(session.block_entities.positions().is_empty());
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens again");
    read_origin(&mut session);
    let trap = session.block_entities.get(TRAP);
    assert!(matches!(trap, Some(BlockEntity::Dispenser(_))), "{trap:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_light_that_still_spreads_is_finished_before_the_last_save() {
    let dir = scratch("r572_light");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    session.world.finish_chunk(ORIGIN);
    session.world.process_light(usize::MAX);
    let lamp = Content::get().blocks.default_state(BlockKind::Glowstone);
    session
      .world
      .set_block(BlockPos::new(8, 64, 8), lamp, SetBlockFlags::DEFAULT)
      .expect("a loaded block takes the lamp");
    // Its light is queued, and no tick runs before the world is closed.
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read_origin(&mut again);
    let near = again.world.block_light(BlockPos::new(10, 64, 8));
    assert_eq!(near, Some(13), "15 less one for each of two steps");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_the_end_of_a_session_saves_the_chunks_that_count_as_unchanged() {
    let dir = scratch("r572_close");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    session.entities.drop_stacks(
      Vec3::new(8.5, 64.0, 8.5),
      vec![stick],
      &mut session.rng,
    );
    session.save_all().expect("saves");
    assert!(!origin_changed(&session));
    // It lies there for 900 ticks, which marks no chunk (R70).
    let id = session.entities.ids()[0];
    session.entities.get_mut(id).expect("the item").age = 900;
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read_origin(&mut again);
    let id = again.entities.ids()[0];
    assert_eq!(again.entities.get(id).expect("the item").age, 900);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_a_chunk_whose_entities_do_not_decode_loads_without_them() {
    let dir = scratch("r572_blob");
    let mut session = open(&dir);
    let mut chunk = Chunk::new(ORIGIN, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Decorated;
    // One entity, of a tag that no build has written.
    let blob = vec![0, 0, 0, 1, 250, 0, 0, 0, 0];
    let capture = ChunkCapture {
      chunk,
      block_entities: Vec::new(),
      ticks: Vec::new(),
      game_time: 0,
      entity_blob: blob.clone(),
    };
    session.save.save_chunks(vec![capture]).expect("saves");
    read_origin(&mut session);
    assert!(session.entities.is_empty());
    let said = |s: &Session| {
      s.chat.iter().any(|line| line.contains("were quarantined to"))
    };
    assert!(said(&session), "{:?}", session.chat);
    let kept = session
      .save
      .dir()
      .join("overworld/region/r.0.0.hcr.corrupt");
    let bytes = std::fs::read(&kept).expect("the quarantine file");
    assert!(bytes.ends_with(&blob), "the bytes are kept");
    // The chunk is written again, so the next session reads it whole.
    assert!(origin_changed(&session));
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read_origin(&mut again);
    assert!(!said(&again), "{:?}", again.chat);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_a_world_left_during_a_trip_opens_at_the_portal_again() {
    let dir = scratch("r572_trip");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    let cell = BlockPos::new(0, 64, 0);
    let portal =
      Content::get().blocks.default_state(BlockKind::EndPortal);
    session
      .world
      .set_block(cell, portal, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let feet = Vec3::new(0.5, 64.0, 0.5);
    stand(&mut session, feet);
    session.tick_portal().expect("the trip starts");
    assert!(session.arriving(), "the End loads");
    assert_eq!(session.dimension(), DimensionId::End);
    assert_ne!(session.player.body.pos, feet, "he waits at the target");
    // A save comes in the wait, and then he leaves the world.
    session.save_all().expect("a save in the wait");
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Overworld);
    assert_eq!(again.player.body.pos, feet, "he stands in the portal");
    // The portal is there, and the trip starts over.
    read_origin(&mut again);
    again.tick_portal().expect("the trip starts");
    assert_eq!(again.dimension(), DimensionId::End);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_a_trip_that_loses_its_anchor_is_not_saved_on_its_way() {
    // R539: the way out of the End leads to an anchor of the Nether. It is
    // gone, so the trip goes on to the world spawn, over a second change
    // of dimension.
    let dir = scratch("r572_anchor");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let exit = Vec3::new(0.5, 70.0, 0.5);
    stand(&mut session, exit);
    let anchor = BlockPos::new(8, 100, 8);
    session.player.respawn = Some(RespawnPoint::anchor(anchor, 0.0));
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let heights = DimensionId::Nether.dimension_type().heights;
    session.world.insert_chunk(Chunk::new(ORIGIN, heights));
    stand(&mut session, Vec3::new(8.5, 100.0, 8.5));
    let arrival = Arrival {
      target: anchor,
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Spawn,
    };
    session.land_at_exit(arrival).expect("the trip goes on");
    assert!(session.arriving(), "the Overworld loads");
    assert_eq!(session.dimension(), DimensionId::Overworld);
    assert_eq!(session.player.respawn, None);
    session.close().expect("closes");
    let again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::End);
    assert_eq!(again.player.body.pos, exit, "he stands in the exit");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_an_autosave_that_the_disk_refuses_is_tried_again() {
    let dir = scratch("r572_autosave");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    session.mark_all_changed();
    let in_the_way = block_writes(&session);
    session.autosave_in = 1;
    session.save_schedule().expect("play goes on");
    session.finish_saving().expect("play goes on");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert_eq!(session.autosave_in, SAVE_RETRY_TICKS);
    assert!(origin_changed(&session), "it still waits to be saved");
    // There is room again, and the next try writes the chunk.
    std::fs::remove_file(&in_the_way).expect("the file goes");
    for _ in 0..SAVE_RETRY_TICKS {
      session.save_schedule().expect("saves");
    }
    session.finish_saving().expect("saves");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert_eq!(session.autosave_in, autosave_interval());
    assert!(!origin_changed(&session), "it is saved");
    // An error that is not the disk's still ends the session (R50).
    let fatal = session.goes_on_without(GameError::NoSession);
    assert!(matches!(fatal, Err(GameError::NoSession)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_unloaded_chunks_wait_while_the_disk_refuses_them() {
    let dir = scratch("r572_queue");
    let mut session = open(&dir);
    let batch = i32::try_from(UNLOAD_WRITE_BATCH).expect("a small batch");
    for x in 0..batch {
      load_empty(&mut session, ChunkPos::new(x, 0));
    }
    let all = session.world.chunk_positions();
    let captures = session.capture_unloads(all);
    session.save.queue_unloaded(captures);
    let in_the_way = block_writes(&session);
    session.save_schedule().expect("play goes on");
    session.finish_saving().expect("play goes on");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert_eq!(session.save.queued_len(), UNLOAD_WRITE_BATCH, "all wait");
    // It is not tried on every tick.
    std::fs::remove_file(&in_the_way).expect("the file goes");
    for _ in 1..SAVE_RETRY_TICKS {
      session.save_schedule().expect("play goes on");
    }
    assert_eq!(session.save.queued_len(), UNLOAD_WRITE_BATCH, "too early");
    session.save_schedule().expect("writes");
    session.finish_saving().expect("writes");
    assert_eq!(session.save.queued_len(), 0, "the batch is written");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// A session whose chunk at `ORIGIN` lies bare in the files, just as it is
  /// loaded.
  fn with_saved_origin(dir: &Path) -> Session {
    let mut session = open(dir);
    load_empty(&mut session, ORIGIN);
    session.mark_all_changed();
    session.save_all().expect("saves");
    assert!(!origin_changed(&session));
    session
  }

  /// Takes him to the Nether and returns how many chunks that wrote.
  fn written_by_a_trip(session: &mut Session) -> u64 {
    session.perf.take_interval();
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    // R653: the trip does not wait for the files.
    session.finish_saving().expect("writes");
    session.perf.take_interval().counter(Counter::ChunksSaved)
  }

  /// Takes him back from the Nether and reads the chunk at `ORIGIN`.
  fn back_home(session: &mut Session) {
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens again");
    read_origin(session);
  }

  /// Drops a stick in the middle of the chunk at `ORIGIN`.
  fn drop_stick(session: &mut Session) {
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    session.entities.drop_stacks(
      Vec3::new(8.5, 64.0, 8.5),
      vec![stick],
      &mut session.rng,
    );
  }

  #[test]
  fn r618_land_that_did_not_change_is_not_written_at_a_trip() {
    let dir = scratch("r618_same_land");
    let mut session = with_saved_origin(&dir);
    assert_eq!(written_by_a_trip(&mut session), 0, "the files have it");
    back_home(&mut session);
    assert!(!origin_changed(&session));
    // It came from its file now, and goes again as it came.
    assert_eq!(written_by_a_trip(&mut session), 0);
    back_home(&mut session);
    put_lamp(&mut session);
    assert_eq!(written_by_a_trip(&mut session), 1);
    back_home(&mut session);
    assert!(has_lamp(session.world.chunk(ORIGIN).expect("loaded")));
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read_origin(&mut again);
    assert!(has_lamp(again.world.chunk(ORIGIN).expect("loaded")));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_every_change_of_a_chunk_is_written_when_it_goes() {
    let changes: [(&str, bool, fn(&mut Session)); 6] = [
      ("nothing", false, |_| {}),
      ("the mark alone", true, |s| s.mark_changed(ORIGIN)),
      ("the number alone", true, |s| {
        put_lamp(s);
        s.world.chunk_mut(ORIGIN).expect("loaded").dirty = false;
      }),
      ("a store", true, |s| {
        let store = BlockEntity::empty_for(BlockKind::Dispenser)
          .expect("a dispenser keeps a store");
        s.block_entities.insert(CHEST, store);
      }),
      ("a tick", true, |s| {
        let block = Content::get().blocks.id(BlockKind::Glowstone);
        let due = s.world.game_time + 50;
        s.world.restore_scheduled(vec![ScheduledTick {
          pos: CHEST,
          block,
          due,
        }]);
      }),
      ("an item", true, drop_stick),
    ];
    for (n, (what, written, alter)) in changes.into_iter().enumerate() {
      let dir = scratch(&format!("r618_change_{n}"));
      let mut session = with_saved_origin(&dir);
      alter(&mut session);
      let capture = session.unload_chunk(ORIGIN);
      assert_eq!(capture.is_some(), written, "{what}");
      assert!(session.world.chunk(ORIGIN).is_none(), "{what}: it is gone");
      assert_eq!(session.take_unloaded(), [ORIGIN], "{what}");
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r618_land_that_a_creature_has_left_is_written_without_it() {
    let dir = scratch("r618_left_behind");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    drop_stick(&mut session);
    session.save_all().expect("saves");
    // The file has the stick. It goes, and no mark says so yet.
    let id = session.entities.ids()[0];
    assert!(session.entities.remove(id).is_some());
    assert!(!origin_changed(&session));
    assert_eq!(written_by_a_trip(&mut session), 1);
    back_home(&mut session);
    assert!(session.entities.is_empty(), "it is there twice");
    // One that comes and goes between two saves leaves no trace.
    drop_stick(&mut session);
    let id = session.entities.ids()[0];
    assert!(session.entities.remove(id).is_some());
    assert_eq!(written_by_a_trip(&mut session), 0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r653_a_trip_goes_on_while_the_land_behind_him_is_written() {
    let dir = scratch("r653_behind");
    let mut session = open(&dir);
    load_row(&mut session, LONG_ROW);
    put_lamp(&mut session);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let run = session.saving.as_ref().expect("the save is under way");
    assert!(run.is_closed(), "the level and the player are with it");
    // Its land is not taken for that of the Nether.
    let there = session.save.load_chunk(ORIGIN, 0).expect("loads");
    assert!(matches!(there, ChunkLoad::Missing), "{there:?}");
    session.finish_saving().expect("writes");
    assert_eq!(session.save.queued_len(), 0);
    back_home(&mut session);
    let chunk = session.world.chunk(ORIGIN).expect("loaded");
    assert!(has_lamp(chunk), "it went with the trip");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r653_he_who_comes_right_back_finds_his_land() {
    let dir = scratch("r653_right_back");
    let mut session = open(&dir);
    load_row(&mut session, LONG_ROW);
    put_lamp(&mut session);
    for to in [DimensionId::Nether, DimensionId::Overworld] {
      session.switch_dimension(to).expect("it opens");
    }
    read_origin(&mut session);
    let chunk = session.world.chunk(ORIGIN).expect("loaded");
    assert!(has_lamp(chunk));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_land_of_a_refused_save_is_written_when_it_goes() {
    let dir = scratch("r618_refused");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    session.mark_all_changed();
    let in_the_way = block_writes(&session);
    session.begin_save();
    session.finish_saving().expect("play goes on");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    // As if a worker had it when the save was refused: its mark is owed to
    // it, and no save has given it yet.
    let chunk = session.world.chunk_mut(ORIGIN).expect("loaded");
    chunk.dirty = false;
    std::fs::remove_file(&in_the_way).expect("the file goes");
    assert_eq!(written_by_a_trip(&mut session), 1);
    back_home(&mut session);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_a_save_that_is_refused_as_he_sets_out_loses_no_chunk() {
    let dir = scratch("r618_sets_out");
    let mut session = open(&dir);
    load_row(&mut session, LONG_ROW);
    put_lamp(&mut session);
    let in_the_way = block_writes(&session);
    copy_long_row(&mut session);
    // R704: the refusal ends neither the trip nor the game.
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the trip goes on");
    session.finish_saving().expect("and so does play");
    assert_eq!(failures(&session), 2, "{:?}", session.chat);
    assert_eq!(session.save.queued_len(), LONG_ROW, "all of them wait");
    assert!(session.save.owes_parting(), "with the level and the player");
    std::fs::remove_file(&in_the_way).expect("the file goes");
    session.save_all().expect("saves");
    assert_eq!(session.save.queued_len(), 0);
    assert!(!session.save.owes_parting());
    back_home(&mut session);
    assert!(has_lamp(session.world.chunk(ORIGIN).expect("loaded")));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r704_a_session_that_ends_in_a_refused_trip_opens_at_its_beginning() {
    let dir = scratch("r704_ends");
    let mut session = open(&dir);
    load_empty(&mut session, ORIGIN);
    session.mark_all_changed();
    session.save_all().expect("saves");
    // Since that save he has taken a stick out of a dispenser.
    let store = BlockEntity::empty_for(BlockKind::Dispenser)
      .expect("a dispenser keeps a store");
    session.block_entities.insert(CHEST, store.clone());
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    *session.player.inventory.slot_mut(3) = Some(stick.clone());
    let feet = Vec3::new(5.5, 64.0, 5.5);
    stand(&mut session, feet);
    let in_the_way = session.save.dir().join("level.dat.tmp");
    std::fs::create_dir(&in_the_way).expect("the folder is made");
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the trip goes on");
    session.arrival = Some(Arrival {
      target: BlockPos::new(1, 64, 1),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::NetherPortal,
    });
    session.finish_saving().expect("play goes on");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    // In the wait nothing else is saved, whatever is asked for.
    session.save_all().expect("it says nothing");
    assert!(session.save.owes_parting());
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    session.close().expect("there is room again");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Overworld);
    assert_eq!(again.player.body.pos, feet, "he stands before the portal");
    assert_eq!(again.player.inventory.slot(3), Some(&stick));
    read_origin(&mut again);
    let kept = again.block_entities.get(CHEST);
    assert_eq!(kept, Some(&store), "it is of the same moment");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// A session with six chunks that differ in all that a chunk can hold, the
  /// first two of them just as the files have them.
  fn mixed_land(dir: &Path) -> Session {
    let mut session = open(dir);
    load_row(&mut session, 6);
    session.save_all().expect("saves");
    session.mark_changed(ChunkPos::new(2, 0));
    let block = Content::get().blocks.id(BlockKind::Glowstone);
    let due = session.world.game_time + 50;
    let ticks = [50, 51, 55].map(|x| ScheduledTick {
      pos: BlockPos::new(x, 64, 1),
      block,
      due,
    });
    session.world.restore_scheduled(ticks.to_vec());
    let store = BlockEntity::empty_for(BlockKind::Dispenser)
      .expect("a dispenser keeps a store");
    let at = BlockPos::new(4 * 16 + 1, 64, 1);
    session.block_entities.insert(at, store);
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    let feet = Vec3::new(5.0 * 16.0 + 2.5, 64.0, 2.5);
    session.entities.drop_stacks(feet, vec![stick], &mut session.rng);
    session
  }

  #[test]
  fn r720_all_land_leaves_at_once_as_it_would_chunk_by_chunk() {
    let row: Vec<ChunkPos> = (0..6).map(|x| ChunkPos::new(x, 0)).collect();
    let (one, all) = (scratch("r720_one"), scratch("r720_all"));
    let mut slow = mixed_land(&one);
    for &pos in &row {
      let capture = slow.unload_chunk(pos);
      slow.save.queue_unloaded(capture.into_iter().collect());
    }
    let mut fast = mixed_land(&all);
    let as_saved = fast.unload_land();
    let same: Vec<ChunkPos> = as_saved.iter().map(|c| c.pos()).collect();
    assert_eq!(same, row[..2], "the files have these two");
    assert!(fast.world.chunk_positions().is_empty());
    assert_eq!(fast.save.queued_len(), slow.save.queued_len());
    assert_eq!(fast.take_unloaded(), slow.take_unloaded());
    for &pos in &row {
      let of = |session: &mut Session| {
        session.save.load_chunk(pos, 7).expect("it is there")
      };
      assert_eq!(of(&mut fast), of(&mut slow), "{pos:?}");
    }
    for (session, dir) in [(slow, one), (fast, all)] {
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r618_no_chunk_is_left_out_while_a_save_is_under_way() {
    let dir = scratch("r618_under_way");
    let mut session = open(&dir);
    let last = load_row(&mut session, LONG_ROW);
    copy_long_row(&mut session);
    let capture = session.unload_chunk(ORIGIN);
    assert!(capture.is_some(), "the save may still be refused");
    session.save.queue_unloaded(capture.into_iter().collect());
    session.finish_saving().expect("saves");
    assert!(session.unload_chunk(last).is_none(), "now its file has it");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_land_whose_file_was_set_aside_is_written_again() {
    let dir = scratch("r618_set_aside");
    let mut session = with_saved_origin(&dir);
    let region = session.save.dir().join("overworld/region/r.0.0.hcr");
    std::fs::write(&region, b"damaged").expect("the damage is written");
    // Another chunk of the same file is asked for.
    session
      .fill_missing(ChunkPos::new(1, 0), 0, &mut ChunkBudget::unlimited())
      .expect("a damaged file is set aside");
    let told = |line: &String| line.contains("was damaged");
    assert!(session.chat.iter().any(told), "{:?}", session.chat);
    let capture = session.unload_chunk(ORIGIN);
    assert!(capture.is_some(), "no file has it any more");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_far_land_that_did_not_change_leaves_without_a_capture() {
    let dir = scratch("r618_far_land");
    let mut session = open(&dir);
    for x in 100..120 {
      load_empty(&mut session, ChunkPos::new(x, 0));
    }
    session.mark_all_changed();
    session.save_all().expect("saves");
    for x in [100, 104] {
      session.mark_changed(ChunkPos::new(x, 0));
    }
    // A spent budget unloads an eighth of those that wait, whether they are
    // written or not: 3 of 20, 3 of 17 and 2 of 14, the nearest first.
    let mut gone = Vec::new();
    for _ in 0..3 {
      let mut spent = ChunkBudget::timed(Duration::ZERO);
      session.unload_far(ORIGIN, 3, &mut spent);
      gone.push(session.take_unloaded().len());
    }
    assert_eq!(gone, [3, 3, 2]);
    assert_eq!(session.world.chunk_positions().len(), 12);
    assert_eq!(session.save.queued_len(), 2, "the two that changed");
    session.unload_far(ORIGIN, 3, &mut ChunkBudget::unlimited());
    assert!(session.world.chunk_positions().is_empty());
    assert_eq!(session.save.queued_len(), 2);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r640_land_of_the_lower_end_comes_in_with_the_layers_it_lacks() {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let far = ChunkPos::new(0, 30);
    let at = |y: i32| far.block(5, y, 6);
    let read = |session: &mut Session| {
      session
        .fill_missing(far, 0, &mut ChunkBudget::unlimited())
        .expect("the read goes through");
    };
    let dir = scratch("r640_lower_end");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    // As a build has written it whose End was 256 layers high.
    let mut low = Chunk::new(far, DimensionHeights::AETHER);
    low.set_raw(5, 255, 6, stone, c);
    low.status = ChunkStatus::Full;
    let capture = ChunkCapture {
      chunk: low,
      block_entities: Vec::new(),
      ticks: Vec::new(),
      game_time: 0,
      entity_blob: session.entities.encode_ids(&[]),
    };
    session.save.save_chunks(vec![capture]).expect("saves");
    read(&mut session);
    assert_eq!(session.world.block(at(255)), Some(stone));
    assert_eq!(session.world.sky_light(at(300)), Some(15), "open sky");
    // It does not count as changed, and leaves as it came.
    assert!(session.dirty_chunks().is_empty());
    assert!(session.unload_chunk(far).is_none(), "its file has it");
    // The highest layer of today takes a block, and keeps it in the file.
    read(&mut session);
    session
      .world
      .set_block(at(319), stone, SetBlockFlags::DEFAULT)
      .expect("the End is 320 layers high");
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::End);
    read(&mut again);
    for (y, there) in [(319, true), (318, false), (255, true)] {
      let block = again.world.block(at(y)).expect("it is loaded");
      assert_eq!(block == stone, there, "layer {y}");
    }
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r640_no_chunk_of_the_yard_is_ever_saved() {
    let dir = scratch("r640_yard");
    let mut session = open(&dir);
    let yard = ChunkPos::new(YARD_FROM_CHUNK, 3);
    let beside = ChunkPos::new(YARD_FROM_CHUNK - 1, 3);
    let look = |session: &mut Session, saved: bool| {
      let heights = session.world.dimension.heights;
      for pos in [yard, beside] {
        session.world.insert_chunk(Chunk::new(pos, heights));
        session.mark_changed(pos);
      }
      let changed = session.dirty_chunks();
      assert!(changed.contains(&beside));
      assert_eq!(changed.contains(&yard), saved);
      assert_eq!(session.unload_chunk(yard).is_some(), saved);
      assert!(session.unload_chunk(beside).is_some());
      assert!(session.world.chunk_positions().is_empty(), "both are gone");
    };
    // In the Overworld the same chunk is land like any other.
    look(&mut session, true);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    look(&mut session, false);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
