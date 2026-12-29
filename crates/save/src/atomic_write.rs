//! Temp file then rename writes (Spec 11.5.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Suffix of the temporary file written before a rename (architecture
/// section 7).
const TEMP_SUFFIX: &str = ".tmp";

/// Suffix of the previous copy kept beside a level or player file
/// (architecture section 7, L5291).
const OLD_SUFFIX: &str = "_old";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Replaces the file at `path` with `bytes` in one rename (L5291).
///
/// The bytes go to `<file>.tmp`, which is synced to disk before it is
/// renamed over `path`, so an interrupted save leaves the old copy.
///
/// # Errors
///
/// `Io` when the temporary file cannot be written, synced, or renamed,
/// or when `path` names no file.
pub fn write_atomic(
  path: &Path,
  bytes: &[u8],
) -> Result<(), SaveError> {
  let temp = sibling(path, TEMP_SUFFIX)?;
  write_synced(&temp, bytes)?;
  fs::rename(&temp, path).map_err(|source| SaveError::io(path, source))
}

/// Like `write_atomic`, but first moves the current file to `<file>_old`.
///
/// Level and player files use this, so the previous copy survives as
/// the fallback that a corrupt current file is replaced from (L5291).
/// A missing current file is not an error: it is a first save.
///
/// # Errors
///
/// `Io` as for `write_atomic`, or when the current file cannot be moved
/// aside.
pub(crate) fn write_keeping_old(
  path: &Path,
  bytes: &[u8],
) -> Result<(), SaveError> {
  let temp = sibling(path, TEMP_SUFFIX)?;
  write_synced(&temp, bytes)?;
  let old = sibling(path, OLD_SUFFIX)?;
  match fs::rename(path, &old) {
    Ok(()) => {}
    Err(source) if source.kind() == io::ErrorKind::NotFound => {}
    Err(source) => return Err(SaveError::io(path, source)),
  }
  fs::rename(&temp, path).map_err(|source| SaveError::io(path, source))
}

/// Creates the folder `path` and any missing parents.
///
/// # Errors
///
/// `Io` when the folder cannot be created.
pub(crate) fn make_dir(path: &Path) -> Result<(), SaveError> {
  fs::create_dir_all(path).map_err(|source| SaveError::io(path, source))
}

/// Writes `bytes` to `path` and syncs them to disk before returning.
///
/// When that fails, the partial file is removed, since a full disk is the
/// usual cause and the next try needs the room (R572).
///
/// # Errors
///
/// `Io` when the file cannot be created, written, or synced. The message
/// also says so when the partial file could not be removed.
fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
  let mut file =
    File::create(path).map_err(|source| SaveError::io(path, source))?;
  let written = file.write_all(bytes).and_then(|()| file.sync_all());
  drop(file);
  let Err(source) = written else {
    return Ok(());
  };
  let source = match fs::remove_file(path) {
    Ok(()) => source,
    Err(left) => io::Error::new(
      source.kind(),
      format!("{source}; the partial file stays: {left}"),
    ),
  };
  Err(SaveError::io(path, source))
}

/// The path of `path` with `suffix` appended to its file name.
fn sibling(path: &Path, suffix: &str) -> Result<PathBuf, SaveError> {
  let name = path.file_name().ok_or_else(|| {
    SaveError::io(
      path,
      io::Error::new(io::ErrorKind::InvalidInput, "the path names no file"),
    )
  })?;
  let mut suffixed = name.to_os_string();
  suffixed.push(suffix);
  Ok(path.with_file_name(suffixed))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_save_atomic_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("remove an old scratch folder");
    }
    fs::create_dir_all(&dir).expect("create a scratch folder");
    dir
  }

  #[test]
  fn spec_11_5_6_write_replaces_the_file_and_leaves_no_temp() {
    let dir = scratch("replace");
    let path = dir.join("level.dat");
    write_atomic(&path, b"first").expect("first write");
    write_atomic(&path, b"second").expect("second write");
    assert_eq!(fs::read(&path).expect("read back"), b"second");
    assert!(!dir.join("level.dat.tmp").exists());
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn spec_11_5_6_keeping_old_moves_the_previous_copy_aside() {
    let dir = scratch("keep_old");
    let path = dir.join("level.dat");
    write_keeping_old(&path, b"first").expect("first save");
    assert!(!dir.join("level.dat_old").exists());
    write_keeping_old(&path, b"second").expect("second save");
    assert_eq!(fs::read(&path).expect("current"), b"second");
    assert_eq!(
      fs::read(dir.join("level.dat_old")).expect("previous copy"),
      b"first"
    );
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  /// A write that runs out of room: the temp file is a link to the Linux
  /// device that refuses every byte with "no space left on device".
  #[cfg(target_os = "linux")]
  #[test]
  fn r572_a_failed_write_leaves_the_old_file_and_no_temp() {
    let dir = scratch("full_disk");
    let path = dir.join("level.dat");
    write_atomic(&path, b"first").expect("first write");
    let temp = dir.join("level.dat.tmp");
    std::os::unix::fs::symlink("/dev/full", &temp).expect("links");
    let err = write_atomic(&path, b"second").expect_err("no room");
    assert!(matches!(err, SaveError::Io { .. }), "{err}");
    assert!(fs::symlink_metadata(&temp).is_err(), "the temp file stays");
    assert_eq!(fs::read(&path).expect("read back"), b"first");
    write_atomic(&path, b"second").expect("the next try has room");
    assert_eq!(fs::read(&path).expect("read back"), b"second");
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn writing_to_a_missing_folder_is_an_io_error() {
    let dir = scratch("missing");
    let path = dir.join("absent").join("level.dat");
    let err = write_atomic(&path, b"x").expect_err("no folder");
    assert!(matches!(err, SaveError::Io { .. }));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }
}
