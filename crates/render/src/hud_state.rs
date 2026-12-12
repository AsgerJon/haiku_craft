//! HudState: the game-side values the HUD draws over the world.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::chat_line_view::ChatLineView;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Values from the game that the HUD cannot read itself (R4).
///
/// Player state comes from the `Scene`; everything else the HUD shows
/// is passed here by the game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudState {
  /// Chat lines, oldest first, as the game has faded them (12.7.2).
  pub chat: Vec<ChatLineView>,
  /// The name of the selected item and its alpha from 0 to 1, while it
  /// fades out after a change (12.5.2).
  pub held_name: Option<(String, f32)>,
  /// Debug overlay lines drawn at the top left (12.11.1).
  pub debug_left: Vec<String>,
  /// Debug overlay lines drawn at the top right (12.11.1).
  pub debug_right: Vec<String>,
  /// The lines of the target readout, drawn at the top centre: the block
  /// or creature in the crosshair (R545). Empty when nothing is shown.
  pub target_lines: Vec<String>,
  /// Whether the whole HUD is hidden by the Toggle GUI key, F1 (12.5).
  pub hidden: bool,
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
  fn default_shows_the_hud_with_no_lines() {
    let hud = HudState::default();
    assert!(!hud.hidden);
    assert!(hud.chat.is_empty());
    assert!(hud.held_name.is_none());
    assert!(hud.target_lines.is_empty());
  }
}
