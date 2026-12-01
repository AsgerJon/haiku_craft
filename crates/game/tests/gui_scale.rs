//! A GUI scale change takes effect on the buttons at once: the screens are
//! drawn and hit-tested on the same canvas, whatever scale the settings
//! give (R165).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_game::{Game, GameConfig, InputEvent, Key};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The window the test reports, in framebuffer pixels.
const WINDOW: (u32, u32) = (1280, 720);

/// The GUI scale the test sets after the window reports its size.
const SCALE: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_gui_{tag}_{}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("the old scratch dir can be removed");
  }
  fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

/// A game on its title screen, sized to the window.
fn title_game(tag: &str) -> Game {
  let config = GameConfig::in_game_dir(scratch(tag), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  let (width, height) = WINDOW;
  game
    .handle_input(InputEvent::Resized { width, height })
    .expect("the resize is handled");
  game
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

/// The labels of the buttons on the screen, in draw order.
fn labels(game: &Game, cw: i32, ch: i32) -> Vec<String> {
  game
    .ui_frame(cw, ch)
    .prims
    .iter()
    .filter_map(|prim| match prim {
      haiku_game::UiPrim::Button { label, .. } => Some(label.clone()),
      _ => None,
    })
    .collect()
}

#[test]
fn a_click_presses_the_button_drawn_at_the_new_gui_scale() {
  let mut game = title_game("click");
  game.settings.gui_scale = SCALE;
  // At this scale the window is a canvas of its size over the scale.
  let (cw, ch) = (
    WINDOW.0 as i32 / SCALE as i32,
    WINDOW.1 as i32 / SCALE as i32,
  );
  let before = labels(&game, cw, ch);
  let frame = game.ui_frame(cw, ch);
  let rect = frame
    .prims
    .iter()
    .find_map(|prim| match prim {
      haiku_game::UiPrim::Button { rect, enabled, .. } if *enabled => {
        Some(*rect)
      }
      _ => None,
    })
    .expect("the title screen has an enabled button");
  let (x, y) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
  game
    .handle_input(InputEvent::Cursor {
      x: f64::from(x),
      y: f64::from(y),
    })
    .expect("the cursor moves");
  game
    .handle_input(InputEvent::KeyDown {
      key: Key::MouseLeft,
      repeat: false,
    })
    .expect("the click is handled");
  let after = labels(&game, cw, ch);
  assert_ne!(after, before, "the click on the drawn button did nothing");
}
