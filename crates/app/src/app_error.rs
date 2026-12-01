//! AppError: why the program could not run or finish.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

use haiku_audio::AudioError;
use haiku_game::GameError;
use haiku_render::{ScreenshotError, TexturePackError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why the program could not run or finish (architecture 3.11).
///
/// The command-line variants are usage errors: `main` prints the usage
/// text after them. The other variants name the step that failed.
#[derive(Debug)]
pub enum AppError {
  /// A word on the command line is not a flag.
  UnexpectedArgument {
    /// The word that was given.
    arg: String,
  },
  /// A flag is not one the program knows.
  UnknownFlag {
    /// The flag that was given.
    flag: String,
  },
  /// A flag that takes a value has none.
  MissingValue {
    /// The flag that lacks its value.
    flag: String,
  },
  /// A flag was given twice.
  RepeatedFlag {
    /// The flag that was repeated.
    flag: String,
  },
  /// A flag value is not one the flag accepts.
  BadValue {
    /// The flag whose value is wrong.
    flag: String,
    /// The value that was given.
    value: String,
    /// What the flag accepts, in words.
    expected: String,
  },
  /// A mode needs a flag that was not given.
  MissingFlag {
    /// The flag that is missing.
    flag: String,
    /// The mode flag that needs it.
    mode: String,
  },
  /// A flag does not apply to the mode it was given with.
  FlagNotAllowed {
    /// The flag that does not apply.
    flag: String,
    /// The mode flag it was given with.
    mode: String,
  },
  /// Two mode flags were given together.
  ConflictingModes {
    /// The first mode flag.
    first: String,
    /// The second mode flag.
    second: String,
  },
  /// A world flag was given without a mode flag.
  NeedsMode {
    /// The flag that needs a mode.
    flag: String,
  },
  /// A game operation failed.
  Game(GameError),
  /// A screenshot could not be written.
  Screenshot(ScreenshotError),
  /// A file or folder could not be read or written.
  Io {
    /// The path that was in use.
    path: PathBuf,
    /// The operating system error.
    source: io::Error,
  },
  /// The world path has no folder name or no parent folder.
  BadWorldPath {
    /// The path that was given.
    path: PathBuf,
  },
  /// The world did not open, so no session exists.
  WorldNotOpened {
    /// The world folder name.
    folder: String,
  },
  /// A seed was given for a world that already exists.
  SeedForExistingWorld {
    /// The world folder name.
    folder: String,
  },
  /// The spawn chunks were not ready within the tick limit.
  ChunksNotReady {
    /// The ticks run before the limit was reached.
    ticks: u64,
  },
  /// The resource pack folder could not be read (spec 11.7, R149).
  ResourcePack(TexturePackError),
  /// The player's skin could not be fetched or read (R162), with the step
  /// that failed named.
  Skin {
    /// The step and the error, in words.
    reason: String,
  },
  /// The sound output did not open and `--no-audio` was not given. There
  /// is no silent fallback (R379).
  Audio(AudioError),
  /// The window system failed, with the step that failed named.
  Window {
    /// The step and the error, in words.
    reason: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AppError {
  /// Whether the error is a command-line usage error.
  pub fn is_usage(&self) -> bool {
    matches!(
      self,
      AppError::UnexpectedArgument { .. }
        | AppError::UnknownFlag { .. }
        | AppError::MissingValue { .. }
        | AppError::RepeatedFlag { .. }
        | AppError::BadValue { .. }
        | AppError::MissingFlag { .. }
        | AppError::FlagNotAllowed { .. }
        | AppError::ConflictingModes { .. }
        | AppError::NeedsMode { .. }
    )
  }
}

impl fmt::Display for AppError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      AppError::UnexpectedArgument { arg } => {
        write!(f, "unexpected argument {arg:?}")
      }
      AppError::UnknownFlag { flag } => {
        write!(f, "unknown flag {flag}")
      }
      AppError::MissingValue { flag } => {
        write!(f, "{flag} needs a value")
      }
      AppError::RepeatedFlag { flag } => {
        write!(f, "{flag} was given more than once")
      }
      AppError::BadValue {
        flag,
        value,
        expected,
      } => {
        write!(f, "{flag} expects {expected}, got {value:?}")
      }
      AppError::MissingFlag { flag, mode } => {
        write!(f, "{mode} needs {flag}")
      }
      AppError::FlagNotAllowed { flag, mode } => {
        write!(f, "{flag} cannot be used with {mode}")
      }
      AppError::ConflictingModes { first, second } => {
        write!(f, "{first} and {second} select different modes")
      }
      AppError::NeedsMode { flag } => {
        write!(f, "{flag} needs --headless, --screenshot, or --gen-bench")
      }
      AppError::Game(e) => write!(f, "{e}"),
      AppError::Screenshot(e) => write!(f, "{e}"),
      AppError::ResourcePack(e) => write!(f, "resource pack: {e}"),
      AppError::Skin { reason } => write!(f, "skin: {reason}"),
      AppError::Audio(e) => {
        write!(f, "{e}; use --no-audio to run without sound")
      }
      AppError::Io { path, source } => {
        write!(f, "{} failed: {source}", path.display())
      }
      AppError::BadWorldPath { path } => {
        write!(
          f,
          "{} has no folder name or no parent folder",
          path.display()
        )
      }
      AppError::WorldNotOpened { folder } => {
        write!(
          f,
          "world {folder:?} did not open; it may be newer, \
           incompatible, locked, or corrupt"
        )
      }
      AppError::SeedForExistingWorld { folder } => {
        write!(f, "--seed only applies to a new world, but {folder:?}")
      }
      AppError::ChunksNotReady { ticks } => {
        write!(f, "the spawn chunks were not ready after {ticks} ticks")
      }
      AppError::Window { reason } => {
        write!(f, "window system failed: {reason}")
      }
    }
  }
}

impl Error for AppError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      AppError::Game(e) => Some(e),
      AppError::Screenshot(e) => Some(e),
      AppError::ResourcePack(e) => Some(e),
      AppError::Audio(e) => Some(e),
      AppError::Io { source, .. } => Some(source),
      AppError::UnexpectedArgument { .. }
      | AppError::UnknownFlag { .. }
      | AppError::MissingValue { .. }
      | AppError::RepeatedFlag { .. }
      | AppError::BadValue { .. }
      | AppError::MissingFlag { .. }
      | AppError::FlagNotAllowed { .. }
      | AppError::ConflictingModes { .. }
      | AppError::NeedsMode { .. }
      | AppError::BadWorldPath { .. }
      | AppError::WorldNotOpened { .. }
      | AppError::SeedForExistingWorld { .. }
      | AppError::ChunksNotReady { .. }
      | AppError::Skin { .. }
      | AppError::Window { .. } => None,
    }
  }
}

impl From<GameError> for AppError {
  /// Wraps a game error as `AppError::Game`.
  fn from(e: GameError) -> AppError {
    AppError::Game(e)
  }
}

impl From<ScreenshotError> for AppError {
  /// Wraps a screenshot error as `AppError::Screenshot`.
  fn from(e: ScreenshotError) -> AppError {
    AppError::Screenshot(e)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn usage_errors_are_flagged_as_usage() {
    let e = AppError::UnknownFlag {
      flag: "--nope".to_string(),
    };
    assert!(e.is_usage());
    let e = AppError::ChunksNotReady { ticks: 3 };
    assert!(!e.is_usage());
  }

  #[test]
  fn bad_value_message_names_the_flag() {
    let e = AppError::BadValue {
      flag: "--ticks".to_string(),
      value: "x".to_string(),
      expected: "a whole number".to_string(),
    };
    assert_eq!(e.to_string(), "--ticks expects a whole number, got \"x\"");
  }

  #[test]
  fn game_error_is_wrapped_and_exposed() {
    let e: AppError = GameError::NoSession.into();
    assert_eq!(e.to_string(), "no world is open");
    assert!(e.source().is_some());
  }

  #[test]
  fn r379_the_audio_error_names_the_no_audio_flag() {
    let e = AppError::Audio(AudioError::DeviceOpen {
      reason: "Could not find any output device".to_string(),
    });
    let text = e.to_string();
    assert!(text.ends_with("use --no-audio to run without sound"));
    assert!(text.contains("--no-audio"));
    assert!(!e.is_usage());
    assert!(e.source().is_some());
  }
}
