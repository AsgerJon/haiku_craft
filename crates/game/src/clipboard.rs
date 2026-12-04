//! Clipboard: the text that copy, cut and paste move (CUA; issue cua).
//!
//! The game reads and writes text through a `Clipboard`. The app gives the
//! system clipboard. The memory clipboard keeps text inside the game: it is
//! used when no system clipboard can be opened, and in tests.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Text that copy, cut and paste move in and out of the game.
///
/// A failure is a message for the player, not a reason to stop the game.
pub trait Clipboard: std::fmt::Debug {
  /// The text on the clipboard.
  ///
  /// # Errors
  ///
  /// A message when the clipboard cannot be read.
  fn read(&mut self) -> Result<String, String>;

  /// Puts `text` on the clipboard.
  ///
  /// # Errors
  ///
  /// A message when the clipboard cannot be written.
  fn write(&mut self, text: &str) -> Result<(), String>;
}

/// A clipboard that keeps its text inside the game.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryClipboard {
  /// The text last written.
  text: String,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Clipboard for MemoryClipboard {
  fn read(&mut self) -> Result<String, String> {
    Ok(self.text.clone())
  }

  fn write(&mut self, text: &str) -> Result<(), String> {
    self.text = text.to_string();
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
  fn issue_cua_the_memory_clipboard_keeps_the_last_write() {
    let mut clipboard = MemoryClipboard::default();
    assert_eq!(clipboard.read(), Ok(String::new()));
    clipboard.write("haiku").expect("memory writes do not fail");
    assert_eq!(clipboard.read(), Ok("haiku".to_string()));
  }
}
