//! What a session must not lose between a change and the file that keeps
//! it (R572): the loot of a decorated chunk, a chunk that counts as
//! unchanged when the session ends, a chunk whose entities do not decode,
//! and a save that the disk refuses.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;
use haiku_save::SaveError;
use haiku_world::ChunkRegion;

use super::{Session, SAVE_RETRY_TICKS};
use crate::game_error::GameError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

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
  fn mark_changed(&mut self, pos: ChunkPos) {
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

  /// Saves the world as `save_all` does, for a save that is not the last
  /// one. When the disk refuses it, play goes on and an autosave tries
  /// again after `SAVE_RETRY_TICKS` (Spec 11.5.3, L5273).
  ///
  /// Nothing is lost by the failure: a chunk stays marked as changed, and
  /// a record stays in the unload queue, until it is written.
  ///
  /// # Errors
  ///
  /// As `goes_on_without`.
  ///
  /// # Panics
  ///
  /// As `save_all`.
  pub(crate) fn save_or_wait(&mut self) -> Result<(), GameError> {
    let Err(error) = self.save_all() else {
      return Ok(());
    };
    self.goes_on_without(error)?;
    self.autosave_in = SAVE_RETRY_TICKS;
    Ok(())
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
  use std::path::PathBuf;

  use haiku_content::{BlockKind, Content, ItemKind};
  use haiku_core::{Axis, BlockPos, DimensionHeights, DimensionId, Vec3};
  use haiku_items::{BlockEntity, ItemStack};
  use haiku_player::RespawnPoint;
  use haiku_save::ChunkRecord;
  use haiku_world::{ArrowFill, ChestLoot, Chunk, ChunkStatus, SetBlockFlags};

  use super::*;
  use crate::arrival::{Arrival, Landing};
  use crate::chunk_budget::ChunkBudget;
  use crate::session::stronghold_fixture::{open, reopen, scratch, stand};
  use crate::session::{autosave_interval, UNLOAD_WRITE_BATCH};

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
    let record = ChunkRecord::capture(
      &chunk,
      &[],
      &[],
      0,
      blob.clone(),
      Content::get(),
    );
    session.save.save_chunks(vec![record]).expect("saves");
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
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert_eq!(session.autosave_in, SAVE_RETRY_TICKS);
    assert!(origin_changed(&session), "it still waits to be saved");
    // There is room again, and the next try writes the chunk.
    std::fs::remove_file(&in_the_way).expect("the file goes");
    for _ in 0..SAVE_RETRY_TICKS {
      session.save_schedule().expect("saves");
    }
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
    let records = session.capture_unloads(all);
    session.save.queue_unloaded(records);
    let in_the_way = block_writes(&session);
    session.save_schedule().expect("play goes on");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    assert_eq!(session.save.queued_len(), UNLOAD_WRITE_BATCH, "all wait");
    // It is not tried on every tick.
    std::fs::remove_file(&in_the_way).expect("the file goes");
    for _ in 1..SAVE_RETRY_TICKS {
      session.save_schedule().expect("play goes on");
    }
    assert_eq!(session.save.queued_len(), UNLOAD_WRITE_BATCH, "too early");
    session.save_schedule().expect("writes");
    assert_eq!(session.save.queued_len(), 0, "the batch is written");
    assert_eq!(failures(&session), 1, "{:?}", session.chat);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
