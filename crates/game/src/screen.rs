//! Screen: every v1 screen and its state (12.2 to 12.4, 12.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Rgb};
use haiku_items::{BookId, SignSide};

use crate::action::Action;
use crate::create_world_options::CreateWorldOptions;
use crate::text_edit::TextEdit;
use crate::wake_view::WakeView;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The characters the search box of Item Selection holds: what its
/// width of nine slots shows (APPROX: the spec gives no limit; R561).
const CREATIVE_SEARCH_CHARS: usize = 24;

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
    /// The colour of a sleep that covers the picture, on a trip into the
    /// dream or home from it, or `None` for any other wait. With one the
    /// screen shows nothing but it, and is over as soon as the land near
    /// him is drawn (docs/aether_design.md, 8.4; R618).
    over: Option<Rgb>,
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
  /// The Video Settings screen: VSync and the frame rate limit (12.9.3;
  /// R586).
  Video,
  /// The Sounds screen: a volume slider for each sound group (12.9.2;
  /// R609).
  Sounds,
  /// The Mob Sounds screen: a volume slider for each creature, which is the
  /// owner's wish and in no document (APPROX; R609).
  MobSounds {
    /// The first row of the list in view.
    scroll: usize,
  },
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
  /// The Item Selection screen of Creative mode, shown in place of the
  /// inventory (12.4.2; R561). The menu lives on the player, as for
  /// `Container`, and is a `Menu::creative`.
  CreativeInventory {
    /// The search text that filters the items by name (L5548).
    search: TextEdit,
    /// The first row of the item area in view.
    scroll: usize,
    /// Whether typed text goes to the search box. It does after a click
    /// on the box and until a click elsewhere or Enter, so that the
    /// inventory key still closes the screen (L5516; APPROX; R561).
    typing: bool,
  },
  /// The reading screen: one page of an open book (12.6.1; the End ship
  /// design, 9; R601). It dims the world, which goes on behind it.
  Book {
    /// The book.
    book: BookId,
    /// The page in view, from 0.
    page: usize,
    /// The lectern it lies on, or `None` for the book in the hand.
    lectern: Option<BlockPos>,
  },
  /// The screen that opens out of the full white of the bath in the dream:
  /// the places where he can wake, as islands in the evening sky
  /// (docs/aether_design.md, 11; R620). The world goes on behind it and is
  /// not drawn.
  Wake(WakeView),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Screen {
  /// The Item Selection screen as it opens: no search text, the first
  /// row on top, and the keys not given to the search box (R561).
  pub fn creative_inventory() -> Screen {
    Screen::CreativeInventory {
      search: TextEdit::new("", CREATIVE_SEARCH_CHARS),
      scroll: 0,
      typing: false,
    }
  }
}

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

  #[test]
  fn r620_the_screen_of_the_bath_compares_by_its_view() {
    let early = Screen::Wake(WakeView::opened(1.0, true, None));
    assert_eq!(early.clone(), early);
    let later = Screen::Wake(WakeView::opened(1.0, false, None));
    assert_ne!(early, later, "it hears him sooner");
    assert_ne!(early, Screen::Container);
  }

  #[test]
  fn r561_the_item_selection_screen_opens_blank() {
    let screen = Screen::creative_inventory();
    assert_eq!(screen, Screen::creative_inventory());
    assert_ne!(screen, Screen::Container);
    let Screen::CreativeInventory {
      search,
      scroll,
      typing,
    } = screen
    else {
      panic!("the Item Selection screen is its own variant");
    };
    assert_eq!(search.text(), "");
    assert_eq!((scroll, typing), (0, false));
    // The box holds what its width shows and no more.
    let mut full = search;
    for _ in 0..CREATIVE_SEARCH_CHARS {
      assert!(full.type_char('a'), "the box takes its characters");
    }
    assert!(!full.type_char('a'), "a full box takes no more");
  }
}
