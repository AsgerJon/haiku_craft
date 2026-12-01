//! AudioError: why the sound output could not be opened (R379).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why the sound output could not be opened (architecture R379).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AudioError {
  /// The default output device did not open. The reason is the text of
  /// the device layer, for example that no device was found.
  DeviceOpen {
    /// The error text of the device layer.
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
}
