//! Screen: every v1 screen and its state (12.2 to 12.4, 12.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;
use haiku_items::SignSide;

use crate::action::Action;
use crate::create_world_options::CreateWorldOptions;
use crate::text_edit::TextEdit;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The screen on top of the game, with the state its layout reads.
///
/// Each variant holds its own state inline. The chat text lives in
/// `Chat` and the open container lives on the player, so the `Chat` and
/// `Container` screens hold nothing of their own. Screens that show a
/// list take the already filtered rows from the game, so an index into
/// a list means a row of the filtered list.
#[derive(Clone, Debug, PartialEq)]
pub enum Screen {
  /// The title screen; `splash` is the phrase drawn under the logo
  /// (12.2.2). The spec omits splash phrases, so the game leaves it
  /// empty.
  Title {
    /// The splash phrase, chosen by the game.
    splash: String,
  },
  /// The list of saved worlds (12.2.3).
  SelectWorld {
    /// The search text that filters the list (CUA editing; issue cua).
    search: TextEdit,
    /// The selected row of the filtered list, if any.
    selected: Option<usize>,
    /// The first row shown, for a list longer than the screen.
    scroll: usize,
  },
  /// The Create World screen; `tab` is 0 for Game and 1 for World
  /// (12.2.4).
  CreateWorld {
    /// The options being edited. The name and seed in here are copied
    /// from the two edit boxes when the screen creates the world; while
    /// the screen is open, the boxes hold the text being typed.
    options: CreateWorldOptions,
    /// The tab shown.
    tab: usize,
    /// The world name, as typed (CUA editing; issue cua).
    name: TextEdit,
    /// The seed text, as typed (CUA editing; issue cua).
    seed: TextEdit,
  },
  /// The Edit World screen, which renames a world (12.2.3).
  EditWorld {
    /// The folder of the world being renamed.
    folder: String,
    /// The name being typed (CUA editing; issue cua).
    name: TextEdit,
  },
  /// The confirmation before a world is deleted (12.2.3).
  ConfirmDelete {
    /// The folder of the world to delete.
    folder: String,
  },
  /// A loading or saving overlay with its status line (12.2.6).
  Loading {
    /// The status line, such as "Loading terrain...".
    status: String,
    /// The share of the terrain meshed, from 0 to 1, for the bar (R143).
    progress: f32,
  },
  /// The pause menu of a world (12.3.1).
  Pause,
  /// The in-world difficulty and game mode (12.3.1).
  WorldOptions,
  /// The options screen (12.9).
  Options,
  /// The mouse settings and the key binds (12.9.4).
  Controls {
    /// The first key bind row shown.
    scroll: usize,
    /// The action waiting for a key press, if any.
    listening: Option<Action>,
  },
  /// The Skin menu, where the main hand is chosen (R211).
  Skin,
  /// The death screen (12.3.2).
  Death {
    /// The experience points at death, shown as the score.
    score: u32,
    /// Ticks since the player died; buttons wait a short time.
    ticks_dead: u32,
    /// The death message shown under the title.
    message: String,
  },
  /// The chat screen. Its input and suggestions live in `Chat` (12.7).
  Chat,
  /// The open container, inventory, crafting grid, furnace, or chest.
  /// The menu itself lives on the player (12.4).
  Container,
  /// The sign edit screen: the four lines of one side of the sign at
  /// `pos`. The text lives in the sign's block entity (12.6.2; R424).
  SignEdit {
    /// The sign being edited.
    pos: BlockPos,
    /// The side being edited.
    side: SignSide,
    /// The line typing goes to, from 0 at the top to 3 at the bottom.
    line: usize,
  },
  /// The Debug window, where each piece of debug information is ticked
  /// (R545). It dims nothing and holds nothing still: the readout it
  /// controls stays in view above it, and the world goes on.
  Debug,
  /// The question before quitting the game (12.3.2).
  ConfirmQuit,
  /// A world saved by a newer version (12.2.3).
  NewerWorld {
    /// The folder of the world.
    folder: String,
  },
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
  fn spec_12_2_3_select_world_compares_by_state() {
    let base = Screen::SelectWorld {
      search: TextEdit::new("", 0),
      selected: None,
      scroll: 0,
    };
    let moved = Screen::SelectWorld {
      search: TextEdit::new("", 0),
      selected: Some(2),
      scroll: 0,
    };
    assert_ne!(base, moved);
    assert_eq!(base.clone(), base);
  }

  #[test]
  fn spec_12_2_2_title_carries_its_splash() {
    let screen = Screen::Title {
      splash: "Hello".to_string(),
    };
    assert_ne!(
      screen,
      Screen::Title {
        splash: String::new()
      }
    );
  }

  #[test]
  fn spec_12_4_container_has_no_state_of_its_own() {
    assert_eq!(Screen::Container, Screen::Container);
    assert_ne!(Screen::Container, Screen::Chat);
  }

  #[test]
  fn r424_the_sign_edit_screen_compares_by_its_line() {
    let pos = BlockPos::new(1, 64, 1);
    let top = Screen::SignEdit {
      pos,
      side: SignSide::Front,
      line: 0,
    };
    let lower = Screen::SignEdit {
      pos,
      side: SignSide::Front,
      line: 3,
    };
    assert_ne!(top, lower);
    assert_ne!(top, Screen::Container);
    assert_eq!(top.clone(), top);
  }
}
