//! SaveError: why a save operation failed (architecture section 3.8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use haiku_core::CodecError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a save operation failed.
///
/// Holds an `io::Error`, so it derives `Debug` only (architecture
/// section 3.0).
#[derive(Debug)]
pub enum SaveError {
  /// A file or folder could not be read, written, or renamed.
  Io {
    /// The path that was in use.
    path: PathBuf,
    /// The operating system error.
    source: io::Error,
  },
  /// A payload passed its checksum but does not decode.
  Codec {
    /// The file that holds the payload.
    path: PathBuf,
    /// Why the bytes did not decode.
    source: CodecError,
  },
  /// Another running game holds the world's session lock.
  WorldLocked(PathBuf),
  /// A folder that must be new already exists.
  AlreadyExists(PathBuf),
  /// A world folder does not exist, or its name is not a folder name.
  NotFound(PathBuf),
  /// The save was written by another release series (L5044).
  Incompatible {
    /// The file that names the series.
    path: PathBuf,
    /// The series that wrote the save.
    series: String,
  },
  /// A file has a wrong magic, a failed checksum, or data version 0.
  Corrupt {
    /// The corrupt file.
    path: PathBuf,
    /// What was wrong, for the message.
    reason: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SaveError {
  /// An I/O failure while using `path`.
  pub(crate) fn io(path: &Path, source: io::Error) -> SaveError {
    SaveError::Io {
      path: path.to_path_buf(),
      source,
    }
  }

  /// A payload at `path` that failed to decode.
  pub(crate) fn codec(path: &Path, source: CodecError) -> SaveError {
    SaveError::Codec {
      path: path.to_path_buf(),
      source,
    }
  }
}

impl fmt::Display for SaveError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      SaveError::Io { path, source } => {
        write!(f, "{}: {source}", path.display())
      }
      SaveError::Codec { path, source } => {
        write!(f, "{}: {source}", path.display())
      }
      SaveError::WorldLocked(path) => {
        write!(f, "{} is open in another running game", path.display())
      }
      SaveError::AlreadyExists(path) => {
        write!(f, "{} already exists", path.display())
      }
      SaveError::NotFound(path) => {
        write!(f, "{} does not exist", path.display())
      }
      SaveError::Incompatible { path, series } => write!(
        f,
        "{} was saved in series {series}, which this build cannot open",
        path.display()
      ),
      SaveError::Corrupt { path, reason } => {
        write!(f, "{} is corrupt: {reason}", path.display())
      }
    }
  }
}

impl std::error::Error for SaveError {
  fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
    match self {
      SaveError::Io { source, .. } => Some(source),
      SaveError::Codec { source, .. } => Some(source),
      SaveError::WorldLocked(_)
      | SaveError::AlreadyExists(_)
      | SaveError::NotFound(_)
      | SaveError::Incompatible { .. }
      | SaveError::Corrupt { .. } => None,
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
  fn spec_11_5_6_corrupt_message_names_the_file() {
    let e = SaveError::Corrupt {
      path: PathBuf::from("level.dat"),
      reason: "checksum mismatch".to_string(),
    };
    assert_eq!(e.to_string(), "level.dat is corrupt: checksum mismatch");
  }

  #[test]
  fn io_and_codec_errors_expose_their_source() {
    let io = SaveError::io(Path::new("a"), io::Error::other("boom"));
    assert!(std::error::Error::source(&io).is_some());
    let codec = SaveError::codec(Path::new("b"), CodecError::InvalidUtf8);
    assert!(std::error::Error::source(&codec).is_some());
    let locked = SaveError::WorldLocked(PathBuf::from("c"));
    assert!(std::error::Error::source(&locked).is_none());
  }

  #[test]
  fn spec_12_2_3_locked_message_says_open_elsewhere() {
    let e = SaveError::WorldLocked(PathBuf::from("saves/x"));
    assert_eq!(e.to_string(), "saves/x is open in another running game");
  }
}
