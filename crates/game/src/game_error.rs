//! GameError: why a game operation failed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt;
use std::io;
use std::path::PathBuf;

use haiku_save::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a game operation failed (architecture 3.10).
///
/// Holds an `io::Error` and a `SaveError`, so it derives `Debug` only
/// (architecture section 3.0).
#[derive(Debug)]
pub enum GameError {
  /// A game file or folder could not be read or written.
  Io {
    /// The path that was in use.
    path: PathBuf,
    /// The operating system error.
    source: io::Error,
  },
  /// The save layer refused an operation.
  Save(SaveError),
  /// A line of `options.txt` is malformed.
  Settings {
    /// The 1-based line number.
    line: usize,
    /// What was wrong with the line.
    reason: String,
  },
  /// A session operation ran with no world open.
  NoSession,
  /// A set of options names a value the game cannot use.
  InvalidOptions(String),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for GameError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      GameError::Io { path, source } => {
        write!(f, "{} failed: {source}", path.display())
      }
      GameError::Save(e) => write!(f, "{e}"),
      GameError::Settings { line, reason } => {
        write!(f, "options.txt line {line}: {reason}")
      }
      GameError::NoSession => write!(f, "no world is open"),
      GameError::InvalidOptions(reason) => {
        write!(f, "invalid options: {reason}")
      }
    }
  }
}

impl Error for GameError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      GameError::Io { source, .. } => Some(source),
      GameError::Save(e) => Some(e),
      GameError::Settings { .. }
      | GameError::NoSession
      | GameError::InvalidOptions(_) => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn no_session_message_names_the_cause() {
    let text = GameError::NoSession.to_string();
    assert_eq!(text, "no world is open");
  }

  #[test]
  fn settings_message_names_the_line() {
    let e = GameError::Settings {
      line: 7,
      reason: "missing value".to_owned(),
    };
    assert_eq!(e.to_string(), "options.txt line 7: missing value");
  }

  #[test]
  fn io_error_exposes_its_source() {
    let e = GameError::Io {
      path: PathBuf::from("options.txt"),
      source: io::Error::other("denied"),
    };
    assert!(e.source().is_some());
    assert!(e.to_string().starts_with("options.txt failed"));
  }
}
