//! WorldSave: one open world folder (Spec 11.5.1, 11.5.2, 11.5.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use haiku_content::{Content, ContentCodec, DecodeContext};
use haiku_core::{BinReader, BinWriter, ChunkPos, Codec, DimensionId};
use haiku_player::Player;

use crate::atomic_write::write_keeping_old;
use crate::chunk_load::ChunkLoad;
use crate::chunk_record::ChunkRecord;
use crate::file_header::{
  open_payload, seal_payload, FileHeader, MAGIC_LEVEL, MAGIC_PLAYER,
};
use crate::level_data::LevelData;
use crate::region_file::{quarantine_beside, RegionFile};
use crate::region_pos::RegionPos;
use crate::save_error::SaveError;
use crate::save_layout::{SaveLayout, LEVEL_FILE, LEVEL_OLD_FILE};
use crate::session_lock::SessionLock;
use crate::version_check::VersionCheck;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of player files (architecture section 7).
const PLAYER_DIR: &str = "players";

/// The player file of the single player (architecture section 7).
const PLAYER_FILE: &str = "player.dat";

/// The folder of region files under a dimension's folder (architecture
/// section 7). The dimension folders are `DimensionId::folder` (R249).
const REGION_DIR: &str = "region";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One open world folder, holding its session lock (Spec 11.5.1).
///
/// The unload queue keeps records of chunks that left the simulation.
/// A queued position is served from its record and never read from
/// disk (R47). Damaged files are set aside or quarantined, and each
/// event is reported through `take_notices` (Spec 11.5.6, R50, R54).
#[derive(Debug)]
pub struct WorldSave {
  dir: PathBuf,
  content: &'static Content,
  // Holds the session lock until the world is dropped or closed.
  lock: SessionLock,
  queue: VecDeque<ChunkRecord>,
  notices: Vec<String>,
  // The dimension whose chunks are read and written (R249).
  dimension: DimensionId,
}

/// Records to write, as `(chunk index, payload)` pairs grouped by the
/// region they belong to, keyed by region `(x, z)`.
type RegionBatch<'a> = BTreeMap<(i32, i32), Vec<(usize, &'a [u8])>>;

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
    make_dir(&region_dir(&dir, DimensionId::Overworld))?;
    let lock = SessionLock::acquire(&dir)?;
    let mut world = WorldSave {
      dir,
      content: c,
      lock,
      queue: VecDeque::new(),
      notices: Vec::new(),
      dimension: DimensionId::Overworld,
    };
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
    let world = WorldSave {
      dir,
      content: c,
      lock,
      queue: VecDeque::new(),
      notices,
      dimension: DimensionId::Overworld,
    };
    Ok((world, level, check))
  }

  /// The world folder.
  pub fn dir(&self) -> &Path {
    &self.dir
  }

  /// The dimension whose chunks this save reads and writes (R249).
  pub fn dimension(&self) -> DimensionId {
    self.dimension
  }

  /// Makes chunk reads and writes go to `dimension`'s folder (R249).
  ///
  /// # Panics
  ///
  /// When records are still queued: they belong to the old dimension,
  /// so the caller writes them first.
  pub fn set_dimension(&mut self, dimension: DimensionId) {
    assert!(
      self.queue.is_empty(),
      "{} queued chunk records would change dimension",
      self.queue.len()
    );
    self.dimension = dimension;
  }

  /// Writes the level settings, keeping the previous copy as `_old`.
  ///
  /// This build is recorded in the version history first, so a level
  /// written here always opens again (Spec 11.1, 11.9, architecture
  /// section 7).
  ///
  /// # Errors
  ///
  /// `Io` when a file cannot be moved or written.
  pub fn save_level(&mut self, level: &LevelData) -> Result<(), SaveError> {
    let mut recorded = level.clone();
    recorded.record_build();
    let payload = encode_payload(&recorded);
    write_framed(&self.dir.join(LEVEL_FILE), MAGIC_LEVEL, &payload)
  }

  /// Writes the player record, keeping the previous copy as `_old`.
  ///
  /// # Errors
  ///
  /// `Io` when a file cannot be moved or written.
  pub fn save_player(&mut self, p: &Player) -> Result<(), SaveError> {
    let mut w = BinWriter::new();
    ContentCodec::encode(p, &mut w, self.content);
    let player_dir = self.dir.join(PLAYER_DIR);
    make_dir(&player_dir)?;
    let file = player_dir.join(PLAYER_FILE);
    write_framed(&file, MAGIC_PLAYER, &w.into_bytes())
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
    Ok(Some(loaded))
  }

  /// Writes `records`, and every queued record, then empties the queue.
  ///
  /// A record replaces a queued one at the same position.
  ///
  /// # Panics
  ///
  /// When the system clock is before 1970 or after 2106.
  ///
  /// # Errors
  ///
  /// `Io` when a region file cannot be read or written. Records already
  /// written stay written, and the queue is kept.
  pub fn save_chunks(
    &mut self,
    records: Vec<ChunkRecord>,
  ) -> Result<(), SaveError> {
    let mut batch: BTreeMap<(i32, i32), &ChunkRecord> = BTreeMap::new();
    for queued in &self.queue {
      batch.insert((queued.pos.x, queued.pos.z), queued);
    }
    for record in &records {
      batch.insert((record.pos.x, record.pos.z), record);
    }
    let batch: Vec<&ChunkRecord> = batch.into_values().collect();
    let dir = region_dir(&self.dir, self.dimension);
    write_regions(&dir, &mut self.notices, batch)?;
    self.queue.clear();
    Ok(())
  }

  /// Queues the records of chunks that left the simulation (R47).
  ///
  /// A record for a position already queued replaces it.
  pub fn queue_unloaded(&mut self, records: Vec<ChunkRecord>) {
    for record in records {
      if let Some(at) = self
        .queue
        .iter()
        .position(|queued| queued.pos == record.pos)
      {
        self.queue.remove(at);
      }
      self.queue.push_back(record);
    }
  }

  /// The number of records waiting in the unload queue.
  pub fn queued_len(&self) -> usize {
    self.queue.len()
  }

  /// Writes up to `max` queued records, the oldest first.
  ///
  /// # Panics
  ///
  /// When the system clock is before 1970 or after 2106.
  ///
  /// # Errors
  ///
  /// `Io` when a region file cannot be read or written. Records not yet
  /// written stay queued.
  pub fn write_queued(&mut self, max: usize) -> Result<(), SaveError> {
    let take = max.min(self.queue.len());
    let batch: Vec<&ChunkRecord> = self.queue.iter().take(take).collect();
    let dir = region_dir(&self.dir, self.dimension);
    write_regions(&dir, &mut self.notices, batch)?;
    self.queue.drain(..take);
    Ok(())
  }

  /// Reads the chunk at `pos` for loading at `game_time`.
  ///
  /// A queued position is decoded from its record, which leaves the
  /// queue, and comes back dirty; it is never read from disk (R47). A
  /// bad record is quarantined and a bad region is set aside, and both
  /// leave the chunk `Missing` or quarantined, never an error (R54).
  ///
  /// # Errors
  ///
  /// `Io` for read failures, and `Codec` when a queued record does not
  /// decode, which means the in-memory record is broken.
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
    let dir = region_dir(&self.dir, self.dimension);
    let path = region_path(&dir, RegionPos::of(pos));
    if let Some(at) = self.queue.iter().position(|q| q.pos == pos) {
      let record =
        self.queue.remove(at).expect("the position was just found");
      let mut loaded = record
        .decode(game_time, self.content)
        .map_err(|source| SaveError::codec(&path, source))?;
      loaded.chunk.dirty = true;
      return Ok(ChunkLoad::Loaded(Box::new(loaded)));
    }
    let Some(region) = open_region(&path, &mut self.notices)? else {
      return Ok(ChunkLoad::Missing);
    };
    let index = RegionFile::index_of(pos);
    let Some(bytes) = region.payload(index)? else {
      return Ok(ChunkLoad::Missing);
    };
    let record = ChunkRecord::from_bytes(pos, bytes);
    let reason = match region.check_payload(index, record.payload()) {
      Err(reason) => reason,
      Ok(()) => match record.decode(game_time, self.content) {
        Ok(loaded) => return Ok(ChunkLoad::Loaded(Box::new(loaded))),
        Err(source) => source.to_string(),
      },
    };
    let kept = region.quarantine(pos, &reason, record.payload())?;
    Ok(ChunkLoad::Quarantined { kept, reason })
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
    let dir = region_dir(&self.dir, self.dimension);
    // A chunk served from the unload queue may have no region yet.
    make_dir(&dir)?;
    let path = region_path(&dir, RegionPos::of(pos));
    quarantine_beside(&path, pos, &format!("entities: {reason}"), blob)
  }

  /// The notices raised since the last call, such as fallbacks and set
  /// aside files, for chat and the log.
  pub fn take_notices(&mut self) -> Vec<String> {
    std::mem::take(&mut self.notices)
  }

  /// Writes any record still queued, then releases the lock.
  ///
  /// # Panics
  ///
  /// When the system clock is before 1970 or after 2106.
  ///
  /// # Errors
  ///
  /// `Io` when a region file cannot be written or the lock cannot be
  /// released. The lock is released in either case.
  pub fn close(mut self) -> Result<(), SaveError> {
    self.save_chunks(Vec::new())?;
    self.lock.release()
  }
}

/// Writes `records` into their region files, one rewrite per region.
///
/// The caller orders `records` so that a newer record for a position
/// comes after an older one.
///
/// # Errors
///
/// `Io` when a region file cannot be read or written.
fn write_regions(
  regions_dir: &Path,
  notices: &mut Vec<String>,
  records: Vec<&ChunkRecord>,
) -> Result<(), SaveError> {
  let mut regions: RegionBatch<'_> = BTreeMap::new();
  for record in records {
    let region = RegionPos::of(record.pos);
    regions
      .entry((region.x, region.z))
      .or_default()
      .push((RegionFile::index_of(record.pos), record.payload()));
  }
  let written = now_secs();
  for ((x, z), fresh) in regions {
    make_dir(regions_dir)?;
    let file = region_path(regions_dir, RegionPos { x, z });
    let existing = open_region(&file, notices)?;
    RegionFile::write(&file, existing.as_ref(), &fresh, written)?;
  }
  Ok(())
}

/// The folder of `dimension`'s region files under the world folder
/// `dir` (architecture section 7, R249).
fn region_dir(dir: &Path, dimension: DimensionId) -> PathBuf {
  dir.join(dimension.folder()).join(REGION_DIR)
}

/// The region file of `region` in the region folder `regions_dir`.
fn region_path(regions_dir: &Path, region: RegionPos) -> PathBuf {
  regions_dir.join(region.file_name())
}

/// Reads a region file. A damaged one is set aside, with a notice, and
/// reads as `None`, so its chunks load as missing (R54).
///
/// # Errors
///
/// `Io` for read failures and for a failed rename.
fn open_region(
  path: &Path,
  notices: &mut Vec<String>,
) -> Result<Option<RegionFile>, SaveError> {
  match RegionFile::read(path) {
    Ok(region) => Ok(region),
    Err(SaveError::Corrupt { path: bad, reason }) => {
      let kept = RegionFile::set_aside(&bad)?;
      notices.push(format!(
        "region {} was damaged ({reason}); moved to {}",
        bad.display(),
        kept.display()
      ));
      Ok(None)
    }
    Err(e) => Err(e),
  }
}

/// Writes a framed file atomically, keeping the previous copy as `_old`.
///
/// The frame is the header, the payload, and its checksum
/// (architecture section 7). The swap follows Spec 11.5.6.
///
/// # Errors
///
/// `Io` when a file cannot be moved or written.
fn write_framed(
  path: &Path,
  magic: [u8; 4],
  payload: &[u8],
) -> Result<(), SaveError> {
  write_keeping_old(path, &seal_payload(magic, payload))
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

/// Creates `path` and any missing parents.
///
/// # Errors
///
/// `Io` when the folder cannot be created.
fn make_dir(path: &Path) -> Result<(), SaveError> {
  fs::create_dir_all(path).map_err(|s| SaveError::io(path, s))
}

/// The current Unix time in whole seconds, as region slots record it.
///
/// # Panics
///
/// When the system clock is before 1970 or after 2106.
fn now_secs() -> u32 {
  let secs = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("the system clock is after 1970")
    .as_secs();
  u32::try_from(secs).expect("the time fits in a u32 until 2106")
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
    }
  }

  /// A record of a chunk with one stone block at local (1, 60, 1).
  fn record(
    c: &'static Content,
    pos: ChunkPos,
    game_time: u64,
  ) -> ChunkRecord {
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.set_raw(1, 60, 1, stone, c);
    ChunkRecord::capture(&chunk, &[], &[], game_time, Vec::new(), c)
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
    let nether = l.world_dir("world").join("the_nether").join(REGION_DIR);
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
  #[should_panic(expected = "queued chunk records would change dimension")]
  fn r249_queued_records_must_be_written_before_a_switch() {
    let c = content();
    let l = layout("switch");
    let mut world =
      WorldSave::create(&l, "world", &level("Q"), c).expect("creates");
    world.queue_unloaded(vec![record(c, ChunkPos::new(1, 1), 5)]);
    world.set_dimension(DimensionId::Nether);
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
      .join(REGION_DIR)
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
}
