//! SystemClipboard: the system clipboard, read and written through
//! `arboard`, for the game's copy, cut and paste (issue cua).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

use haiku_game::Clipboard;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The system clipboard of the window.
pub struct SystemClipboard {
  /// The open clipboard, which holds the connection to the display.
  inner: arboard::Clipboard,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SystemClipboard {
  /// Opens the system clipboard.
  ///
  /// # Errors
  ///
  /// A message when no clipboard can be opened, for example with no display.
  pub fn open() -> Result<SystemClipboard, String> {
    arboard::Clipboard::new()
      .map(|inner| SystemClipboard { inner })
      .map_err(|error| error.to_string())
  }
}

impl fmt::Debug for SystemClipboard {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str("SystemClipboard")
  }
}

impl Clipboard for SystemClipboard {
  fn read(&mut self) -> Result<String, String> {
    self.inner.get_text().map_err(|error| error.to_string())
  }

  fn write(&mut self, text: &str) -> Result<(), String> {
    self
      .inner
      .set_text(text.to_string())
      .map_err(|error| error.to_string())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
