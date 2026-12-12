//! ChatLineView: one chat line as the HUD draws it (Spec 12.7.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A chat line for the HUD, already filtered and timed by the game.
///
/// The game decides which lines show and how faded they are; the
/// renderer only lays them out (architecture section 3.9).
#[derive(Clone, Debug, PartialEq)]
pub struct ChatLineView {
  /// The text of the line, without wrapping.
  pub text: String,
  /// The line's opacity from 0 (hidden) to 1 (fully shown).
  pub alpha: f32,
  /// Whether the line is a system message, drawn in white.
  pub system: bool,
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
      text: String::from("hello"),
      alpha: 0.5,
      system: true,
    };
    assert_eq!(line.clone(), line);
  }
}
