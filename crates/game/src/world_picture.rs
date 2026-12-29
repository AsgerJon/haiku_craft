//! The file that keeps the picture of a saved world (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::Path;

use haiku_save::write_atomic;

use crate::game_error::GameError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The file in the folder of a world that holds its picture for the list of
/// worlds. The save layer does not know it: it lists a world by its level
/// settings, and copies and deletes the whole folder.
pub(crate) const WORLD_PICTURE_FILE: &str = "thumbnail.png";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Writes the bytes `png` of the picture of a world to `file`, as
/// `Game::world_picture` names it, in one rename, as a save writes its
/// files: a crash leaves the picture of before.
///
/// It waits for the disk, so it is for a thread that no frame waits for.
///
/// # Errors
///
/// `GameError::Save` when the file cannot be written, as when the folder of
/// the world is gone.
pub fn write_world_picture(
  file: &Path,
  png: &[u8],
) -> Result<(), GameError> {
  write_atomic(file, png).map_err(GameError::Save)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r606_a_picture_replaces_the_last_one_and_needs_its_folder() {
    let name = format!("haiku_world_picture_{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let file = dir.join(WORLD_PICTURE_FILE);
    let gone = write_world_picture(&file, b"first");
    assert!(matches!(gone, Err(GameError::Save(_))), "no such folder");
    std::fs::create_dir(&dir).expect("a test folder");
    for bytes in [b"first".as_slice(), b"second".as_slice()] {
      write_world_picture(&file, bytes).expect("it is written");
      assert_eq!(std::fs::read(&file).expect("it is there"), bytes);
    }
    let left = std::fs::read_dir(&dir).expect("the folder is read").count();
    assert_eq!(left, 1, "nothing else stays in the folder");
    std::fs::remove_dir_all(&dir).expect("the test folder goes");
  }
}
