//! WorldSave: one open world folder (Spec 11.5.1, 11.5.2, 11.5.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use haiku_content::{Content, ContentCodec, DecodeContext};
use haiku_core::{BinReader, BinWriter, ChunkPos, Codec, DimensionId};
use haiku_player::Player;

use crate::atomic_write::make_dir;
use crate::chunk_capture::ChunkCapture;
use crate::chunk_load::ChunkLoad;
use crate::chunk_read::ChunkRead;
use crate::chunk_record::ChunkRecord;
use crate::file_header::{
  open_payload, FileHeader, MAGIC_LEVEL, MAGIC_PLAYER,
};
use crate::level_data::LevelData;
use crate::parting::Parting;
use crate::region_file::{quarantine_beside, RegionFile};
use crate::region_folder::RegionFolder;
use crate::region_pos::RegionPos;
use crate::save_error::SaveError;
use crate::save_job::SaveJob;
use crate::save_layout::{SaveLayout, LEVEL_FILE, LEVEL_OLD_FILE};
use crate::save_reply::SaveReply;
use crate::save_thread::SaveThread;
use crate::save_worker::{SaveWorker, PLAYER_DIR, PLAYER_FILE};
use crate::session_lock::SessionLock;
use crate::stored_chunk::StoredChunk;
use crate::version_check::VersionCheck;
use crate::waiting_chunk::WaitingChunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks known to be written from which on a thread gives back what
/// they held (R720; `let_go`). APPROX, our own tunable: 256 of them take the
/// main thread some 2 ms, and that is about as long as a thread is worth.
const MANY_WRITTEN: usize = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One open world folder, holding its session lock (Spec 11.5.1).
///
/// A thread of its own encodes and writes everything (R585). The methods
/// that hand it work return at once; `poll` takes in what it has answered
/// and `wait_until` waits for it. Only this thread writes the level, the
/// player, and the region files, in the order in which the work came.
///
/// Chunks that left the simulation wait here until they are known to be
/// on disk. A waiting position is served from its capture and never read
/// from disk (R47). Each of them belongs to the dimension that it was in,
/// so those of one may still wait when the player is in another (R653).
/// Damaged files are set aside or quarantined, and each event is reported
/// through `take_notices` (Spec 11.5.6, R50, R54).
#[derive(Debug)]
pub struct WorldSave {
  dir: PathBuf,
  content: &'static Content,
  // The save thread. It is declared before the lock and so dropped before
  // it: the lock is free only when nothing writes any more (R585).
  thread: SaveThread,
  // Holds the session lock until the world is dropped or closed.
  lock: SessionLock,
  // The unloaded chunks that are not known to be written, by the dimension
  // that they were in and their position (R653).
  waiting: HashMap<(DimensionId, ChunkPos), WaitingChunk>,
  // The level and the player that go with the land that he has left, until
  // the files have all three (R704).
  parting: Option<Parting>,
  // The place in the queue of the next chunk that comes to wait.
  next_order: u64,
  // Whether copies were handed over that no `write_world` followed yet.
  copying: bool,
  // The chunk records written since the last `take_written`.
  written: usize,
  notices: Vec<String>,
  // The dimension whose chunks are read and written (R249).
  dimension: DimensionId,
  // Whether the player's file holds the tail of the dream, so that the
  // next one leaves it in the `_old` copy too (R618; `send_player`).
  has_tail: bool,
  // The same of the tail of the Super Ender Pearl. It has a mark of its own,
  // since the tail of the dream may be there long before it (R694).
  has_pearl: bool,
  // Whether the level's file holds the story of the dragon, so that the
  // next one leaves it in the `_old` copy too (R640; `send_level`).
  has_story: bool,
  // Shared with the save thread, see `RegionFolder`.
  gate: Arc<Mutex<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WorldSave {
  /// Creates the world folder `folder` under `l` and saves `level` in it.
  ///
  /// This build is recorded in the saved version history.
  ///
  /// # Errors
  ///
  /// `AlreadyExists` when the folder exists, `WorldLocked` when another
  /// session holds it, and `Io` when a file cannot be written.
  pub fn create(
    l: &SaveLayout,
    folder: &str,
    level: &LevelData,
    c: &'static Content,
  ) -> Result<WorldSave, SaveError> {
    let dir = l.world_dir(folder);
    if dir.exists() {
      return Err(SaveError::AlreadyExists(dir));
    }
    make_dir(&dir.join(PLAYER_DIR))?;
    let lock = SessionLock::acquire(&dir)?;
    let mut world = WorldSave::start(dir, c, lock, Vec::new());
    world.regions().make()?;
    world.save_level(level)?;
    Ok(world)
  }

  /// Opens the world folder `folder` under `l`.
  ///
  /// A damaged `level.dat` is replaced by its `_old` copy when that one
  /// validates, with a notice. This build is appended to the returned
  /// version history; the file is rewritten by the next `save_level`.
  ///
  /// # Errors
  ///
  /// `NotFound` when the folder is missing, `WorldLocked` when another
  /// session holds it, `Incompatible` when the last version that opened
  /// it is another series, `Corrupt` when the level has no version
  /// history row or no valid copy exists, `Codec` when the only valid
  /// copy does not decode, and `Io` for other failures.
  pub fn open(
    l: &SaveLayout,
    folder: &str,
    c: &'static Content,
  ) -> Result<(WorldSave, LevelData, VersionCheck), SaveError> {
    let dir = l.world_dir(folder);
    if !dir.is_dir() {
      return Err(SaveError::NotFound(dir));
    }
    let lock = SessionLock::acquire(&dir)?;
    let mut notices = Vec::new();
    let level_path = dir.join(LEVEL_FILE);
    let (mut level, data_version) = load_with_fallback(
      &level_path,
      &dir.join(LEVEL_OLD_FILE),
      MAGIC_LEVEL,
      &mut notices,
      decode_payload::<LevelData>,
    )?;
    let Some(last) = level.version_history.last() else {
      return Err(corrupt(&level_path, "no version history row"));
    };
    let check = VersionCheck::judge(data_version, &last.series);
    if let VersionCheck::Incompatible { series } = check {
      return Err(SaveError::Incompatible {
        path: level_path,
        series,
      });
    }
    level.record_build();
    let mut world = WorldSave::start(dir, c, lock, notices);
    world.has_story = !level.dragon.is_untouched();
    Ok((world, level, check))
  }

  /// The open world in `dir`, whose lock is held, with its save thread
  /// running and nothing waiting.
  fn start(
    dir: PathBuf,
    content: &'static Content,
    lock: SessionLock,
    notices: Vec<String>,
  ) -> WorldSave {
    let gate = Arc::new(Mutex::new(()));
    let worker = SaveWorker::new(dir.clone(), content, Arc::clone(&gate));
    WorldSave {
      dir,
      content,
      thread: SaveThread::start(worker),
      lock,
      waiting: HashMap::new(),
      parting: None,
      next_order: 0,
      copying: false,
      written: 0,
      notices,
      dimension: DimensionId::Overworld,
      has_tail: false,
      has_pearl: false,
      has_story: false,
      gate,
    }
  }

  /// The world folder.
  pub fn dir(&self) -> &Path {
    &self.dir
  }

  /// The dimension whose chunks this save reads and writes (R249).
  pub fn dimension(&self) -> DimensionId {
    self.dimension
  }

  /// Makes chunk reads and writes go to `dimension`'s folder (R249). The
  /// chunks that are queued stay with the dimension that they were in, and
  /// are written into its files (R653).
  ///
  /// # Panics
  ///
  /// When the copies of a save are out: the save thread holds them without
  /// their dimension, so the caller ends the save first.
  pub fn set_dimension(&mut self, dimension: DimensionId) {
    assert!(!self.copying, "the copies of a save would change dimension");
    self.dimension = dimension;
  }

  /// Writes the level settings, keeping the previous copy as `_old`, and
  /// waits until they are written.
  ///
  /// # Errors
  ///
  /// As `wait_until`.
  ///
  /// # Panics
  ///
  /// As `poll`.
  pub fn save_level(&mut self, level: &LevelData) -> Result<(), SaveError> {
    self.send_level(level);
    self.wait_until(0)
  }

  /// Writes the player record, keeping the previous copy as `_old`, and
  /// waits until it is written.
  ///
  /// # Errors
  ///
  /// As `wait_until`.
  ///
  /// # Panics
  ///
  /// As `poll`.
  pub fn save_player(&mut self, p: &Player) -> Result<(), SaveError> {
    self.send_player(p);
    self.wait_until(0)
  }

  /// Hands the level settings to the save thread and does not wait for it.
  /// Whatever is handed over after this is written after it.
  ///
  /// This build is recorded in the version history first, so a level
  /// written here always opens again (Spec 11.1, 11.9, architecture
  /// section 7).
  ///
  /// The first one that has the story of the dragon goes twice, so that the
  /// `_old` copy has it as well (docs/dragon_design.md, 11.5; R640). An
  /// older build refuses such a level. With a copy that it can read beside
  /// it, it would quietly play on without the dragon, and she would live
  /// again here afterwards. So it refuses the world instead.
  ///
  /// # Panics
  ///
  /// As `poll`.
  pub fn send_level(&mut self, level: &LevelData) {
    let payload = level_payload(level);
    let has_story = !level.dragon.is_untouched();
    if has_story && !self.has_story {
      self.thread.send(SaveJob::Level(payload.clone()));
    }
    self.has_story = has_story;
    self.thread.send(SaveJob::Level(payload));
  }

  /// Hands the player record to the save thread and returns the number of
  /// that job.
  ///
  /// The first one that has the tail of the dream goes twice, so that the
  /// `_old` copy has it as well (docs/aether_design.md, 9.1; R618). An older
  /// build refuses such a record. With a copy that it can read beside it, it
  /// would open the new level and the new chunks with the bag of the save
  /// before, and what he carries would be there twice or gone. So it
  /// refuses the world instead. It is the same with the first record that
  /// has the tail of the Super Ender Pearl, which a build that knows the
  /// dream does not know (R694).
  fn send_player(&mut self, p: &Player) -> u64 {
    let payload = self.player_payload(p);
    let has_tail = p.has_dream_tail();
    let has_pearl = p.has_super_pearl();
    if (has_tail && !self.has_tail) || (has_pearl && !self.has_pearl) {
      self.thread.send(SaveJob::Player(payload.clone()));
    }
    self.has_tail = has_tail;
    self.has_pearl = has_pearl;
    self.thread.send(SaveJob::Player(payload))
  }

  /// The payload of the file of the player `p`.
  fn player_payload(&self, p: &Player) -> Vec<u8> {
    let mut w = BinWriter::new();
    ContentCodec::encode(p, &mut w, self.content);
    w.into_bytes()
  }

  /// Reads the player record, or `None` on a first join.
  ///
  /// The second element names the blocks and items that matched no
  /// content and were skipped (Spec 11.9, R13).
  ///
  /// # Errors
  ///
  /// `Corrupt` or `Codec` when no valid copy of the record exists, and
  /// `Io` for other failures.
  pub fn load_player(
    &mut self,
  ) -> Result<Option<(Player, Vec<String>)>, SaveError> {
    let current = self.dir.join(PLAYER_DIR).join(PLAYER_FILE);
    let old = old_copy(&current);
    let present = current
      .try_exists()
      .map_err(|s| SaveError::io(&current, s))?
      || old.try_exists().map_err(|s| SaveError::io(&old, s))?;
    if !present {
      return Ok(None);
    }
    let content = self.content;
    let (loaded, _) = load_with_fallback(
      &current,
      &old,
      MAGIC_PLAYER,
      &mut self.notices,
      move |payload, path| decode_player(payload, path, content),
    )?;
    self.has_tail = loaded.0.has_dream_tail();
    self.has_pearl = loaded.0.has_super_pearl();
    Ok(Some(loaded))
  }

  /// Writes `captures`, and every queued record, and waits until they are
  /// written.
  ///
  /// A capture replaces a queued one at the same position.
  ///
  /// # Errors
  ///
  /// As `wait_until`. All of them are queued then.
  ///
  /// # Panics
  ///
  /// As `write_queued` and `poll`.
  pub fn save_chunks(
    &mut self,
    captures: Vec<ChunkCapture>,
  ) -> Result<(), SaveError> {
    self.queue_unloaded(captures);
    self.write_queued(usize::MAX);
    self.wait_until(0)
  }

  /// Queues the chunks that left the simulation of the dimension whose
  /// chunks are read and written (R47).
  ///
  /// A capture for a position already queued there replaces it.
  pub fn queue_unloaded(&mut self, captures: Vec<ChunkCapture>) {
    for capture in captures {
      let waiting = WaitingChunk {
        order: self.next_order,
        job: None,
        capture: Arc::new(capture),
      };
      self.next_order += 1;
      let place = (self.dimension, waiting.capture.pos());
      self.waiting.insert(place, waiting);
    }
  }

  /// The number of unloaded chunks that are not known to be written.
  pub fn queued_len(&self) -> usize {
    self.waiting.len()
  }

  /// The number of queued chunks that no write has taken yet.
  pub fn unsent_len(&self) -> usize {
    self.waiting.values().filter(|w| w.job.is_none()).count()
  }

  /// Hands up to `max` queued chunks to the save thread, the oldest first
  /// (R585). They stay queued until `poll` or `wait_until` has taken in
  /// that they are written.
  ///
  /// # Panics
  ///
  /// When the copies of a save are out: the thread holds them until
  /// `write_world`, which takes the queued chunks along. Written before
  /// that, a queued chunk would be overwritten by its older copy. Also
  /// with the message of the save thread, when it panicked.
  ///
  /// While the files lack the level and the player of the land that he has
  /// left, since the disk refused them, all that is queued goes with these
  /// two (R704).
  pub fn write_queued(&mut self, max: usize) {
    assert!(
      !self.copying,
      "queued chunks would be written among the copies of a save"
    );
    if !self.owes_parting() {
      self.hand_over(max);
      return;
    }
    self.lead();
    self.hand_over(usize::MAX);
    let job = self.send_parting();
    self.note_parting(job);
  }

  /// Hands the copy of a loaded chunk to the save thread, which encodes it
  /// and holds the record until `write_world` (R585). A later copy of the
  /// same chunk takes its place.
  ///
  /// # Panics
  ///
  /// With the message of the save thread, when it panicked.
  pub fn copy_chunk(&mut self, capture: ChunkCapture) {
    self.thread.send(SaveJob::Chunk(Arc::new(capture)));
    self.copying = true;
  }

  /// Hands over the end of a save (R585): every queued chunk, the word to
  /// write them and the copies made since the last save, then the level
  /// and the player. When one of these is refused, nothing after it is
  /// written.
  ///
  /// Two things go before the chunks. One is a level with the first of the
  /// story of the dragon, since the land of the End is higher than an older
  /// build knows (`send_level`; R640). The other are the level and the
  /// player of the land that he has left, when they have to be first and the
  /// disk has refused them (`lead_with`; R704).
  ///
  /// # Panics
  ///
  /// With the message of the save thread, when it panicked.
  pub fn write_world(&mut self, level: &LevelData, player: &Player) {
    if !self.has_story && !level.dragon.is_untouched() {
      self.send_level(level);
    }
    self.lead();
    self.hand_over(usize::MAX);
    self.send_level(level);
    let job = self.send_player(player);
    self.note_parting(job);
  }

  /// Notes that something has just gone out of the land that he is about to
  /// leave into his bag, with the level and the player after that (R704).
  /// `write_parting` follows, and writes these two before the land. So does
  /// every later write, until all of it is on the disk.
  pub fn lead_with(&mut self, level: &LevelData, player: &Player) {
    self.parting = Some(Parting {
      level: level_payload(level),
      player: self.player_payload(player),
      first: true,
      job: None,
    });
  }

  /// Hands over the land that he has just left, all of which is queued, and
  /// then the level and the player as they are in this moment (R653). When
  /// the disk refuses, that land waits, and these two wait with it (R704):
  /// it is not written without them, however the session ends.
  ///
  /// # Panics
  ///
  /// With the message of the save thread, when it panicked.
  pub fn write_parting(&mut self, level: &LevelData, player: &Player) {
    let first = self.lead();
    self.hand_over(usize::MAX);
    self.send_level(level);
    let job = self.send_player(player);
    self.parting = Some(Parting {
      level: level_payload(level),
      player: self.player_payload(player),
      first,
      job: Some(job),
    });
  }

  /// Whether the disk has refused the level and the player of the land that
  /// he has left, and nobody has handed them over again (R704).
  pub fn owes_parting(&self) -> bool {
    self.parting.as_ref().is_some_and(|parting| parting.job.is_none())
  }

  /// Hands over the level and the player that go before all land, when there
  /// are such and nobody has handed them over yet (`lead_with`). Returns
  /// whether there are.
  fn lead(&mut self) -> bool {
    let leads = self.parting.as_ref().is_some_and(|parting| parting.first);
    if leads && self.owes_parting() {
      self.send_parting();
    }
    leads
  }

  /// Hands over the level and the player of the land that he has left, and
  /// returns the number of the last job. Each goes twice, so that the `_old`
  /// copies are of that moment too (`send_level`, `send_player`).
  ///
  /// # Panics
  ///
  /// When there are none.
  fn send_parting(&mut self) -> u64 {
    let parting = self.parting.as_ref().expect("he has left some land");
    let (level, player) = (&parting.level, &parting.player);
    self.thread.send(SaveJob::Level(level.clone()));
    self.thread.send(SaveJob::Level(level.clone()));
    self.thread.send(SaveJob::Player(player.clone()));
    self.thread.send(SaveJob::Player(player.clone()))
  }

  /// Notes that the write which ends with `job` has all that `parting` waits
  /// for.
  fn note_parting(&mut self, job: u64) {
    if let Some(parting) = &mut self.parting {
      parting.job = Some(job);
    }
  }

  /// Whether a chunk of another dimension than the present one is not known
  /// to be written: the land that he has just left (R704). Who reads the
  /// files of the other dimensions waits for it.
  pub fn holds_other_land(&self) -> bool {
    self.waiting.keys().any(|(of, _)| *of != self.dimension)
  }

  /// Hands over up to `max` queued chunks, the oldest first, and the word
  /// to write them with all that the thread holds. Without either there is
  /// nothing to write.
  ///
  /// The chunks of each dimension go together, and their word names it
  /// (R653). Those of this dimension come first: the copies that the thread
  /// may hold are of this one, and the first word has it write them.
  fn hand_over(&mut self, max: usize) {
    let mut unsent: Vec<(u64, (DimensionId, ChunkPos))> = self
      .waiting
      .iter()
      .filter(|(_, w)| w.job.is_none())
      .map(|(place, w)| (w.order, *place))
      .collect();
    unsent.sort_unstable();
    unsent.truncate(max);
    let mut dimensions = vec![self.dimension];
    for (_, (dimension, _)) in &unsent {
      if !dimensions.contains(dimension) {
        dimensions.push(*dimension);
      }
    }
    for dimension in dimensions {
      let batch: Vec<(DimensionId, ChunkPos)> = unsent
        .iter()
        .map(|(_, place)| *place)
        .filter(|(of, _)| *of == dimension)
        .collect();
      if batch.is_empty() && !self.copying {
        continue;
      }
      for place in &batch {
        let capture = Arc::clone(&self.waiting[place].capture);
        self.thread.send(SaveJob::Chunk(capture));
      }
      let job = self.thread.send(SaveJob::Write(dimension));
      for place in &batch {
        let waiting = self.waiting.get_mut(place);
        waiting.expect("a chunk just listed is queued").job = Some(job);
      }
      self.copying = false;
    }
  }

  /// The number of jobs that the save thread has not answered yet, as far
  /// as `poll` or `wait_until` took its answers in.
  pub fn backlog(&self) -> usize {
    self.thread.backlog()
  }

  /// Takes in what the save thread has answered, without waiting.
  ///
  /// # Errors
  ///
  /// As `wait_until`.
  ///
  /// # Panics
  ///
  /// With the message of the save thread, when it panicked.
  pub fn poll(&mut self) -> Result<(), SaveError> {
    while let Some(reply) = self.thread.try_reply() {
      self.take_in(reply)?;
    }
    Ok(())
  }

  /// Waits until at most `left` jobs of the save thread are not answered,
  /// and takes the answers in.
  ///
  /// # Errors
  ///
  /// `Io` when a file could not be read or written, and `Corrupt` when an
  /// entry of a region file points outside it. An error comes once. All
  /// that was handed over and not answered before it is void: the queued
  /// chunks are all still queued, and none of them is handed over; the
  /// copies are gone. Region files already written stay written (R572).
  ///
  /// # Panics
  ///
  /// As `poll`.
  pub fn wait_until(&mut self, left: usize) -> Result<(), SaveError> {
    while self.thread.backlog() > left {
      let reply = self.thread.wait_reply();
      self.take_in(reply)?;
    }
    Ok(())
  }

  /// Waits as `wait_until` does, but for no longer than `limit`, whatever
  /// is not answered by then.
  ///
  /// # Errors
  ///
  /// As `wait_until`.
  ///
  /// # Panics
  ///
  /// As `poll`.
  pub fn wait_at_most(
    &mut self,
    left: usize,
    limit: Duration,
  ) -> Result<(), SaveError> {
    let started = Instant::now();
    while self.thread.backlog() > left {
      let rest = limit.saturating_sub(started.elapsed());
      let Some(reply) = self.thread.reply_within(rest) else {
        return Ok(());
      };
      self.take_in(reply)?;
    }
    Ok(())
  }

  /// Takes in one answer of the save thread.
  ///
  /// # Errors
  ///
  /// The error of a refused job.
  fn take_in(&mut self, reply: SaveReply) -> Result<(), SaveError> {
    let SaveReply {
      job,
      notices,
      result,
    } = reply;
    self.notices.extend(notices);
    let ends = |parting: &Parting| parting.job == Some(job);
    if result.is_ok() && self.parting.as_ref().is_some_and(ends) {
      self.parting = None;
    }
    match result {
      Ok(0) => Ok(()),
      Ok(records) => {
        self.written += records;
        // One that was queued anew since then has another job, or none.
        let places: Vec<(DimensionId, ChunkPos)> = self
          .waiting
          .iter()
          .filter(|(_, w)| w.job == Some(job))
          .map(|(place, _)| *place)
          .collect();
        let written: Vec<WaitingChunk> = places
          .iter()
          .filter_map(|place| self.waiting.remove(place))
          .collect();
        let_go(written);
        Ok(())
      }
      Err(error) => {
        for waiting in self.waiting.values_mut() {
          waiting.job = None;
        }
        if let Some(parting) = &mut self.parting {
          parting.job = None;
        }
        self.copying = false;
        // R618: nobody knows whether a player record was among what is
        // void now, so the next one with a tail counts as the first.
        self.has_tail = false;
        self.has_pearl = false;
        // R640: and nobody knows it of the level.
        self.has_story = false;
        self.thread.send(SaveJob::Resume);
        Err(error)
      }
    }
  }

  /// The number of chunk records written since the last call.
  pub fn take_written(&mut self) -> usize {
    std::mem::take(&mut self.written)
  }

  /// Reads the chunk at `pos` for loading at `game_time`.
  ///
  /// A queued position is served from memory, leaves the queue, and comes
  /// back dirty; it is never read from disk (R47), also while the save
  /// thread writes it (R585). A bad record is quarantined and a bad region
  /// is set aside, and both leave the chunk `Missing` or quarantined,
  /// never an error (R54).
  ///
  /// # Errors
  ///
  /// `Io` for read failures, and `Codec` when a tick of a queued chunk
  /// would fall after the last tick there is.
  ///
  /// # Panics
  ///
  /// When the system clock is before 1970, which only a region set aside
  /// as damaged reaches.
  pub fn load_chunk(
    &mut self,
    pos: ChunkPos,
    game_time: u64,
  ) -> Result<ChunkLoad, SaveError> {
    let stored = match self.read_chunk(pos, game_time)? {
      ChunkRead::Missing => return Ok(ChunkLoad::Missing),
      ChunkRead::Waiting(loaded) => return Ok(ChunkLoad::Loaded(loaded)),
      ChunkRead::Stored(stored) => stored,
    };
    match stored.decode(game_time, self.content) {
      Ok(loaded) => Ok(ChunkLoad::Loaded(Box::new(loaded))),
      Err(reason) => {
        let kept = stored.quarantine(&reason)?;
        Ok(ChunkLoad::Quarantined { kept, reason })
      }
    }
  }

  /// The first half of `load_chunk`: finds the chunk at `pos` and reads its
  /// bytes. The caller checks and decodes them (`StoredChunk`), which any
  /// thread can do (R584).
  ///
  /// A queued position comes from memory, as in `load_chunk`, with its
  /// ticks set for `game_time`.
  ///
  /// # Errors
  ///
  /// As `load_chunk`.
  ///
  /// # Panics
  ///
  /// As `load_chunk`.
  pub fn read_chunk(
    &mut self,
    pos: ChunkPos,
    game_time: u64,
  ) -> Result<ChunkRead, SaveError> {
    let folder = self.regions();
    let path = folder.file(RegionPos::of(pos));
    if let Some(waiting) = self.waiting.remove(&(self.dimension, pos)) {
      let loaded = Arc::unwrap_or_clone(waiting.capture)
        .restore(game_time)
        .map_err(|source| SaveError::codec(&path, source))?;
      return Ok(ChunkRead::Waiting(Box::new(loaded)));
    }
    let Some(region) = folder.open(&path, &mut self.notices)? else {
      return Ok(ChunkRead::Missing);
    };
    let Some(bytes) = region.payload(RegionFile::index_of(pos))? else {
      return Ok(ChunkRead::Missing);
    };
    let record = ChunkRecord::from_bytes(pos, bytes);
    Ok(ChunkRead::Stored(StoredChunk::new(region, record)))
  }

  /// Whether the dimension has a saved chunk at `pos`, on disk or waiting to
  /// be written (R640). One that waits for another dimension does not count
  /// (R653). It takes nothing out of the queue and decodes nothing, so a
  /// damaged record counts as well.
  ///
  /// # Errors
  ///
  /// `Io` for read failures.
  ///
  /// # Panics
  ///
  /// When the system clock is before 1970, which only a region set aside
  /// as damaged reaches.
  pub fn holds_chunk(&mut self, pos: ChunkPos) -> Result<bool, SaveError> {
    if self.waiting.contains_key(&(self.dimension, pos)) {
      return Ok(true);
    }
    let folder = self.regions();
    let path = folder.file(RegionPos::of(pos));
    let region = folder.open(&path, &mut self.notices)?;
    Ok(region.is_some_and(|file| file.holds(RegionFile::index_of(pos))))
  }

  /// Keeps the entity blob `blob` of the chunk at `pos` in the quarantine
  /// file of its region, for the session, which decodes the blob and
  /// could not (R54, R572). Returns the quarantine file path.
  ///
  /// # Errors
  ///
  /// `Io` when the quarantine file cannot be written.
  pub fn quarantine_entities(
    &self,
    pos: ChunkPos,
    reason: &str,
    blob: &[u8],
  ) -> Result<PathBuf, SaveError> {
    let folder = self.regions();
    // A chunk served from the unload queue may have no region yet.
    folder.make()?;
    let path = folder.file(RegionPos::of(pos));
    quarantine_beside(&path, pos, &format!("entities: {reason}"), blob)
  }

  /// The notices raised since the last call, such as fallbacks and set
  /// aside files, for chat and the log.
  pub fn take_notices(&mut self) -> Vec<String> {
    std::mem::take(&mut self.notices)
  }

  /// The region files of the dimension whose chunks are read and written.
  fn regions(&self) -> RegionFolder {
    RegionFolder::of(&self.dir, self.dimension, &self.gate)
  }

  /// Writes any record still queued, ends the save thread, then releases
  /// the lock.
  ///
  /// # Panics
  ///
  /// As `write_queued` and `poll`.
  ///
  /// # Errors
  ///
  /// `Io` when a region file cannot be written or the lock cannot be
  /// released. The lock is released in either case.
  pub fn close(mut self) -> Result<(), SaveError> {
    self.save_chunks(Vec::new())?;
    let WorldSave { thread, lock, .. } = self;
    thread.stop();
    lock.release()
  }
}

/// Reads a framed file, checking its magic, data version, and checksum.
///
/// # Errors
///
/// `NotFound` when the file is missing, `Corrupt` for a wrong magic, a
/// data version of 0, a malformed frame, or a failed checksum, and `Io`
/// for other read failures.
fn read_framed(
  path: &Path,
  magic: [u8; 4],
) -> Result<(FileHeader, Vec<u8>), SaveError> {
  let bytes = match fs::read(path) {
    Ok(bytes) => bytes,
    Err(e) if e.kind() == ErrorKind::NotFound => {
      return Err(SaveError::NotFound(path.to_path_buf()));
    }
    Err(source) => return Err(SaveError::io(path, source)),
  };
  let (header, payload) = open_payload(path, &bytes, magic)?;
  Ok((header, payload.to_vec()))
}

/// Reads `current`, or its copy `old` when `current` is missing, damaged,
/// or does not decode (Spec 11.5.6).
///
/// A fallback is reported in `notices`. When no copy loads, the error of
/// `current` is returned, since that is the file read first. Returns the
/// decoded value and the data version of the copy that was used.
///
/// # Errors
///
/// The error of `current` when no copy loads, or a non-recoverable
/// `Io` error from `current`.
fn load_with_fallback<T>(
  current: &Path,
  old: &Path,
  magic: [u8; 4],
  notices: &mut Vec<String>,
  decode: impl Fn(&[u8], &Path) -> Result<T, SaveError>,
) -> Result<(T, u32), SaveError> {
  let first_error = match attempt(current, magic, &decode) {
    Ok(loaded) => return Ok(loaded),
    Err(e) if !falls_back(&e) => return Err(e),
    Err(e) => e,
  };
  match attempt(old, magic, &decode) {
    Ok(loaded) => {
      notices.push(format!(
        "{} could not be read ({first_error}); loaded {} instead",
        current.display(),
        old.display()
      ));
      Ok(loaded)
    }
    Err(_) => Err(first_error),
  }
}

/// Reads and decodes one copy of a framed file.
///
/// # Errors
///
/// Any error of `read_framed` or of `decode`.
fn attempt<T>(
  path: &Path,
  magic: [u8; 4],
  decode: &impl Fn(&[u8], &Path) -> Result<T, SaveError>,
) -> Result<(T, u32), SaveError> {
  let (header, payload) = read_framed(path, magic)?;
  let loaded = decode(&payload, path)?;
  Ok((loaded, header.data_version))
}

/// Whether an error on the current copy allows trying the backup copy.
fn falls_back(error: &SaveError) -> bool {
  matches!(
    error,
    SaveError::NotFound(_)
      | SaveError::Corrupt { .. }
      | SaveError::Codec { .. }
  )
}

/// Gives back what the chunks `written` held, now that the files have them.
///
/// Many of them go to a thread of their own, for which nobody waits. After a
/// trip all land that he has left comes at once, and to give back 4,157
/// chunks took one tick of the owner 29 ms (perf-1798465986, t=422.9; R720).
///
/// # Panics
///
/// When that thread cannot start.
fn let_go(written: Vec<WaitingChunk>) {
  if written.len() < MANY_WRITTEN {
    return;
  }
  thread::Builder::new()
    .name("let-go".to_owned())
    .spawn(move || drop(written))
    .expect("the thread that lets chunks go starts");
}

/// The payload of the file of `level`, with this build in its version
/// history.
fn level_payload(level: &LevelData) -> Vec<u8> {
  let mut recorded = level.clone();
  recorded.record_build();
  encode_payload(&recorded)
}

/// Encodes `value` with its `Codec` into a payload.
fn encode_payload<T: Codec>(value: &T) -> Vec<u8> {
  let mut w = BinWriter::new();
  Codec::encode(value, &mut w);
  w.into_bytes()
}

/// Decodes a whole payload with its `Codec`.
///
/// # Errors
///
/// `Codec` when the payload is malformed or has trailing bytes.
fn decode_payload<T: Codec>(
  payload: &[u8],
  path: &Path,
) -> Result<T, SaveError> {
  let mut r = BinReader::new(payload);
  let value =
    <T as Codec>::decode(&mut r).map_err(|s| SaveError::codec(path, s))?;
  r.finish().map_err(|s| SaveError::codec(path, s))?;
  Ok(value)
}

/// Decodes a player payload, returning the names that were skipped.
///
/// # Errors
///
/// `Codec` when the payload is malformed or has trailing bytes.
fn decode_player(
  payload: &[u8],
  path: &Path,
  c: &'static Content,
) -> Result<(Player, Vec<String>), SaveError> {
  let mut r = BinReader::new(payload);
  let mut ctx = DecodeContext::new(c);
  let player = <Player as ContentCodec>::decode(&mut r, &mut ctx)
    .map_err(|s| SaveError::codec(path, s))?;
  r.finish().map_err(|s| SaveError::codec(path, s))?;
  let DecodeContext {
    unknown_blocks,
    unknown_items,
    ..
  } = ctx;
  let mut unknown = unknown_blocks;
  unknown.extend(unknown_items);
  Ok((player, unknown))
}

/// The backup copy of `path`: the same name with `_old` added.
fn old_copy(path: &Path) -> PathBuf {
  let mut name = path.as_os_str().to_owned();
  name.push("_old");
  PathBuf::from(name)
}

/// A damaged file at `path`, with the reason it was refused.
fn corrupt(path: &Path, reason: impl Into<String>) -> SaveError {
  SaveError::Corrupt {
    path: path.to_path_buf(),
    reason: reason.into(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, RockKind};
  use haiku_core::{BlockPos, DimensionHeights, Rng};
  use haiku_player::GameMode;
  use haiku_world::{Chunk, Clock, Difficulty, GameRules, Weather};

  fn content() -> &'static Content {
    Content::get()
  }

  /// A fresh saves layout for one test under the system temp directory.
  fn layout(name: &str) -> SaveLayout {
    let root = std::env::temp_dir()
      .join(format!("haiku_save_world_{}_{name}", std::process::id()));
    if root.exists() {
      fs::remove_dir_all(&root).expect("clears an old test root");
    }
    fs::create_dir_all(&root).expect("creates the test root");
    SaveLayout::new(root.join("saves"), root.join("backups"))
  }

  /// Removes the scratch root that `layout` made.
  fn remove_root(l: &SaveLayout) {
    let root = l.saves_root.parent().expect("the saves root has a parent");
    fs::remove_dir_all(root).expect("removes the test root");
  }

  fn level(name: &str) -> LevelData {
    LevelData {
      world_name: name.to_string(),
      seed: 7,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(3)),
      spawn: BlockPos::new(0, 80, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: false,
      rules: GameRules::new(),
      last_played_ms: 0,
      created_ms: None,
      version_history: Vec::new(),
      dimension: haiku_core::DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: crate::StrongholdRecord::new(),
      end: crate::EndRecord::default(),
      dream: crate::DreamRecord::default(),
      world_type: haiku_world::WorldType::Normal,
      dragon: haiku_core::DragonRecord::default(),
    }
  }

  /// A capture of a chunk with one stone block at local (1, 60, 1).
  fn record(
    c: &'static Content,
    pos: ChunkPos,
    game_time: u64,
  ) -> ChunkCapture {
    record_at(c, pos, game_time, 60)
  }

  /// A capture of a chunk with one stone block at local (1, `y`, 1).
  fn record_at(
    c: &'static Content,
    pos: ChunkPos,
    game_time: u64,
    y: i32,
  ) -> ChunkCapture {
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.set_raw(1, y, 1, stone, c);
    ChunkCapture {
      chunk,
      block_entities: Vec::new(),
      ticks: Vec::new(),
      game_time,
      entity_blob: Vec::new(),
    }
  }

  /// The layer of the one block of the chunk that `record_at` made and
  /// `world` loads at `pos`.
  fn layer_of(world: &mut WorldSave, pos: ChunkPos) -> i32 {
    match world.load_chunk(pos, 0).expect("loads") {
      ChunkLoad::Loaded(loaded) => (0..128)
        .find(|y| {
          loaded.chunk.block(1, *y, 1) != haiku_content::BlockStateId::AIR
        })
        .expect("the chunk has its block"),
      other => panic!("expected a loaded chunk, got {other:?}"),
    }
  }

  /// Puts a file where the region folder of the Overworld belongs, so
  /// that no chunk can be written, and returns its path.
  fn block_writes(world: &WorldSave) -> PathBuf {
    let folder = world.dir().join("overworld").join("region");
    fs::remove_dir(&folder).expect("no region was written yet");
    fs::write(&folder, b"in the way").expect("the file is written");
    folder
  }

  #[test]
  fn spec_11_5_1_created_world_opens_with_its_level() {
    let c = content();
    let l = layout("open_level");
    let created =
      WorldSave::create(&l, "world", &level("Alpha"), c).expect("creates");
    drop(created);
    let (world, back, check) =
      WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(back.world_name, "Alpha");
    assert_eq!(back.version_history.len(), 1);
    assert_eq!(check, VersionCheck::Current);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r532_the_stronghold_record_survives_a_save_and_a_reopen() {
    let c = content();
    let l = layout("stronghold_record");
    let mut data = level("Record");
    data.strongholds.grant(64, 3, 2);
    data.strongholds.pay(64, 3);
    data.strongholds.reveal(12);
    let mut created =
      WorldSave::create(&l, "world", &data, c).expect("creates");
    created.save_level(&data).expect("saves the level again");
    drop(created);
    let (world, back, _) = WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(back.strongholds, data.strongholds);
    assert!(back.strongholds.has_champion_credit(64, 3));
    assert!(back.strongholds.paid(64, 3) && back.strongholds.revealed(12));
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_1_open_world_is_locked_for_others() {
    let c = content();
    let l = layout("locked");
    let held =
      WorldSave::create(&l, "world", &level("Beta"), c).expect("creates");
    assert!(matches!(
      WorldSave::open(&l, "world", c),
      Err(SaveError::WorldLocked(_))
    ));
    held.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_2_queued_record_is_served_without_disk() {
    let c = content();
    let l = layout("queued");
    let mut world =
      WorldSave::create(&l, "world", &level("Gamma"), c).expect("creates");
    let pos = ChunkPos::new(40, 40);
    world.queue_unloaded(vec![record(c, pos, 500)]);
    assert_eq!(world.queued_len(), 1);
    match world.load_chunk(pos, 600).expect("loads") {
      ChunkLoad::Loaded(loaded) => {
        assert!(loaded.chunk.dirty);
        assert_eq!(loaded.chunk.pos, pos);
      }
      other => panic!("expected a loaded chunk, got {other:?}"),
    }
    assert_eq!(world.queued_len(), 0);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r249_each_dimension_keeps_its_own_regions() {
    let c = content();
    let l = layout("dimensions");
    let pos = ChunkPos::new(3, -2);
    let mut world =
      WorldSave::create(&l, "world", &level("Nether"), c).expect("creates");
    world.set_dimension(DimensionId::Nether);
    world.save_chunks(vec![record(c, pos, 10)]).expect("saves");
    let nether = l.world_dir("world").join("the_nether").join("region");
    assert!(nether.is_dir(), "no nether region folder");
    assert!(matches!(
      world.load_chunk(pos, 10).expect("loads"),
      ChunkLoad::Loaded(_)
    ));
    world.set_dimension(DimensionId::Overworld);
    let loaded = world.load_chunk(pos, 10).expect("loads");
    assert_eq!(loaded, ChunkLoad::Missing);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r653_queued_chunks_stay_with_the_dimension_that_they_were_in() {
    let c = content();
    let l = layout("switch");
    let pos = ChunkPos::new(1, 1);
    let mut world =
      WorldSave::create(&l, "world", &level("Q"), c).expect("creates");
    world.queue_unloaded(vec![record_at(c, pos, 5, 61)]);
    world.set_dimension(DimensionId::Nether);
    let there = world.load_chunk(pos, 5).expect("loads");
    assert_eq!(there, ChunkLoad::Missing, "it is not of the Nether");
    world.queue_unloaded(vec![record_at(c, pos, 5, 62)]);
    assert_eq!(world.queued_len(), 2, "each is there for itself");
    // Back again while both of them wait: it comes from memory.
    world.set_dimension(DimensionId::Overworld);
    assert_eq!(layer_of(&mut world, pos), 61);
    assert_eq!(world.queued_len(), 1);
    world.queue_unloaded(vec![record_at(c, pos, 5, 63)]);
    // Each goes into the files of its own dimension.
    world.save_chunks(Vec::new()).expect("saves");
    assert_eq!((world.queued_len(), world.take_written()), (0, 2));
    assert_eq!(layer_of(&mut world, pos), 63);
    world.set_dimension(DimensionId::Nether);
    assert_eq!(layer_of(&mut world, pos), 62);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r653_a_refused_write_goes_to_its_own_dimension_the_next_time() {
    let c = content();
    let l = layout("refused_behind");
    let pos = ChunkPos::new(2, 2);
    let mut world =
      WorldSave::create(&l, "world", &level("R"), c).expect("creates");
    let in_the_way = block_writes(&world);
    world.queue_unloaded(vec![record_at(c, pos, 0, 64)]);
    world.write_queued(usize::MAX);
    world.set_dimension(DimensionId::Nether);
    world.wait_until(0).expect_err("no room");
    assert_eq!((world.queued_len(), world.unsent_len()), (1, 1));
    fs::remove_file(&in_the_way).expect("the file goes");
    // A save of the Nether takes it along, with a copy of its own.
    world.copy_chunk(record_at(c, pos, 0, 65));
    let player =
      Player::new(haiku_core::Vec3::ZERO, GameMode::Survival, c);
    world.write_world(&level("R"), &player);
    world.wait_until(0).expect("saves");
    assert_eq!((world.queued_len(), world.take_written()), (0, 2));
    assert_eq!(layer_of(&mut world, pos), 65);
    world.set_dimension(DimensionId::Overworld);
    assert_eq!(layer_of(&mut world, pos), 64);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_2_saved_chunk_loads_from_its_region() {
    let c = content();
    let l = layout("saved");
    let pos = ChunkPos::new(-40, 35);
    let mut world =
      WorldSave::create(&l, "world", &level("Delta"), c).expect("creates");
    world.save_chunks(vec![record(c, pos, 10)]).expect("saves");
    world.close().expect("closes");
    let (mut world, _, _) = WorldSave::open(&l, "world", c).expect("opens");
    match world.load_chunk(pos, 10).expect("loads") {
      ChunkLoad::Loaded(loaded) => {
        assert!(!loaded.chunk.dirty);
        assert_eq!(loaded.chunk.pos, pos);
      }
      other => panic!("expected a loaded chunk, got {other:?}"),
    }
    let absent = ChunkPos::new(0, 0);
    let loaded = world.load_chunk(absent, 10).expect("loads");
    assert_eq!(loaded, ChunkLoad::Missing);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r585_a_chunk_on_its_way_to_the_disk_is_read_from_memory() {
    let c = content();
    let l = layout("on_its_way");
    let pos = ChunkPos::new(4, 4);
    let mut world =
      WorldSave::create(&l, "world", &level("Eta"), c).expect("creates");
    world.save_chunks(vec![record_at(c, pos, 0, 60)]).expect("saves");
    world.queue_unloaded(vec![record_at(c, pos, 0, 70)]);
    world.write_queued(200);
    // The thread may have written it or not. Until its answer is taken in,
    // the chunk waits here, and the file is not looked at.
    assert_eq!((world.queued_len(), world.unsent_len()), (1, 0));
    assert_eq!(layer_of(&mut world, pos), 70);
    assert_eq!(world.queued_len(), 0, "it left the queue");
    // It is changed and unloaded again. The answer to the first write
    // does not take the newer chunk out of the queue.
    world.queue_unloaded(vec![record_at(c, pos, 0, 80)]);
    world.wait_until(0).expect("the first write goes through");
    assert_eq!((world.queued_len(), world.unsent_len()), (1, 1));
    assert_eq!(layer_of(&mut world, pos), 80);
    world.queue_unloaded(vec![record_at(c, pos, 0, 90)]);
    world.close().expect("closes");
    let (mut world, _, _) = WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(layer_of(&mut world, pos), 90, "the newest is on disk");
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r585_a_refused_write_keeps_every_chunk_and_is_told_once() {
    let c = content();
    let l = layout("refused");
    let mut world =
      WorldSave::create(&l, "world", &level("Theta"), c).expect("creates");
    let in_the_way = block_writes(&world);
    for x in 0..5 {
      let pos = ChunkPos::new(x, 0);
      world.queue_unloaded(vec![record_at(c, pos, 0, 60 + x)]);
    }
    // Two writes are out when the first one is refused.
    world.write_queued(2);
    world.write_queued(2);
    let error = world.wait_until(0).expect_err("no room");
    assert!(matches!(error, SaveError::Io { .. }), "{error}");
    world.wait_until(0).expect("it is told once");
    assert_eq!((world.queued_len(), world.unsent_len()), (5, 5));
    assert_eq!(world.take_written(), 0);
    fs::remove_file(&in_the_way).expect("the file goes");
    world.save_chunks(Vec::new()).expect("the next try has room");
    assert_eq!(world.queued_len(), 0);
    assert_eq!(world.take_written(), 5);
    for x in 0..5 {
      assert_eq!(layer_of(&mut world, ChunkPos::new(x, 0)), 60 + x);
    }
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r585_a_wait_with_a_limit_does_not_wait_for_a_slow_disk() {
    let c = content();
    let l = layout("slow_disk");
    let mut world =
      WorldSave::create(&l, "world", &level("Nu"), c).expect("creates");
    // The thread asks for the gate before it reads a region file, so it
    // stands still here, as at a disk that takes its time.
    let gate = Arc::clone(&world.gate);
    let held = gate.lock().expect("nobody panicked");
    world.queue_unloaded(vec![record(c, ChunkPos::new(0, 0), 0)]);
    world.write_queued(200);
    let limit = Duration::from_millis(5);
    world.wait_at_most(0, limit).expect("nothing is refused");
    assert!(world.backlog() > 0, "the write is still under way");
    assert_eq!(world.queued_len(), 1);
    drop(held);
    let limit = Duration::from_secs(600);
    world.wait_at_most(0, limit).expect("it is written");
    assert_eq!((world.backlog(), world.queued_len()), (0, 0));
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r585_the_copies_of_a_save_are_written_with_its_end() {
    let c = content();
    let l = layout("copies");
    let mut world =
      WorldSave::create(&l, "world", &level("Iota"), c).expect("creates");
    let (near, far) = (ChunkPos::new(0, 0), ChunkPos::new(40, 0));
    world.copy_chunk(record_at(c, near, 0, 60));
    world.copy_chunk(record_at(c, far, 0, 60));
    world.copy_chunk(record_at(c, near, 0, 61));
    world.wait_until(0).expect("they are encoded");
    let folder = world.dir().join("overworld").join("region");
    let files = || fs::read_dir(&folder).expect("reads").count();
    assert_eq!(files(), 0, "a crash here finds the save before");
    // The far chunk is unloaded before the save ends.
    world.queue_unloaded(vec![record_at(c, far, 0, 62)]);
    let player =
      Player::new(haiku_core::Vec3::ZERO, GameMode::Creative, c);
    world.write_world(&level("Later"), &player);
    world.wait_until(0).expect("it is written");
    assert_eq!(files(), 2);
    assert_eq!((world.take_written(), world.queued_len()), (2, 0));
    assert_eq!(layer_of(&mut world, near), 61, "the later copy");
    assert_eq!(layer_of(&mut world, far), 62, "as it was unloaded");
    world.close().expect("closes");
    let (mut world, back, _) =
      WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(back.world_name, "Later");
    let (saved, _) =
      world.load_player().expect("reads").expect("was written");
    assert_eq!(saved.game_mode, GameMode::Creative);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r585_nothing_is_written_after_a_refused_part_of_a_save() {
    let c = content();
    let l = layout("refused_save");
    let mut world =
      WorldSave::create(&l, "world", &level("Before"), c).expect("creates");
    let in_the_way = block_writes(&world);
    world.copy_chunk(record(c, ChunkPos::new(0, 0), 0));
    let player =
      Player::new(haiku_core::Vec3::ZERO, GameMode::Survival, c);
    world.write_world(&level("After"), &player);
    assert!(world.wait_until(0).is_err());
    let file = world.dir().join(PLAYER_DIR).join(PLAYER_FILE);
    fs::remove_file(&in_the_way).expect("the file goes");
    world.close().expect("closes");
    assert!(!file.exists(), "a player without the chunks of his save");
    let (world, back, _) = WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(back.world_name, "Before");
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  #[should_panic(expected = "among the copies of a save")]
  fn r585_queued_chunks_do_not_go_before_the_end_of_a_save() {
    let c = content();
    let l = layout("overtaking");
    let mut world =
      WorldSave::create(&l, "world", &level("Kappa"), c).expect("creates");
    world.copy_chunk(record(c, ChunkPos::new(0, 0), 0));
    world.queue_unloaded(vec![record(c, ChunkPos::new(0, 0), 5)]);
    world.write_queued(200);
  }

  #[test]
  #[should_panic(expected = "the save thread panicked: ")]
  fn r585_a_panic_of_the_save_thread_stops_the_caller() {
    let c = content();
    let l = layout("panic");
    let mut world =
      WorldSave::create(&l, "world", &level("Lambda"), c).expect("creates");
    let mut broken = record(c, ChunkPos::new(0, 0), 0);
    // No block has this number, so its name cannot be written.
    broken.ticks.push(haiku_world::ScheduledTick {
      pos: BlockPos::new(0, 0, 0),
      block: haiku_content::BlockId(u16::MAX),
      due: 1,
    });
    world.copy_chunk(broken);
    let outcome = world.wait_until(0);
    panic!("the panic was not passed on: {outcome:?}");
  }

  #[test]
  fn r585_a_dropped_world_is_written_out_and_free_to_open() {
    let c = content();
    let l = layout("dropped");
    let pos = ChunkPos::new(0, 0);
    let mut world =
      WorldSave::create(&l, "world", &level("Mu"), c).expect("creates");
    world.queue_unloaded(vec![record(c, pos, 0)]);
    world.write_queued(200);
    drop(world);
    let (mut world, _, _) =
      WorldSave::open(&l, "world", c).expect("the lock is free");
    assert_eq!(layer_of(&mut world, pos), 60, "what was handed over");
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_2_damaged_chunk_is_quarantined() {
    let c = content();
    let l = layout("quarantined");
    let pos = ChunkPos::new(-40, 35);
    let mut world =
      WorldSave::create(&l, "world", &level("Epsilon"), c).expect("creates");
    world.save_chunks(vec![record(c, pos, 10)]).expect("saves");
    world.close().expect("closes");
    let region = l
      .world_dir("world")
      .join(DimensionId::Overworld.folder())
      .join("region")
      .join(RegionPos::of(pos).file_name());
    let mut image = fs::read(&region).expect("reads");
    let last = image.len() - 1;
    image[last] ^= 0xff;
    fs::write(&region, &image).expect("writes the damage");
    let (mut world, _, _) = WorldSave::open(&l, "world", c).expect("opens");
    match world.load_chunk(pos, 10).expect("loads") {
      ChunkLoad::Quarantined { kept, reason } => {
        assert!(kept.exists());
        assert!(reason.contains("checksum"));
      }
      other => panic!("expected a quarantined chunk, got {other:?}"),
    }
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r572_an_entity_blob_is_kept_in_the_quarantine_file() {
    let c = content();
    let l = layout("entity_blob");
    let world =
      WorldSave::create(&l, "world", &level("Zeta"), c).expect("creates");
    // No region file of the chunk was ever written.
    let kept = world
      .quarantine_entities(ChunkPos::new(-40, 35), "bad tag", b"blob")
      .expect("keeps the bytes");
    let name = kept.to_string_lossy().into_owned();
    assert!(name.ends_with("r.-2.1.hcr.corrupt"), "{name}");
    let bytes = fs::read(&kept).expect("reads");
    assert!(bytes.ends_with(b"\x00\x00\x00\x04blob"), "{bytes:?}");
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_6_damaged_level_falls_back_to_its_old_copy() {
    let c = content();
    let l = layout("fallback");
    let mut world =
      WorldSave::create(&l, "world", &level("First"), c).expect("creates");
    world.save_level(&level("Second")).expect("saves");
    world.close().expect("closes");
    let level_file = l.world_dir("world").join(LEVEL_FILE);
    fs::write(&level_file, b"garbage").expect("damages the level");
    let (mut world, back, _) =
      WorldSave::open(&l, "world", c).expect("opens from the copy");
    assert_eq!(back.world_name, "First");
    assert_eq!(world.take_notices().len(), 1);
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r584_a_saved_chunk_is_decoded_on_another_thread() {
    let c = content();
    let l = layout("r584_stored");
    let pos = ChunkPos::new(-40, 35);
    let mut world =
      WorldSave::create(&l, "world", &level("Eta"), c).expect("creates");
    world.save_chunks(vec![record(c, pos, 10)]).expect("saves");
    let ChunkLoad::Loaded(want) = world.load_chunk(pos, 20).expect("loads")
    else {
      panic!("the chunk is not saved");
    };
    let ChunkRead::Stored(stored) = world.read_chunk(pos, 20).expect("reads")
    else {
      panic!("the chunk is not read from its region");
    };
    assert_eq!(stored.pos(), pos);
    let decoded = std::thread::spawn(move || stored.decode(20, c))
      .join()
      .expect("the thread ends");
    assert_eq!(decoded, Ok(*want));
    let absent = ChunkPos::new(0, 0);
    let read = world.read_chunk(absent, 20).expect("reads");
    assert!(matches!(read, ChunkRead::Missing), "{read:?}");
    // One that waits to be written comes from memory, and whole.
    world.queue_unloaded(vec![record(c, pos, 10)]);
    let read = world.read_chunk(pos, 20).expect("reads");
    let ChunkRead::Waiting(loaded) = read else {
      panic!("the queue was passed over: {read:?}");
    };
    assert!(loaded.chunk.dirty, "it has to be written again");
    assert_eq!(world.queued_len(), 0);
    world.close().expect("closes");
    remove_root(&l);
  }

  /// The player that the player's file, or its `_old` copy, holds.
  fn player_in(world: &WorldSave, old: bool) -> Player {
    let current = world.dir().join(PLAYER_DIR).join(PLAYER_FILE);
    let path = if old { old_copy(&current) } else { current };
    let c = content();
    let (loaded, _) = attempt(
      &path,
      MAGIC_PLAYER,
      &|payload: &[u8], path: &Path| decode_player(payload, path, c),
    )
    .expect("the copy reads");
    loaded.0
  }

  /// A player with `score` points whose bed at the origin is a home.
  fn settled(score: u32) -> Player {
    let c = content();
    let mode = GameMode::Survival;
    let mut p = Player::new(haiku_core::Vec3::ZERO, mode, c);
    p.score = score;
    let at = BlockPos::new(0, 64, 0);
    let point = haiku_player::RespawnPoint::bed(at, 0.0);
    p.homes.note(haiku_player::Home {
      point,
      day: Some(1),
    });
    p.respawn = Some(point);
    p
  }

  #[test]
  fn r618_the_first_tail_is_in_the_old_copy_of_the_player_too() {
    let c = content();
    let l = layout("first_tail");
    let mut world =
      WorldSave::create(&l, "world", &level("Xi"), c).expect("creates");
    let mut before =
      Player::new(haiku_core::Vec3::ZERO, GameMode::Survival, c);
    for score in [1, 2] {
      before.score = score;
      world.save_player(&before).expect("saves");
    }
    let score = |world: &WorldSave, old: bool| player_in(world, old).score;
    assert_eq!((score(&world, false), score(&world, true)), (2, 1));
    // He has used a bed. No copy without the tail is left.
    world.save_player(&settled(3)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (3, 3));
    assert!(player_in(&world, true).has_dream_tail());
    // From then on the copy is the save before again.
    world.save_player(&settled(4)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (4, 3));
    world.close().expect("closes");
    let (mut world, _, _) = WorldSave::open(&l, "world", c).expect("opens");
    let (read, _) = world.load_player().expect("reads").expect("is there");
    assert!(read.has_dream_tail());
    world.save_player(&settled(5)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (5, 4));
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r694_the_first_pearl_is_in_the_old_copy_of_the_player_too() {
    // He has slept in a bed long ago, so the tail of the dream is in both
    // copies when he gets the pearl.
    let c = content();
    let l = layout("first_pearl");
    let mut world =
      WorldSave::create(&l, "world", &level("Rho"), c).expect("creates");
    let score = |world: &WorldSave, old: bool| player_in(world, old).score;
    let with_pearl = |score: u32| {
      let mut p = settled(score);
      p.inventory.receive_super_pearl(c);
      p
    };
    for score in [1, 2] {
      world.save_player(&settled(score)).expect("saves");
    }
    assert_eq!((score(&world, false), score(&world, true)), (2, 1));
    world.save_player(&with_pearl(3)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (3, 3));
    assert!(player_in(&world, true).has_super_pearl());
    // From then on the copy is the save before again, after a load as well.
    world.save_player(&with_pearl(4)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (4, 3));
    world.close().expect("closes");
    let (mut world, _, _) = WorldSave::open(&l, "world", c).expect("opens");
    let (read, _) = world.load_player().expect("reads").expect("is there");
    assert!(read.has_super_pearl());
    world.save_player(&with_pearl(5)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (5, 4));
    // `/clear` takes it, and with the next one it goes twice again.
    world.save_player(&settled(6)).expect("saves");
    world.save_player(&with_pearl(7)).expect("saves");
    assert_eq!((score(&world, false), score(&world, true)), (7, 7));
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r618_a_refused_first_tail_goes_twice_again() {
    let c = content();
    let l = layout("refused_tail");
    let mut world =
      WorldSave::create(&l, "world", &level("Omicron"), c).expect("creates");
    let mut before =
      Player::new(haiku_core::Vec3::ZERO, GameMode::Survival, c);
    before.score = 1;
    world.save_player(&before).expect("saves");
    // The chunk of the same save is refused, and so nothing after it is
    // written.
    let in_the_way = block_writes(&world);
    world.copy_chunk(record(c, ChunkPos::new(0, 0), 0));
    world.write_world(&level("Omicron"), &settled(2));
    assert!(world.wait_until(0).is_err());
    assert_eq!(player_in(&world, false).score, 1);
    fs::remove_file(&in_the_way).expect("the file goes");
    world.write_world(&level("Omicron"), &settled(3));
    world.wait_until(0).expect("there is room again");
    assert_eq!(player_in(&world, false).score, 3);
    assert_eq!(player_in(&world, true).score, 3, "both have the tail");
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r640_a_chunk_is_found_on_the_disk_and_in_the_queue() {
    let c = content();
    let l = layout("holds_chunk");
    let (saved, waits) = (ChunkPos::new(6, 0), ChunkPos::new(7, 0));
    let mut world =
      WorldSave::create(&l, "world", &level("Pi"), c).expect("creates");
    let held = |world: &mut WorldSave, pos: ChunkPos| {
      world.holds_chunk(pos).expect("nothing is wrong")
    };
    assert!(!held(&mut world, saved), "there is no region file yet");
    world.save_chunks(vec![record(c, saved, 10)]).expect("saves");
    world.queue_unloaded(vec![record(c, waits, 10)]);
    assert!(held(&mut world, saved) && held(&mut world, waits));
    assert_eq!(world.queued_len(), 1, "it still waits");
    // R653: a trip does not wait for the queue, so what he has just left
    // behind is no land of the place that he comes to.
    world.set_dimension(DimensionId::End);
    assert!(!held(&mut world, waits), "it waits for the Overworld");
    world.set_dimension(DimensionId::Overworld);
    for absent in [ChunkPos::new(5, 0), ChunkPos::new(900, 900)] {
      assert!(!held(&mut world, absent), "{absent:?}");
    }
    world.save_chunks(Vec::new()).expect("writes the queue");
    world.set_dimension(DimensionId::End);
    assert!(!held(&mut world, saved), "it lies in the Overworld");
    world.set_dimension(DimensionId::Overworld);
    assert!(held(&mut world, waits));
    world.close().expect("closes");
    remove_root(&l);
  }

  /// The level that the level's file, or its `_old` copy, holds.
  fn level_in(world: &WorldSave, old: bool) -> LevelData {
    let name = if old { LEVEL_OLD_FILE } else { LEVEL_FILE };
    let path = world.dir().join(name);
    let (level, _) =
      attempt(&path, MAGIC_LEVEL, &decode_payload::<LevelData>)
        .expect("the copy reads");
    level
  }

  /// The game times of the level's file and of its `_old` copy.
  fn times(world: &WorldSave) -> (u64, u64) {
    let time = |old: bool| level_in(world, old).game_time;
    (time(false), time(true))
  }

  /// A level at `time` whose player has been asked for the old way.
  fn asked(time: u64) -> LevelData {
    let mut level = level("Rho");
    level.game_time = time;
    level.dragon.old_way = Some(true);
    level
  }

  #[test]
  fn r640_the_first_story_is_in_the_old_copy_of_the_level_too() {
    let c = content();
    let l = layout("first_story");
    let mut data = level("Rho");
    let mut world =
      WorldSave::create(&l, "world", &data, c).expect("creates");
    for time in [1, 2] {
      data.game_time = time;
      world.save_level(&data).expect("saves");
    }
    assert_eq!(times(&world), (2, 1));
    // He has gone into the End. No copy without the story is left.
    world.save_level(&asked(3)).expect("saves");
    assert_eq!(times(&world), (3, 3));
    assert!(!level_in(&world, true).dragon.is_untouched());
    // From then on the copy is the save before again.
    world.save_level(&asked(4)).expect("saves");
    assert_eq!(times(&world), (4, 3));
    world.close().expect("closes");
    let (mut world, read, _) =
      WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(read.dragon, asked(0).dragon);
    world.save_level(&asked(5)).expect("saves");
    assert_eq!(times(&world), (5, 4));
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r640_a_refused_first_story_goes_twice_again() {
    let c = content();
    let l = layout("refused_story");
    let mut world =
      WorldSave::create(&l, "world", &level("Rho"), c).expect("creates");
    let player =
      Player::new(haiku_core::Vec3::ZERO, GameMode::Survival, c);
    // The chunk of the same save is refused. The first story stands before
    // it in the files, since the land of the End is no older build's (R720).
    let in_the_way = block_writes(&world);
    world.copy_chunk(record(c, ChunkPos::new(0, 0), 0));
    world.write_world(&asked(2), &player);
    assert!(world.wait_until(0).is_err());
    assert_eq!(times(&world), (2, 2), "it goes first, and twice");
    fs::remove_file(&in_the_way).expect("the file goes");
    world.write_world(&asked(3), &player);
    world.wait_until(0).expect("there is room again");
    assert_eq!(times(&world), (3, 3), "both have the story");
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r720_many_written_chunks_leave_the_queue_and_later_ones_stay() {
    let c = content();
    let l = layout("many_written");
    let mut world =
      WorldSave::create(&l, "world", &level("Sigma"), c).expect("creates");
    let count = i32::try_from(MANY_WRITTEN).expect("not that many") + 9;
    let at = |n: i32| ChunkPos::new(n % 16, n / 16);
    let captures = |time: u64| -> Vec<ChunkCapture> {
      (0..count).map(|n| record(c, at(n), time)).collect()
    };
    world.queue_unloaded(captures(0));
    world.write_queued(usize::MAX);
    // One of them comes and goes again while the thread writes it.
    world.queue_unloaded(vec![record_at(c, at(0), 1, 70)]);
    world.wait_until(0).expect("writes");
    assert_eq!(world.queued_len(), 1, "the newer one waits");
    assert_eq!(world.take_written(), captures(0).len());
    assert_eq!(layer_of(&mut world, at(0)), 70, "it is the newer one");
    assert_eq!(layer_of(&mut world, at(count - 1)), 60, "from its file");
    world.close().expect("closes");
    remove_root(&l);
  }

  /// The level at `time`, with no story.
  fn at_time(time: u64) -> LevelData {
    let mut level = level("Tau");
    level.game_time = time;
    level
  }

  /// The time of the level and the points of the player in the files.
  fn moment(world: &WorldSave) -> (u64, u32) {
    let level = level_in(world, false).game_time;
    (level, player_in(world, false).score)
  }

  #[test]
  fn r704_refused_land_is_never_written_without_its_level_and_player() {
    let c = content();
    let l = layout("parting");
    let mut world =
      WorldSave::create(&l, "world", &at_time(1), c).expect("creates");
    world.save_player(&settled(1)).expect("saves");
    let in_the_way = block_writes(&world);
    let pos = ChunkPos::new(2, 2);
    world.queue_unloaded(vec![record(c, pos, 0)]);
    assert!(!world.holds_other_land(), "it is of this dimension");
    world.write_parting(&at_time(5), &settled(5));
    world.set_dimension(DimensionId::Nether);
    assert!(world.holds_other_land());
    assert!(!world.owes_parting(), "the thread has it");
    assert!(world.wait_until(0).is_err());
    assert!(world.holds_other_land() && world.owes_parting());
    assert_eq!(moment(&world), (1, 1), "nothing of it is written");
    // The session ends in the middle of the trip, and no other level and no
    // other player are handed over.
    fs::remove_file(&in_the_way).expect("the file goes");
    world.close().expect("there is room again");
    let (mut world, back, _) =
      WorldSave::open(&l, "world", c).expect("opens");
    assert_eq!(back.game_time, 5);
    assert_eq!(moment(&world), (5, 5), "all three are of one moment");
    assert_eq!(player_in(&world, true).score, 5, "in the copy too");
    assert_eq!(layer_of(&mut world, pos), 60);
    assert!(!world.owes_parting());
    world.close().expect("closes");
    remove_root(&l);
  }

  #[test]
  fn r704_what_went_into_his_bag_is_on_the_disk_before_the_land() {
    let c = content();
    let l = layout("bag_first");
    let mut world =
      WorldSave::create(&l, "world", &at_time(1), c).expect("creates");
    world.save_player(&settled(1)).expect("saves");
    let in_the_way = block_writes(&world);
    world.queue_unloaded(vec![record(c, ChunkPos::new(2, 2), 0)]);
    world.lead_with(&at_time(4), &settled(4));
    world.write_parting(&at_time(5), &settled(5));
    world.set_dimension(DimensionId::Aether);
    assert!(world.wait_until(0).is_err());
    assert_eq!(moment(&world), (4, 4), "the land is refused after them");
    // Every later try writes them again before the land, and never the
    // level and the player of later before it.
    world.write_world(&at_time(9), &settled(9));
    assert!(world.wait_until(0).is_err());
    assert_eq!(moment(&world), (5, 5));
    fs::remove_file(&in_the_way).expect("the file goes");
    world.write_world(&at_time(9), &settled(9));
    world.wait_until(0).expect("there is room again");
    assert_eq!(moment(&world), (9, 9));
    assert!(!world.owes_parting() && !world.holds_other_land());
    // With nothing owed a batch of chunks goes alone.
    world.queue_unloaded(vec![record(c, ChunkPos::new(7, 7), 0)]);
    world.write_queued(usize::MAX);
    world.wait_until(0).expect("writes");
    assert_eq!(moment(&world), (9, 9));
    world.close().expect("closes");
    remove_root(&l);
  }
}
