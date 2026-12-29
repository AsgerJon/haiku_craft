//! ChatLineView: one row of the chat as the HUD draws it (Spec 12.7.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A row of the chat for the HUD, already filtered, timed, wrapped and
/// placed by the game.
///
/// The game decides which rows show, where, and how faded they are; the
/// renderer only paints them, as it paints those of the open chat
/// (`GuiPainter::chat_row`, R592).
#[derive(Clone, Debug, PartialEq)]
pub struct ChatLineView {
  /// The strip of the row as (x, y, width, height), in units of the scale
  /// of the chat.
  pub rect: (i32, i32, i32, i32),
  /// The time of day of the line, or empty on a row that goes on with it.
  pub stamp: String,
  /// The text of the row.
  pub text: String,
  /// The units from the place of the time of day to that of the text.
  pub indent: i32,
  /// The row's opacity from 0 (hidden) to 1 (fully shown).
  pub alpha: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn clone_keeps_every_field() {
    let line = ChatLineView {
      rect: (2, 40, 320, 10),
      stamp: String::from("[14:07]"),
      text: String::from("hello"),
      indent: 48,
      alpha: 0.5,
    };
    assert_eq!(line.clone(), line);
  }
}
