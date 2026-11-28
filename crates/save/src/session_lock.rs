//! SessionLock: the world lock file (Spec 11.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs::{File, OpenOptions, TryLockError};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lock file in each world folder (L5251, architecture section 7).
pub const SESSION_LOCK_FILE: &str = "session.lock";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An exclusive lock on one world folder while a session has it open.
///
/// The lock belongs to the open file. Dropping this value closes the
/// file and so releases the lock; `release` does the same and reports
/// an unlock failure. The OS releases the lock when the process exits,
/// even after a crash (R1). Derives `Debug` only: it holds a file.
#[derive(Debug)]
pub struct SessionLock {
  /// The locked lock file; the lock lasts while it stays open.
  file: File,
  /// The path of the lock file, for errors.
  path: PathBuf,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SessionLock {
  /// Locks the world folder `world_dir` for this process.
  ///
  /// Creates `session.lock` if it is missing.
  ///
  /// # Errors
  ///
  /// `WorldLocked` when another open already holds the lock. `Io` when
  /// the lock file cannot be opened or locked.
  pub fn acquire(world_dir: &Path) -> Result<SessionLock, SaveError> {
    let path = world_dir.join(SESSION_LOCK_FILE);
    let file = OpenOptions::new()
      .read(true)
      .write(true)
      .create(true)
      .truncate(false)
      .open(&path)
      .map_err(|source| SaveError::io(&path, source))?;
    match file.try_lock() {
      Ok(()) => Ok(SessionLock { file, path }),
      Err(TryLockError::WouldBlock) => {
        Err(SaveError::WorldLocked(world_dir.to_path_buf()))
      }
      Err(TryLockError::Error(source)) => Err(SaveError::io(&path, source)),
    }
  }

  /// Releases the lock now, reporting a failure to unlock.
  ///
  /// # Errors
  ///
  /// `Io` when the operating system refuses the unlock. The file is
  /// closed either way, which releases the lock.
  pub fn release(self) -> Result<(), SaveError> {
    self
      .file
      .unlock()
      .map_err(|source| SaveError::io(&self.path, source))
  }

  /// Whether another open holds the lock of `world_dir`.
  ///
  /// The probe takes the lock and releases it again, so it never
  /// blocks a session. A folder with no lock file is not held, and the
  /// probe does not create the file.
  ///
  /// # Errors
  ///
  /// `Io` when the lock file exists but cannot be opened or probed.
  pub fn is_held(world_dir: &Path) -> Result<bool, SaveError> {
    let path = world_dir.join(SESSION_LOCK_FILE);
    let file = match OpenOptions::new().read(true).open(&path) {
      Ok(file) => file,
      Err(source) if source.kind() == ErrorKind::NotFound => {
        return Ok(false);
      }
      Err(source) => return Err(SaveError::io(&path, source)),
    };
    match file.try_lock() {
      Ok(()) => {
        file
          .unlock()
          .map_err(|source| SaveError::io(&path, source))?;
        Ok(false)
      }
      Err(TryLockError::WouldBlock) => Ok(true),
      Err(TryLockError::Error(source)) => Err(SaveError::io(&path, source)),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::fs;

  fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_save_lock_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("remove an old scratch folder");
    }
    fs::create_dir_all(&dir).expect("create a scratch folder");
    dir
  }

  #[test]
  fn spec_11_5_1_second_open_of_a_locked_world_fails() {
    let dir = scratch("second_open");
    let first = SessionLock::acquire(&dir).expect("first lock");
    let err = SessionLock::acquire(&dir).expect_err("second lock");
    assert!(matches!(err, SaveError::WorldLocked(_)));
    drop(first);
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn spec_11_5_1_dropping_the_lock_frees_the_world() {
    let dir = scratch("drop_frees");
    let first = SessionLock::acquire(&dir).expect("first lock");
    drop(first);
    SessionLock::acquire(&dir).expect("lock is free after drop");
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn release_frees_the_world_and_reports_nothing() {
    let dir = scratch("release");
    let held = SessionLock::acquire(&dir).expect("lock");
    held.release().expect("unlock succeeds");
    SessionLock::acquire(&dir).expect("lock is free after release");
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn probe_sees_an_open_lock_and_leaves_it_free_after() {
    let dir = scratch("probe");
    assert!(!SessionLock::is_held(&dir).expect("probe, no file yet"));
    assert!(!dir.join(SESSION_LOCK_FILE).exists());
    let held = SessionLock::acquire(&dir).expect("lock");
    assert!(SessionLock::is_held(&dir).expect("probe while held"));
    drop(held);
    assert!(!SessionLock::is_held(&dir).expect("probe after drop"));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }
}
