//! Builds a haiku_render HudState from the game.
//!
//! Contract: docs/architecture.md section 3.11. The game hands over plain
//! values (R59), and this file turns them into the render view types.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_game::Game;
use haiku_render::{ChatLineView, HudState};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The HUD state of `game` for one frame, with the frame rate `fps` for
/// the debug overlay.
pub fn hud_state(game: &Game, fps: f32) -> HudState {
  let (debug_left, debug_right) = game.debug_lines(fps);
  HudState {
    chat: game.chat_lines().into_iter().map(chat_view).collect(),
    held_name: game.held_item_name(),
    debug_left,
    debug_right,
    target_lines: game.target_lines(),
    hidden: game.hud_hidden(),
  }
}

/// The render view of one chat line of the game: text, alpha, and
/// whether the line is a system message.
fn chat_view(line: (String, f32, bool)) -> ChatLineView {
  let (text, alpha, system) = line;
  ChatLineView {
    text,
    alpha,
    system,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn chat_view_keeps_text_alpha_and_system_flag() {
    let view = chat_view(("hi".to_string(), 0.5, true));
    assert_eq!(view.text, "hi");
    assert_eq!(view.alpha, 0.5);
    assert!(view.system);
  }

  #[test]
  fn chat_view_keeps_a_player_line() {
    let view = chat_view(("<steve> yo".to_string(), 1.0, false));
    assert_eq!(view.text, "<steve> yo");
    assert!(!view.system);
  }
}
