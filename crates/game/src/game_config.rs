//! GameConfig: folders and thread counts.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use crate::chunk_loader::ChunkLoader;
use crate::game_error::GameError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of world folders under the game folder (architecture
/// section 7).
const SAVES_DIR: &str = "saves";

/// The folder of backup copies under the game folder (architecture
/// section 7).
const BACKUPS_DIR: &str = "backups";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Folders and thread counts of one running game (architecture 3.10).
///
/// The window layout puts saves and backups under `game_dir`; headless
/// runs may point them elsewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct GameConfig {
  /// The game folder: `options.txt`, screenshots, and the saves.
  pub game_dir: PathBuf,
  /// The folder that holds one folder per world.
  pub saves_dir: PathBuf,
  /// The folder that holds "Make Backup" copies (Spec 12.2.3).
  pub backups_dir: PathBuf,
  /// Terrain worker threads, at least 1 (architecture 6).
  pub gen_threads: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GameConfig {
  /// The window-mode layout under `game_dir` (architecture section 7).
  pub fn in_game_dir(game_dir: PathBuf, gen_threads: usize) -> GameConfig {
    let saves_dir = game_dir.join(SAVES_DIR);
    let backups_dir = game_dir.join(BACKUPS_DIR);
    GameConfig {
      game_dir,
      saves_dir,
      backups_dir,
      gen_threads,
    }
  }

  /// The terrain thread count this machine suggests (architecture
  /// section 6).
  ///
  /// # Errors
  ///
  /// `GameError::Io` when the operating system does not report its
  /// core count.
  pub fn default_gen_threads() -> Result<usize, GameError> {
    let cores = std::thread::available_parallelism().map_err(|source| {
      GameError::Io {
        path: PathBuf::new(),
        source,
      }
    })?;
    Ok(ChunkLoader::thread_count(cores.get()))
  }

  /// Checks that the thread count can run terrain generation.
  ///
  /// # Errors
  ///
  /// `GameError::InvalidOptions` when `gen_threads` is 0.
  pub fn validate(&self) -> Result<(), GameError> {
    if self.gen_threads == 0 {
      return Err(GameError::InvalidOptions(
        "gen_threads must be at least 1".to_owned(),
      ));
    }
    Ok(())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn window_layout_puts_saves_and_backups_under_game_dir() {
    let config = GameConfig::in_game_dir(PathBuf::from("/g"), 2);
    assert_eq!(config.saves_dir, PathBuf::from("/g/saves"));
    assert_eq!(config.backups_dir, PathBuf::from("/g/backups"));
    assert_eq!(config.gen_threads, 2);
  }

  #[test]
  fn zero_threads_are_refused() {
    let config = GameConfig::in_game_dir(PathBuf::from("/g"), 0);
    assert!(config.validate().is_err());
  }

  #[test]
  fn one_thread_is_accepted() {
    let config = GameConfig::in_game_dir(PathBuf::from("/g"), 1);
    assert!(config.validate().is_ok());
  }
}
