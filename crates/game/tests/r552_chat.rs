//! The chat as the player uses it (R552; issues chat_fade, chat_font and
//! chat_history): the lines go away, the open chat is drawn once, and Up
//! walks back through every command sent.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_game::{
  CreateWorldOptions, Game, GameConfig, InputEvent, Key, UiPrim,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The canvas the chat is read on, in units.
const CANVAS: (i32, i32) = (640, 360);

/// The framebuffer that the HUD is asked for, in pixels.
const FRAMEBUFFER: (u32, u32) = (640, 360);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A new world with the player in control.
fn open() -> Game {
  let dir =
    std::env::temp_dir().join(format!("haiku_chat_{}", std::process::id()));
  fs::create_dir_all(&dir).expect("scratch dir");
  let config = GameConfig::in_game_dir(dir, 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  options.commands_allowed = true;
  game.create_world(options).expect("world created");
  let started = Instant::now();
  while !game.mouse_grabbed() {
    assert!(started.elapsed() < Duration::from_secs(300), "no control");
    game.tick().expect("tick");
    thread::sleep(Duration::from_millis(2));
  }
  game
}

/// Presses and releases `key`.
fn tap(game: &mut Game, key: Key) {
  let down = InputEvent::KeyDown { key, repeat: false };
  game.handle_input(down).expect("the press is handled");
  game.handle_input(InputEvent::KeyUp(key)).expect("handled");
}

/// Opens the chat with T, types `text` and sends it.
fn say(game: &mut Game, text: &str) {
  // The window sends the character of the key before its release.
  let key = Key::T;
  let down = InputEvent::KeyDown { key, repeat: false };
  game.handle_input(down).expect("handled");
  game.handle_input(InputEvent::Text('t')).expect("handled");
  game.handle_input(InputEvent::KeyUp(key)).expect("handled");
  for c in text.chars() {
    game.handle_input(InputEvent::Text(c)).expect("handled");
  }
  tap(game, Key::Enter);
}

/// The text in the chat's input box.
fn input(game: &Game) -> String {
  let frame = game.ui_frame(CANVAS.0, CANVAS.1);
  frame
    .prims
    .iter()
    .find_map(|prim| match prim {
      UiPrim::TextField { text, .. } => Some(text.clone()),
      _ => None,
    })
    .expect("the chat has an input box")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r552_the_chat_fades_is_drawn_once_and_walks_its_history() {
  let mut game = open();
  for line in ["/seed", "/time set day", "/seed", "hello"] {
    say(&mut game, line);
  }
  let shown = |game: &Game| {
    let rows = game.chat_lines(FRAMEBUFFER);
    rows.iter().filter(|row| row.alpha > 0.0).count()
  };
  assert!(shown(&game) > 0, "new lines show");

  // Open, only the screen draws the lines, and all of them in full.
  tap(&mut game, Key::T);
  assert!(game.chat_lines(FRAMEBUFFER).is_empty(), "the HUD draws none");
  let frame = game.ui_frame(CANVAS.0, CANVAS.1);
  let mut rows = 0;
  for prim in &frame.prims {
    if let UiPrim::ChatRow(row) = prim {
      assert_eq!(row.alpha, 1.0);
      rows += 1;
    }
  }
  assert!(rows >= 4, "the screen shows the lines: {rows}");

  // Each command once, and "/seed", which has suggestions of its own,
  // does not stop the walk.
  let mut recalled = Vec::new();
  for _ in 0..3 {
    tap(&mut game, Key::Up);
    recalled.push(input(&game));
  }
  assert_eq!(recalled, ["hello", "/seed", "/time set day"]);
  tap(&mut game, Key::Escape);

  // Six seconds later no line is left.
  for _ in 0..121 {
    game.tick().expect("tick");
  }
  assert_eq!(shown(&game), 0, "every line has faded");
}
