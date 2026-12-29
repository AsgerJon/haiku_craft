//! Spec checks for haiku_save from cleanroom spec sections 11.1 and
//! 11.5.1 to 11.5.5, written against the public API only.
//!
//! Not covered, because the public API does not expose them: the
//! autosave timer values (11.5.3), the 1 MB overflow threshold and
//! the 128 in-flight write cap (11.5.2), the 13 value kinds and the
//! nesting and memory limits (11.5.5), and the statistics and
//! advancement files (11.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use haiku_content::Content;
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
use haiku_player::GameMode;
use haiku_save::{
  write_atomic, ChunkCapture, ChunkLoad, FileHeader, LevelData, RegionPos,
  SaveError, SaveLayout, VersionCheck, VersionEntry, WorldSave,
};
use haiku_world::{Chunk, Clock, Difficulty, GameRules, Weather};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// World data version (spec 11.1).
const DATA_VERSION: u32 = 5024;

/// Chunks per side of a region (spec 11.5.2).
const REGION_SIDE: i32 = 32;

/// Chunks saved per tick while unloading (spec 11.5.2).
const UNLOAD_PER_TICK: usize = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Scratch folder under the system temp dir, removed on drop.
struct TempRoot {
  path: PathBuf,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TempRoot {
  /// Creates an empty scratch folder named after the test.
  fn new(tag: &str) -> TempRoot {
    let name = format!("haiku_save_spec_{}_{}", tag, std::process::id());
    let path = std::env::temp_dir().join(name);
    match fs::remove_dir_all(&path) {
      Ok(()) => {}
      Err(err) if err.kind() == ErrorKind::NotFound => {}
      Err(err) => {
        eprintln!("cleanup of {} failed: {}", path.display(), err);
      }
    }
    fs::create_dir_all(&path).expect("create scratch folder");
    TempRoot { path }
  }
}

impl Drop for TempRoot {
  fn drop(&mut self) {
    match fs::remove_dir_all(&self.path) {
      Ok(()) => {}
      Err(err) if err.kind() == ErrorKind::NotFound => {}
      Err(err) => {
        eprintln!("cleanup of {} failed: {}", self.path.display(), err);
      }
    }
  }
}

/// Builds a layout whose saves and backups folders live in `root`.
fn layout_in(root: &TempRoot) -> SaveLayout {
  let saves = root.path.join("saves");
  let backups = root.path.join("backups");
  fs::create_dir_all(&saves).expect("create saves folder");
  fs::create_dir_all(&backups).expect("create backups folder");
  SaveLayout::new(saves, backups)
}

/// A level record with plain default values.
fn sample_level(name: &str) -> LevelData {
  LevelData {
    world_name: name.to_string(),
    seed: 1234,
    game_time: 0,
    clock: Clock::new(),
    weather: Weather::new(&mut Rng::new(7)),
    spawn: BlockPos::new(0, 64, 0),
    spawn_angle: 0.0,
    default_game_mode: GameMode::Survival,
    difficulty: Difficulty::Easy,
    difficulty_locked: false,
    commands_allowed: false,
    rules: GameRules::new(),
    last_played_ms: 0,
    created_ms: None,
    version_history: Vec::new(),
    dimension: haiku_core::DimensionId::Overworld,
    portals: Vec::new(),
    strongholds: haiku_save::StrongholdRecord::new(),
    end: haiku_save::EndRecord::default(),
    dream: haiku_save::DreamRecord::default(),
    world_type: haiku_world::WorldType::Normal,
    dragon: haiku_core::DragonRecord::default(),
  }
}

/// An empty chunk at the given chunk coordinates.
fn chunk_at(x: i32, z: i32) -> Chunk {
  let heights = DimensionHeights {
    min_y: -64,
    height: 384,
    logical_height: 384,
  };
  Chunk::new(ChunkPos::new(x, z), heights)
}

/// A capture of an empty chunk at the given coordinates.
fn record_at(x: i32, z: i32) -> ChunkCapture {
  ChunkCapture {
    chunk: chunk_at(x, z),
    block_entities: Vec::new(),
    ticks: Vec::new(),
    game_time: 0,
    entity_blob: Vec::new(),
  }
}

/// Region that holds the chunk at the given coordinates.
fn region_of(x: i32, z: i32) -> RegionPos {
  RegionPos::of(ChunkPos::new(x, z))
}

/// Creates a world folder, panicking on failure.
fn create_world(
  l: &SaveLayout,
  folder: &str,
  level: &LevelData,
) -> WorldSave {
  WorldSave::create(l, folder, level, Content::get()).expect("create world")
}

/// Reopens a world folder and returns its save and level record.
fn reopen_world(l: &SaveLayout, folder: &str) -> (WorldSave, LevelData) {
  let (ws, level, _) =
    WorldSave::open(l, folder, Content::get()).expect("reopen world");
  (ws, level)
}

/// Lock flag of `folder` as the world list reports it.
fn listed_lock(l: &SaveLayout, folder: &str) -> Option<bool> {
  let rows = l.list_worlds().expect("list worlds");
  rows
    .into_iter()
    .filter_map(Result::ok)
    .find(|s| s.folder == folder)
    .map(|s| s.locked)
}

/// Regular files directly inside `dir`.
fn top_level_files(dir: &Path) -> Vec<PathBuf> {
  let mut out = Vec::new();
  for entry in fs::read_dir(dir).expect("read folder") {
    let path = entry.expect("read entry").path();
    if path.is_file() {
      out.push(path);
    }
  }
  out
}

/// Top-level files whose name starts with "level" (record and backup).
fn level_files(dir: &Path) -> Vec<PathBuf> {
  top_level_files(dir)
    .into_iter()
    .filter(|p| {
      let name = match p.file_name().and_then(|n| n.to_str()) {
        Some(name) => name,
        None => panic!("file name missing or not UTF-8: {}", p.display()),
      };
      name.starts_with("level")
    })
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// Spec 11.1: version and compatibility identifiers.

#[test]
fn spec_11_1_version_name_and_id_are_26_3() {
  let v = VersionEntry::current();
  assert_eq!(v.name, "26.3", "spec 11.1 version name");
  assert_eq!(v.id, "26.3", "spec 11.1 version id");
}

#[test]
fn spec_11_1_series_is_main() {
  let v = VersionEntry::current();
  assert_eq!(v.series, "main", "spec 11.1 series");
}

#[test]
fn spec_11_1_stable_flag_is_true() {
  let v = VersionEntry::current();
  assert!(v.stable, "spec 11.1 stable flag must be true");
}

#[test]
fn spec_11_1_world_data_version_is_5024() {
  let v = VersionEntry::current();
  assert_eq!(v.data_version, DATA_VERSION, "spec 11.1 data version");
}

#[test]
fn spec_11_1_saved_headers_stamp_data_version_5024() {
  for magic in [*b"HCLV", *b"HCPL", *b"HCRG"] {
    let h = FileHeader::current(magic);
    assert_eq!(h.magic, magic, "spec 11.1 header magic");
    assert_eq!(h.data_version, DATA_VERSION, "spec 11.1 stamp");
  }
}

#[test]
fn spec_11_1_judge_current_data_version_is_current() {
  let got = VersionCheck::judge(DATA_VERSION, "main");
  assert_eq!(got, VersionCheck::Current, "spec 11.1 current world");
}

#[test]
fn spec_11_1_judge_lower_data_version_is_older() {
  let got = VersionCheck::judge(DATA_VERSION - 1, "main");
  let ok = matches!(&got, VersionCheck::Older { data_version: 5023 });
  assert!(ok, "spec 11.1 older world, got {:?}", got);
}

#[test]
fn spec_11_1_judge_higher_data_version_is_newer() {
  let got = VersionCheck::judge(DATA_VERSION + 1, "main");
  let ok = matches!(&got, VersionCheck::Newer { data_version: 5025 });
  assert!(ok, "spec 11.1 future world, got {:?}", got);
}

#[test]
fn spec_11_1_judge_other_series_is_incompatible() {
  let got = VersionCheck::judge(DATA_VERSION, "snapshot");
  let ok = matches!(&got, VersionCheck::Incompatible { .. });
  assert!(ok, "spec 11.1 other series, got {:?}", got);
}

// Spec 11.5.1: organization of a world.

#[test]
fn spec_11_5_1_world_is_a_folder_under_saves() {
  let root = TempRoot::new("spec_11_5_1_world_is_a_folder");
  let layout = layout_in(&root);
  let dir = layout.world_dir("alpha");
  let ws = create_world(&layout, "alpha", &sample_level("Alpha"));
  assert!(dir.is_dir(), "spec 11.5.1 world must be a folder");
  assert_eq!(ws.dir(), dir.as_path(), "spec 11.5.1 folder location");
  ws.close().expect("close world");
}

#[test]
fn spec_11_5_1_level_record_round_trip() {
  let root = TempRoot::new("spec_11_5_1_level_round_trip");
  let layout = layout_in(&root);
  let mut level = sample_level("Alpha");
  level.spawn = BlockPos::new(5, 70, -9);
  level.default_game_mode = GameMode::Creative;
  level.difficulty = Difficulty::Hard;
  level.commands_allowed = true;
  let mut ws = create_world(&layout, "alpha", &level);
  ws.save_level(&level).expect("save level");
  ws.close().expect("close world");
  let (ws, back) = reopen_world(&layout, "alpha");
  ws.close().expect("close world");
  assert_eq!(back.world_name, "Alpha", "spec 11.5.1 world name");
  assert_eq!(back.seed, 1234, "spec 11.5.1 seed");
  assert_eq!(back.spawn, BlockPos::new(5, 70, -9), "spec 11.5.1 spawn");
  assert_eq!(back.default_game_mode, GameMode::Creative, "spec 11.5.1");
  assert_eq!(back.difficulty, Difficulty::Hard, "spec 11.5.1 difficulty");
  assert!(back.commands_allowed, "spec 11.5.1 commands allowed");
}

#[test]
fn spec_11_5_1_version_history_lists_current_build() {
  let root = TempRoot::new("spec_11_5_1_version_history");
  let layout = layout_in(&root);
  let mut level = sample_level("History");
  level.record_build();
  let mut ws = create_world(&layout, "history", &level);
  ws.save_level(&level).expect("save level");
  ws.close().expect("close world");
  let (ws, back) = reopen_world(&layout, "history");
  ws.close().expect("close world");
  let current = VersionEntry::current();
  let listed = back.version_history.contains(&current);
  assert!(
    listed,
    "spec 11.5.1 version history, got {:?}",
    back.version_history
  );
}

#[test]
fn spec_11_5_1_level_record_keeps_backup_copy() {
  let root = TempRoot::new("spec_11_5_1_level_backup");
  let layout = layout_in(&root);
  let level = sample_level("Epsilon");
  let mut ws = create_world(&layout, "epsilon", &level);
  ws.save_level(&level).expect("first save");
  ws.save_level(&level).expect("second save");
  let dir = ws.dir().to_path_buf();
  ws.close().expect("close world");
  let files = level_files(&dir);
  assert!(
    files.len() >= 2,
    "spec 11.5.1 level record plus backup, found {:?}",
    files
  );
}

#[test]
fn spec_11_5_1_locked_world_refuses_second_open() {
  let root = TempRoot::new("spec_11_5_1_locked_world");
  let layout = layout_in(&root);
  let held = create_world(&layout, "beta", &sample_level("Beta"));
  let refused = WorldSave::open(&layout, "beta", Content::get());
  let is_locked = matches!(&refused, Err(SaveError::WorldLocked(_)));
  assert!(is_locked, "spec 11.5.1 open while locked must fail");
  drop(refused);
  held.close().expect("close world");
  let (ws, _) = reopen_world(&layout, "beta");
  ws.close().expect("close world");
}

#[test]
fn spec_11_5_1_session_lock_shown_while_open() {
  let root = TempRoot::new("spec_11_5_1_lock_listing");
  let layout = layout_in(&root);
  let held = create_world(&layout, "delta", &sample_level("Delta"));
  let while_open = listed_lock(&layout, "delta");
  assert_eq!(while_open, Some(true), "spec 11.5.1 lock while open");
  held.close().expect("close world");
  let after = listed_lock(&layout, "delta");
  assert_eq!(after, Some(false), "spec 11.5.1 lock after close");
}

#[test]
fn spec_11_5_1_backup_goes_to_backups_folder() {
  let root = TempRoot::new("spec_11_5_1_backup_folder");
  let layout = layout_in(&root);
  let ws = create_world(&layout, "gamma", &sample_level("Gamma"));
  ws.close().expect("close world");
  let backup = layout.backup_world("gamma").expect("backup world");
  assert!(
    backup.starts_with(&layout.backups_root),
    "spec 11.5.1 backup must sit in the backups folder, got {:?}",
    backup
  );
  assert!(backup.exists(), "spec 11.5.1 backup must exist on disk");
}

#[test]
fn r606_the_picture_of_a_world_goes_where_its_world_goes() {
  let root = TempRoot::new("r606_picture");
  let layout = layout_in(&root);
  let ws = create_world(&layout, "delta", &sample_level("Delta"));
  // The game writes it while the world is open, and after it has closed.
  let picture = layout.world_dir("delta").join("thumbnail.png");
  write_atomic(&picture, b"picture").expect("write beside the lock");
  assert_eq!(listed_lock(&layout, "delta"), Some(true));
  ws.close().expect("close world");
  assert_eq!(listed_lock(&layout, "delta"), Some(false));
  // A new name keeps the folder, and so the picture.
  let (mut ws, mut level) = reopen_world(&layout, "delta");
  level.world_name = "Epsilon".to_string();
  ws.save_level(&level).expect("save the new name");
  ws.close().expect("close world");
  assert_eq!(fs::read(&picture).expect("read"), b"picture");
  let backup = layout.backup_world("delta").expect("backup world");
  let copy = fs::read(backup.join("thumbnail.png")).expect("read copy");
  assert_eq!(copy, b"picture");
  layout.delete_world("delta").expect("delete world");
  assert!(!picture.exists());
  assert_eq!(listed_lock(&layout, "delta"), None);
}

// Spec 11.5.2: chunk storage.

#[test]
fn spec_11_5_2_region_holds_32_by_32_chunks() {
  for x in 0..REGION_SIDE {
    for z in 0..REGION_SIDE {
      let got = region_of(x, z);
      assert_eq!(got, RegionPos::new(0, 0), "spec 11.5.2 chunk {} {}", x, z);
    }
  }
  assert_eq!(region_of(32, 0), RegionPos::new(1, 0), "spec 11.5.2 east");
  assert_eq!(region_of(0, 32), RegionPos::new(0, 1), "spec 11.5.2 south");
}

#[test]
fn spec_11_5_2_region_grid_covers_negative_chunks() {
  assert_eq!(region_of(-1, -1), RegionPos::new(-1, -1), "spec 11.5.2");
  assert_eq!(region_of(-32, 0), RegionPos::new(-1, 0), "spec 11.5.2");
  assert_eq!(region_of(-33, 0), RegionPos::new(-2, 0), "spec 11.5.2");
}

#[test]
fn spec_11_5_2_one_file_name_per_region() {
  let first = region_of(0, 0).file_name();
  assert_eq!(region_of(31, 31).file_name(), first, "same region");
  assert_ne!(region_of(32, 0).file_name(), first, "next region east");
  assert_ne!(region_of(0, 32).file_name(), first, "next region south");
}

#[test]
fn spec_11_5_2_chunk_survives_close_and_reopen() {
  let root = TempRoot::new("spec_11_5_2_chunk_reopen");
  let layout = layout_in(&root);
  let mut ws = create_world(&layout, "chunks", &sample_level("Chunks"));
  ws.save_chunks(vec![record_at(3, -2)]).expect("save chunk");
  ws.close().expect("close world");
  let (mut ws, _) = reopen_world(&layout, "chunks");
  let got = ws.load_chunk(ChunkPos::new(3, -2), 0).expect("load chunk");
  ws.close().expect("close world");
  match got {
    ChunkLoad::Loaded(loaded) => {
      let want = ChunkPos::new(3, -2);
      assert_eq!(loaded.chunk.pos, want, "spec 11.5.2 chunk position");
    }
    other => panic!("spec 11.5.2 expected Loaded, got {:?}", other),
  }
}

#[test]
fn spec_11_5_2_unload_queue_writes_200_per_tick() {
  let root = TempRoot::new("spec_11_5_2_unload_queue");
  let layout = layout_in(&root);
  let mut ws = create_world(&layout, "queue", &sample_level("Queue"));
  let records: Vec<ChunkCapture> =
    (0..250).map(|i| record_at(i, 0)).collect();
  ws.queue_unloaded(records);
  assert_eq!(ws.queued_len(), 250, "spec 11.5.2 queued before write");
  ws.write_queued(UNLOAD_PER_TICK);
  // The save thread writes them (R585).
  ws.wait_until(0).expect("write one tick");
  assert_eq!(ws.queued_len(), 50, "spec 11.5.2 200 saved per tick");
  ws.close().expect("close world");
}

// Spec 11.5.3: autosave and manual saves.

#[test]
fn spec_11_5_3_close_flushes_queued_chunks() {
  let root = TempRoot::new("spec_11_5_3_close_flush");
  let layout = layout_in(&root);
  let mut ws = create_world(&layout, "flush", &sample_level("Flush"));
  ws.queue_unloaded(vec![record_at(7, 7)]);
  ws.close().expect("close world");
  let (mut ws, _) = reopen_world(&layout, "flush");
  let got = ws.load_chunk(ChunkPos::new(7, 7), 0).expect("load chunk");
  ws.close().expect("close world");
  let saved = matches!(&got, ChunkLoad::Loaded(_));
  assert!(
    saved,
    "spec 11.5.3 shutdown saves before closing: {:?}",
    got
  );
}

// Spec 11.5.5: binary structured data format.
//
// No check here: v1 uses its own binary format (decision R107).
