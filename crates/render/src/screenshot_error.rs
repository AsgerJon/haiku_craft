//! ScreenshotError: why a screenshot could not be written.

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

/// A screenshot that could not be written (architecture section 3.9).
#[derive(Debug)]
pub enum ScreenshotError {
  /// The file could not be created or written.
  Io {
    /// The file that was being written.
    path: PathBuf,
    /// The operating system error behind the failure.
    source: std::io::Error,
  },
  /// The PNG encoder rejected the image.
  Encode(String),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for ScreenshotError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      ScreenshotError::Io { path, source } => {
        write!(f, "could not write screenshot {}: {source}", path.display())
      }
      ScreenshotError::Encode(msg) => {
        write!(f, "could not encode the PNG: {msg}")
      }
    }
  }
}

impl Error for ScreenshotError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      ScreenshotError::Io { source, .. } => Some(source),
      ScreenshotError::Encode(_) => None,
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
  fn io_message_names_the_path_and_the_cause() {
    let err = ScreenshotError::Io {
      path: PathBuf::from("shots/a.png"),
      source: std::io::Error::other("disk full"),
    };
    let text = err.to_string();
    assert!(text.contains("shots/a.png"), "{text}");
    assert!(text.contains("disk full"), "{text}");
    assert!(err.source().is_some());
  }

  #[test]
  fn encode_message_carries_the_encoder_text() {
    let err = ScreenshotError::Encode("zero width".to_string());
    assert!(err.to_string().contains("zero width"));
    assert!(err.source().is_none());
  }
}
