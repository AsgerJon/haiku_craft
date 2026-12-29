//! ChatRow: one row of the chat as it is drawn, open and closed (R592).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ui_rect::UiRect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of the chat window on the canvas of the chat. The HUD draws the
/// rows of the closed chat and the chat screen those of the open one, both
/// from this, so that a line has one place and one size (R592).
#[derive(Clone, Debug, PartialEq)]
pub struct ChatRow {
  /// The strip of the row, in units of the scale of the chat.
  pub rect: UiRect,
  /// The time of day at which the line came, as `[14:07]`, on the first
  /// row of a line, and empty on the rows under it.
  pub stamp: String,
  /// The part of the line that this row shows.
  pub text: String,
  /// The units from the place of the stamp to that of the text.
  pub indent: i32,
  /// The opacity from 0 (hidden) to 1 (fully shown).
  pub alpha: f32,
  /// Whether the line is one of the game and not of the player.
  pub system: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
