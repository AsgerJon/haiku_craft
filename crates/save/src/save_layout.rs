//! SaveLayout: the saves root, backups, and world folders (Spec 11.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use haiku_core::{BinReader, Codec};

use crate::file_header::{open_payload, FileHeader, MAGIC_LEVEL};
use crate::level_data::LevelData;
use crate::save_error::SaveError;
use crate::session_lock::{SessionLock, SESSION_LOCK_FILE};
use crate::version_check::VersionCheck;
use crate::world_summary::WorldSummary;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name a blank world name becomes (L342).
pub const DEFAULT_WORLD_NAME: &str = "New World";

/// The level settings file in a world folder (architecture section 7).
pub const LEVEL_FILE: &str = "level.dat";

/// The previous copy of the level settings (architecture section 7).
pub const LEVEL_OLD_FILE: &str = "level.dat_old";

/// Characters that a world folder name may not hold (architecture
/// section 7).
const UNSAFE_CHARS: [char; 9] =
  ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the saves and backups live, and how world folders are named.
///
/// Derives `Clone, Debug, PartialEq, Eq`: it holds only paths.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveLayout {
  /// The folder that holds one folder per world.
  pub saves_root: PathBuf,
  /// The folder that "Make Backup" copies worlds into.
  pub backups_root: PathBuf,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SaveLayout {
  /// A layout over the given saves and backups folders.
  pub fn new(saves_root: PathBuf, backups_root: PathBuf) -> SaveLayout {
    SaveLayout {
      saves_root,
      backups_root,
    }
  }

  /// The folder of world `folder` inside the saves root.
  pub fn world_dir(&self, folder: &str) -> PathBuf {
    self.saves_root.join(folder)
  }

  /// A folder name for a new world called `world_name` (L342).
  ///
  /// Characters a file name may not hold become `_`, trailing dots and
  /// spaces are dropped, and a blank result becomes "New World". Then
  /// " (1)", " (2)", and so on are appended until no folder of that
  /// name exists in the saves root. A folder that exists but cannot be
  /// inspected counts as free; `WorldSave::create` then refuses the
  /// name with `AlreadyExists` or `Io`.
  ///
  /// # Panics
  ///
  /// When more than `u32::MAX` folders already share one name, which
  /// cannot happen on a real disk.
  pub fn unique_folder(&self, world_name: &str) -> String {
    let base = safe_folder_name(world_name);
    if !self.saves_root.join(&base).exists() {
      return base;
    }
    let mut copy: u32 = 1;
    loop {
      let candidate = format!("{base} ({copy})");
      if !self.saves_root.join(&candidate).exists() {
        return candidate;
      }
      copy = copy
        .checked_add(1)
        .expect("fewer than u32::MAX folders share one world name");
    }
  }

  /// Lists every world folder, one result per folder (L5442).
  ///
  /// Worlds come sorted by folder name. An entry of the saves root that
  /// cannot be read comes after them. A folder whose level settings
  /// cannot be read, because neither `level.dat` nor `level.dat_old`
  /// validates, is an `Err` entry that names its path, and the other
  /// worlds still list. Files in the saves root are skipped. A saves
  /// root that does not exist yet holds no worlds, so the list is
  /// empty.
  ///
  /// # Errors
  ///
  /// `Io` only when the saves root exists but cannot be read.
  pub fn list_worlds(
    &self,
  ) -> Result<Vec<Result<WorldSummary, SaveError>>, SaveError> {
    let entries = match fs::read_dir(&self.saves_root) {
      Ok(entries) => entries,
      Err(source) if source.kind() == io::ErrorKind::NotFound => {
        return Ok(Vec::new());
      }
      Err(source) => {
        return Err(SaveError::io(&self.saves_root, source));
      }
    };
    let mut worlds: Vec<(String, PathBuf)> = Vec::new();
    let mut failures: Vec<SaveError> = Vec::new();
    for entry in entries {
      let entry = match entry {
        Ok(entry) => entry,
        Err(source) => {
          failures.push(SaveError::io(&self.saves_root, source));
          continue;
        }
      };
      let path = entry.path();
      match entry.file_type() {
        Ok(kind) if kind.is_dir() => {}
        Ok(_) => continue,
        Err(source) => {
          failures.push(SaveError::io(&path, source));
          continue;
        }
      }
      match entry.file_name().into_string() {
        Ok(folder) => worlds.push((folder, path)),
        Err(name) => failures.push(SaveError::Corrupt {
          path,
          reason: format!("folder name {name:?} is not UTF-8"),
        }),
      }
    }
    worlds.sort();
    let mut summaries: Vec<Result<WorldSummary, SaveError>> = worlds
      .iter()
      .map(|(folder, dir)| summarize(folder, dir))
      .collect();
    summaries.extend(failures.into_iter().map(Err));
    Ok(summaries)
  }

  /// Deletes world folder `folder` and everything in it (L5442).
  ///
  /// The world must not be open in another running game. The check and
  /// the removal are two steps, so a game that opens the world in
  /// between is not stopped.
  ///
  /// # Errors
  ///
  /// `NotFound` when the folder does not exist or `folder` is not a
  /// folder name. `WorldLocked` when another game holds the world.
  /// `Io` when a file cannot be removed.
  pub fn delete_world(&self, folder: &str) -> Result<(), SaveError> {
    let dir = self.existing_world_dir(folder)?;
    if SessionLock::is_held(&dir)? {
      return Err(SaveError::WorldLocked(dir));
    }
    fs::remove_dir_all(&dir).map_err(|source| SaveError::io(&dir, source))
  }

  /// Copies world folder `folder` into the backups root (architecture
  /// section 7, L5442).
  ///
  /// The copy is named `<folder>_<unix_ms>`, with the stamp moved on
  /// until the name is free, and its path is returned. The session
  /// lock file is not copied. The caller saves the world first, since
  /// the copy reads the files as they are on disk.
  ///
  /// # Errors
  ///
  /// `NotFound` and `WorldLocked` as for `delete_world`. `Io` when the
  /// copy cannot be made, including a file that is neither a regular
  /// file nor a folder.
  pub fn backup_world(&self, folder: &str) -> Result<PathBuf, SaveError> {
    let source = self.existing_world_dir(folder)?;
    if SessionLock::is_held(&source)? {
      return Err(SaveError::WorldLocked(source));
    }
    fs::create_dir_all(&self.backups_root)
      .map_err(|error| SaveError::io(&self.backups_root, error))?;
    let mut stamp = unix_millis()
      .map_err(|error| SaveError::io(&self.backups_root, error))?;
    let target = loop {
      let candidate = self.backups_root.join(format!("{folder}_{stamp}"));
      match fs::create_dir(&candidate) {
        Ok(()) => break candidate,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
          stamp += 1;
        }
        Err(error) => return Err(SaveError::io(&candidate, error)),
      }
    };
    copy_tree(&source, &target)?;
    Ok(target)
  }

  /// The world folder `folder`, checked to exist as a folder.
  fn existing_world_dir(&self, folder: &str) -> Result<PathBuf, SaveError> {
    let dir = self.world_dir(folder);
    if !is_folder_name(folder) {
      return Err(SaveError::NotFound(dir));
    }
    match fs::metadata(&dir) {
      Ok(meta) if meta.is_dir() => Ok(dir),
      Ok(_) => Err(SaveError::NotFound(dir)),
      Err(source) if source.kind() == io::ErrorKind::NotFound => {
        Err(SaveError::NotFound(dir))
      }
      Err(source) => Err(SaveError::io(&dir, source)),
    }
  }
}

/// A world folder name made safe for Windows and Unix file names
/// (architecture section 7, L342). Device names such as CON are not
/// special-cased.
fn safe_folder_name(world_name: &str) -> String {
  let cleaned: String = world_name
    .trim()
    .chars()
    .map(|c| {
      if UNSAFE_CHARS.contains(&c) || c.is_control() {
        '_'
      } else {
        c
      }
    })
    .collect();
  let trimmed = cleaned.trim_end_matches(['.', ' ']);
  if trimmed.is_empty() {
    DEFAULT_WORLD_NAME.to_string()
  } else {
    trimmed.to_string()
  }
}

/// Whether `folder` is a single file name that stays inside the saves
/// root.
fn is_folder_name(folder: &str) -> bool {
  !folder.is_empty()
    && folder != "."
    && folder != ".."
    && !folder.contains(['/', '\\'])
}

/// The current time in Unix milliseconds.
fn unix_millis() -> io::Result<u64> {
  let elapsed = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_err(io::Error::other)?;
  u64::try_from(elapsed.as_millis()).map_err(io::Error::other)
}

/// Copies the files and folders of `from` into `to`, minus the lock.
fn copy_tree(from: &Path, to: &Path) -> Result<(), SaveError> {
  let entries = fs::read_dir(from).map_err(|e| SaveError::io(from, e))?;
  for entry in entries {
    let entry = entry.map_err(|e| SaveError::io(from, e))?;
    let name = entry.file_name();
    if name.as_os_str() == OsStr::new(SESSION_LOCK_FILE) {
      continue;
    }
    let src = entry.path();
    let dst = to.join(&name);
    let kind = entry.file_type().map_err(|e| SaveError::io(&src, e))?;
    if kind.is_dir() {
      fs::create_dir(&dst).map_err(|e| SaveError::io(&dst, e))?;
      copy_tree(&src, &dst)?;
    } else if kind.is_file() {
      fs::copy(&src, &dst).map_err(|e| SaveError::io(&src, e))?;
    } else {
      let reason = io::Error::new(
        io::ErrorKind::InvalidInput,
        "neither a regular file nor a folder",
      );
      return Err(SaveError::io(&src, reason));
    }
  }
  Ok(())
}

/// Reads a world's level settings, falling back to `level.dat_old`.
///
/// Returns the path that was read, its header, and the decoded level.
/// When `level.dat` does not validate, `level.dat_old` is read instead
/// (architecture section 7). If that fails too, the error for
/// `level.dat` is returned, since that is the file the game reads
/// first.
fn read_level(
  world_dir: &Path,
) -> Result<(PathBuf, FileHeader, LevelData), SaveError> {
  let primary = world_dir.join(LEVEL_FILE);
  match read_level_file(&primary) {
    Ok((header, level)) => Ok((primary, header, level)),
    Err(primary_error) => {
      let previous = world_dir.join(LEVEL_OLD_FILE);
      let (header, level) =
        read_level_file(&previous).map_err(|_| primary_error)?;
      Ok((previous, header, level))
    }
  }
}

/// Reads and decodes one level settings file.
fn read_level_file(
  path: &Path,
) -> Result<(FileHeader, LevelData), SaveError> {
  let bytes =
    fs::read(path).map_err(|source| SaveError::io(path, source))?;
  let (header, payload) = open_payload(path, &bytes, MAGIC_LEVEL)?;
  let mut reader = BinReader::new(payload);
  let level = LevelData::decode(&mut reader)
    .map_err(|source| SaveError::codec(path, source))?;
  reader
    .finish()
    .map_err(|source| SaveError::codec(path, source))?;
  Ok((header, level))
}

/// Builds the list entry for the world in `world_dir`.
///
/// The version comes from the header's data version and the series of
/// the last `version_history` row. A world with no history row has no
/// series, so it is `Corrupt`.
fn summarize(
  folder: &str,
  world_dir: &Path,
) -> Result<WorldSummary, SaveError> {
  let (path, header, level) = read_level(world_dir)?;
  let series = match level.version_history.last() {
    Some(row) => row.series.as_str(),
    None => {
      return Err(SaveError::Corrupt {
        path,
        reason: "the version history is empty".to_string(),
      });
    }
  };
  let version = VersionCheck::judge(header.data_version, series);
  let locked = SessionLock::is_held(world_dir)?;
  Ok(WorldSummary {
    folder: folder.to_string(),
    name: level.world_name,
    last_played_ms: level.last_played_ms,
    created_ms: level.created_ms,
    played_ticks: level.game_time,
    difficulty: level.difficulty,
    changed_rules: level.rules.changed(),
    game_mode: level.default_game_mode,
    commands_allowed: level.commands_allowed,
    version,
    locked,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A fresh scratch layout under the OS temp folder.
  fn layout(name: &str) -> SaveLayout {
    let root = std::env::temp_dir()
      .join(format!("haiku_save_layout_{}_{name}", std::process::id()));
    if root.exists() {
      fs::remove_dir_all(&root).expect("remove an old scratch folder");
    }
    SaveLayout::new(root.join("saves"), root.join("backups"))
  }

  fn make_dir(path: &Path) {
    fs::create_dir_all(path).expect("create a test folder");
  }

  /// Removes the scratch root that `layout` made, if a test made it.
  fn remove_root(l: &SaveLayout) {
    let root = l.saves_root.parent().expect("the saves root has a parent");
    if root.exists() {
      fs::remove_dir_all(root).expect("removes the test folder");
    }
  }

  #[test]
  fn spec_1_10_1_unique_folder_numbers_later_copies() {
    let l = layout("unique");
    make_dir(&l.saves_root);
    assert_eq!(l.unique_folder("New World"), "New World");
    make_dir(&l.world_dir("New World"));
    assert_eq!(l.unique_folder("New World"), "New World (1)");
    make_dir(&l.world_dir("New World (1)"));
    assert_eq!(l.unique_folder("New World"), "New World (2)");
    remove_root(&l);
  }

  #[test]
  fn spec_1_10_1_blank_name_becomes_the_default_name() {
    let l = layout("blank");
    assert_eq!(l.unique_folder("   "), "New World");
    assert_eq!(l.unique_folder(".."), "New World");
    remove_root(&l);
  }

  #[test]
  fn unique_folder_replaces_reserved_characters() {
    let l = layout("reserved");
    assert_eq!(l.unique_folder("a/b:c? "), "a_b_c_");
    assert_eq!(l.unique_folder("Trailing."), "Trailing");
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_1_missing_saves_root_lists_no_worlds() {
    let l = layout("no_root");
    let listed = l.list_worlds().expect("a missing root is not an error");
    assert!(listed.is_empty());
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_1_folder_without_level_is_one_err_entry() {
    let l = layout("broken");
    make_dir(&l.world_dir("Broken"));
    fs::write(l.saves_root.join("notes.txt"), b"x").expect("write a file");
    let listed = l.list_worlds().expect("the root can be read");
    assert_eq!(listed.len(), 1);
    assert!(matches!(
      &listed[0],
      Err(SaveError::Io { path, .. }) if path.ends_with("level.dat")
    ));
    remove_root(&l);
  }

  #[test]
  fn delete_world_rejects_names_outside_the_saves_root() {
    let l = layout("escape");
    make_dir(&l.saves_root);
    let err = l.delete_world("../escape").expect_err("not a folder name");
    assert!(matches!(err, SaveError::NotFound(_)));
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_1_delete_removes_the_world_folder() {
    let l = layout("delete");
    make_dir(&l.world_dir("Gone"));
    fs::write(l.world_dir("Gone").join("level.dat"), b"x")
      .expect("write a file");
    l.delete_world("Gone").expect("delete succeeds");
    assert!(!l.world_dir("Gone").exists());
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_1_backup_copies_every_file_but_the_lock() {
    let l = layout("backup");
    let world = l.world_dir("Mine");
    make_dir(&world.join("players"));
    fs::write(world.join("level.dat"), b"level").expect("write level");
    fs::write(world.join("players").join("player.dat"), b"p")
      .expect("write player");
    fs::write(world.join(SESSION_LOCK_FILE), b"").expect("write lock file");
    let copy = l.backup_world("Mine").expect("backup succeeds");
    assert!(copy.starts_with(&l.backups_root));
    assert_eq!(fs::read(copy.join("level.dat")).expect("copy"), b"level");
    assert!(copy.join("players").join("player.dat").is_file());
    assert!(!copy.join(SESSION_LOCK_FILE).exists());
    remove_root(&l);
  }

  #[test]
  fn spec_11_5_1_a_locked_world_cannot_be_backed_up() {
    let l = layout("locked_backup");
    let world = l.world_dir("Open");
    make_dir(&world);
    let held = SessionLock::acquire(&world).expect("lock the world");
    let err = l.backup_world("Open").expect_err("world is open");
    assert!(matches!(err, SaveError::WorldLocked(_)));
    held.release().expect("unlock");
    remove_root(&l);
  }
}
