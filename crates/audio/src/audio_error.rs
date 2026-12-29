//! AudioError: why the sound output could not be opened (R379).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt;
use std::path::PathBuf;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why the sound output could not be opened (architecture R379), or why
/// the footstep clips could not be loaded (R452).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioError {
  /// The default output device did not open. The reason is the text of
  /// the device layer, for example that no device was found.
  DeviceOpen {
    /// The error text of the device layer.
    reason: String,
  },
  /// A footstep folder or clip did not load (R452). The path names the
  /// folder or the clip file, and the reason says why it failed.
  StepPack {
    /// The folder or clip file that did not load.
    path: PathBuf,
    /// Why it did not load, for example that it is missing.
    reason: String,
  },
  /// The sound table of the folder cannot be used (R523): it cannot be
  /// read, or has no event for a sound of the game.
  SoundBank {
    /// The table file or its folder.
    path: PathBuf,
    /// Which sound has no event, or what is wrong with the table.
    reason: String,
  },
  /// A clip file that a resource pack names (R580), or that the sound
  /// table lists (R608), did not load. The game goes on without its sound.
  Clip {
    /// The clip file.
    path: PathBuf,
    /// Why it did not load, for example that it is missing.
    reason: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for AudioError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      AudioError::DeviceOpen { reason } => {
        write!(f, "no sound output device opened: {reason}")
      }
      AudioError::StepPack { path, reason } => {
        write!(f, "footstep sound {} did not load: {reason}", path.display())
      }
      AudioError::SoundBank { path, reason } => {
        write!(f, "sound folder {} has {reason}", path.display())
      }
      AudioError::Clip { path, reason } => {
        write!(f, "sound file {} did not load: {reason}", path.display())
      }
    }
  }
}

impl Error for AudioError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r379_the_error_text_names_the_reason() {
    let e = AudioError::DeviceOpen {
      reason: "no device".to_string(),
    };
    assert_eq!(e.to_string(), "no sound output device opened: no device");
  }

  #[test]
  fn r452_the_step_error_names_the_path_and_reason() {
    let e = AudioError::StepPack {
      path: PathBuf::from("textures/sounds/stone"),
      reason: "the folder is missing".to_string(),
    };
    assert_eq!(
      e.to_string(),
      "footstep sound textures/sounds/stone did not load: \
       the folder is missing"
    );
  }
}
