//! Builds a haiku_render HudState from the game.
//!
//! Contract: docs/architecture.md section 3.11. The game hands over plain
//! values (R59), and this file turns them into the render view types.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_game::{ChatRow, Game, Session};
use haiku_render::{ChatLineView, HudState};

use crate::ui_bridge::tuple;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The HUD state of `game` for one frame whose overlay has `framebuffer`
/// pixels (width, height; `Renderer::gui_size`), with the frame rate `fps`
/// for the debug overlay.
pub fn hud_state(
  game: &Game,
  fps: f32,
  framebuffer: (u32, u32),
) -> HudState {
  let (debug_left, debug_right) = game.debug_lines(fps);
  let rows = game.chat_lines(framebuffer);
  let session = game.session();
  HudState {
    chat: rows.into_iter().map(chat_view).collect(),
    chat_scale: game.chat_scale(framebuffer.0, framebuffer.1),
    held_name: game.held_item_name(),
    debug_left,
    debug_right,
    target_lines: game.target_lines(),
    hidden: game.hud_hidden(),
    effects_listed: game.effects_listed(),
    boss_bars: session.map_or_else(Vec::new, Session::boss_bars),
    boss_scale: game.boss_scale(framebuffer.0, framebuffer.1),
    arm: session.and_then(Session::arm_rest),
  }
}

/// The render view of one row of the game's chat.
fn chat_view(row: ChatRow) -> ChatLineView {
  ChatLineView {
    rect: tuple(row.rect),
    stamp: row.stamp,
    text: row.text,
    indent: row.indent,
    alpha: row.alpha,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_game::UiRect;

  #[test]
  fn r592_a_row_of_the_chat_keeps_its_place_its_time_and_its_text() {
    let view = chat_view(ChatRow {
      rect: UiRect::new(2, 307, 320, 10),
      stamp: "[14:07]".to_string(),
      text: "<steve> yo".to_string(),
      indent: 48,
      alpha: 0.5,
      system: false,
    });
    assert_eq!(view.rect, (2, 307, 320, 10));
    assert_eq!(view.stamp, "[14:07]");
    assert_eq!(view.text, "<steve> yo");
    assert_eq!((view.indent, view.alpha), (48, 0.5));
  }
}
