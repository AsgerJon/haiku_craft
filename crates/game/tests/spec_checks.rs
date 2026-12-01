//! Spec checks for haiku_game from cleanroom spec sections 1.10.1,
//! 9.12.1, 9.13.1, 11.2.2 and 12.10.1, written against the public
//! API only.
//!
//! Not covered, because the public API does not expose them: the
//! hardcore mode and the creative cheats default (1.10.1), the
//! creation-screen tabs (1.10.1), the player rules that are not in
//! GameRules (9.12.1: elytra check, thrown pearls, recipe rule,
//! locator bar, movement check, portal delays, pvp), the tick
//! command, sprint, watchdog, idle pause and status sample (11.2.2),
//! and the F3 + F6 chord (12.10.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_game::{CreateWorldOptions, Game, GameConfig, Key, KeyBindings};
use haiku_player::GameMode;
use haiku_world::Difficulty;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The float tolerance, since exact equality fails on rounding.
/// An own test tolerance (R132).
const EPS: f64 = 1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A scratch directory under the system temp dir, removed on drop.
struct TempDir(PathBuf);

impl TempDir {
  fn new(tag: &str) -> TempDir {
    let name = format!("haiku_game_spec_{}_{}", std::process::id(), tag);
    let path = std::env::temp_dir().join(name);
    match fs::remove_dir_all(&path) {
      Ok(()) => {}
      Err(error) => {
        eprintln!("remove {} failed: {error}", path.display())
      }
    }
    fs::create_dir_all(&path).expect("temp dir is created");
    TempDir(path)
  }

  fn path(&self) -> &Path {
    &self.0
  }
}

impl Drop for TempDir {
  fn drop(&mut self) {
    match fs::remove_dir_all(&self.0) {
      Ok(()) => {}
      Err(error) => {
        eprintln!("remove {} failed: {error}", self.0.display())
      }
    }
  }
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn open_world(tag: &str, options: CreateWorldOptions) -> (TempDir, Game) {
  let dir = TempDir::new(tag);
  let config = GameConfig::in_game_dir(dir.path().to_path_buf(), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  game.create_world(options).expect("the world is created");
  (dir, game)
}

/// Default options with a fixed text seed, so the test is repeatable.
fn fixed_options() -> CreateWorldOptions {
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  options
}

fn default_world(tag: &str) -> (TempDir, Game) {
  open_world(tag, fixed_options())
}

fn binding_of(name: &str) -> Option<Option<Key>> {
  let bindings = KeyBindings::new();
  let found = bindings
    .iter()
    .find(|(action, _)| action.name() == name)
    .map(|(_, key)| key);
  found
}

fn expect_binding(
  bad: &mut Vec<String>,
  label: &str,
  action: &str,
  key: Key,
) {
  match binding_of(action) {
    Some(Some(found)) if found == key => {}
    Some(found) => {
      bad.push(format!("{label}: expected {key:?}, actual {found:?}"))
    }
    None => bad.push(format!(
      "{label}: expected {key:?}, actual no action named {action}"
    )),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// Spec 1.10.1: options on the creation screen.

#[test]
fn spec_1_10_1_default_world_name() {
  assert_eq!(CreateWorldOptions::defaults().name, "New World");
}

#[test]
fn spec_1_10_1_default_mode_and_difficulty() {
  let options = CreateWorldOptions::defaults();
  assert_eq!(options.game_mode, GameMode::Survival);
  assert_eq!(options.difficulty, Difficulty::Normal);
  let (_dir, game) = open_world("mode", fixed_options());
  let level = &game.session().expect("a world is open").level;
  assert_eq!(level.default_game_mode, GameMode::Survival);
  assert_eq!(level.difficulty, Difficulty::Normal);
}

#[test]
fn spec_1_10_1_cheats_off_for_survival() {
  let options = CreateWorldOptions::defaults();
  assert!(!options.commands_allowed, "cheats default off for Survival");
  let (_dir, game) = open_world("cheats", fixed_options());
  let level = &game.session().expect("a world is open").level;
  assert!(!level.commands_allowed, "saved level has cheats off");
}

#[test]
fn spec_1_10_1_blank_seed_uses_random_value() {
  let options = CreateWorldOptions::defaults();
  assert!(options.seed_text.is_empty(), "seed is blank by default");
  assert_eq!(options.resolve_seed(7).0, 7);
  assert_ne!(options.resolve_seed(7), options.resolve_seed(8));
}

#[test]
fn spec_1_10_1_blank_seed_world_is_created() {
  for n in 0..6 {
    let tag = format!("blank{n}");
    let (_dir, game) = open_world(&tag, CreateWorldOptions::defaults());
    assert!(
      game.session().is_some(),
      "world {n} with a blank seed opens"
    );
  }
}

#[test]
fn spec_1_10_1_text_or_number_seed_is_fixed() {
  for text in ["haiku", "12345"] {
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = text.to_string();
    options.validate().expect("a text or number seed is valid");
    assert_eq!(
      options.resolve_seed(1),
      options.resolve_seed(2),
      "seed {text} must not depend on the random value"
    );
  }
}

#[test]
fn spec_1_10_1_chosen_seed_is_saved_in_level() {
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "12345".to_string();
  let expected = options.resolve_seed(0).0;
  let (_dir, game) = open_world("seed", options);
  let seed = game.session().expect("a world is open").level.seed;
  assert_eq!(seed, expected);
}

#[test]
fn spec_1_10_1_world_folder_is_chosen_uniquely() {
  let dir = TempDir::new("unique");
  for _ in 0..2 {
    let config = GameConfig::in_game_dir(dir.path().to_path_buf(), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game
      .create_world(fixed_options())
      .expect("a second New World is created");
    game.save_and_quit().expect("the world is saved");
  }
  let saves = GameConfig::in_game_dir(dir.path().to_path_buf(), 1).saves_dir;
  let count = fs::read_dir(&saves).expect("saves dir exists").count();
  assert_eq!(count, 2, "two worlds with one name get two folders");
}

// Spec 9.12.1: player category game rules.

#[test]
fn spec_9_12_1_damage_rules_default_on() {
  let (_dir, game) = default_world("damage");
  let rules = &game.session().expect("a world is open").world.rules;
  assert!(rules.drowning_damage, "Deal drowning damage");
  assert!(rules.fall_damage, "Deal fall damage");
  assert!(rules.fire_damage, "Deal fire damage");
  assert!(rules.freeze_damage, "Deal freeze damage");
}

#[test]
fn spec_9_12_1_respawn_and_inventory_default_off() {
  let (_dir, game) = default_world("respawn");
  let rules = &game.session().expect("a world is open").world.rules;
  assert!(!rules.immediate_respawn, "Respawn immediately is Off");
  assert!(!rules.keep_inventory, "Keep inventory after death is Off");
}

#[test]
fn spec_9_12_1_regeneration_and_spectator_chunks_default_on() {
  let (_dir, game) = default_world("regen");
  let rules = &game.session().expect("a world is open").world.rules;
  assert!(rules.natural_regeneration, "Regenerate health is On");
  assert!(
    rules.spectators_generate_chunks,
    "Allow spectators to generate terrain is On"
  );
}

#[test]
fn spec_9_12_1_sleep_percentage_default_100() {
  let (_dir, game) = default_world("sleep");
  let rules = &game.session().expect("a world is open").world.rules;
  assert_eq!(rules.sleep_percentage, 100);
}

#[test]
fn spec_9_12_1_respawn_radius_default_10() {
  let (_dir, game) = default_world("radius");
  let rules = &game.session().expect("a world is open").world.rules;
  assert_eq!(rules.respawn_radius, 10);
}

// Spec 9.13.1: the seed command at level 0. The other level 0 commands
// are DEFER (R115), so they have no checks here.

#[test]
fn spec_9_13_1_seed_at_level_0() {
  let (_dir, mut game) = default_world("seedcmd");
  let seed = game.session().expect("a world is open").level.seed;
  let out = game.run_command("seed").expect("seed runs at level 0");
  assert!(
    out.lines.join("\n").contains(&seed.to_string()),
    "seed output shows the world seed {seed}"
  );
}

// Spec 11.2.2: tick rate and tick thresholds.

#[test]
fn spec_11_2_2_default_rate_is_20_ticks_per_second() {
  let (_dir, mut game) = default_world("rate");
  let start = Instant::now();
  game.frame(start).expect("first frame runs");
  let mut total = 0u32;
  for step in 1..=20u64 {
    let now = start + Duration::from_millis(50 * step);
    total += game.frame(now).expect("frame runs");
  }
  assert_eq!(total, 20, "one second of frames runs 20 ticks");
}

#[test]
fn spec_11_2_2_one_tick_every_50_ms() {
  let (_dir, mut game) = default_world("interval");
  let start = Instant::now();
  game.frame(start).expect("first frame runs");
  let early = game.frame(start + Duration::from_millis(49));
  assert_eq!(early.expect("frame runs"), 0, "49 ms is not a tick");
  let due = game.frame(start + Duration::from_millis(50));
  assert_eq!(due.expect("frame runs"), 1, "50 ms is one tick");
}

#[test]
fn spec_11_2_2_overloaded_at_20_ticks_behind() {
  let (_dir, mut game) = default_world("overload");
  let stats = game.session_mut().expect("a world is open").stats_mut();
  assert!(!stats.overloaded(), "a fresh server is not overloaded");
  stats.note_frame(19);
  assert!(!stats.overloaded(), "19 ticks behind is not overloaded");
  stats.note_frame(1);
  assert!(stats.overloaded(), "20 ticks behind is overloaded");
  assert_eq!(stats.lag(), 20);
}

#[test]
fn spec_11_2_2_overload_warning_not_repeated_at_once() {
  let (_dir, mut game) = default_world("warning");
  let stats = game.session_mut().expect("a world is open").stats_mut();
  stats.note_frame(20);
  assert!(stats.take_warning(), "the first overload warning fires");
  assert!(!stats.take_warning(), "the warning is not repeated at once");
}

#[test]
fn spec_11_2_2_average_tick_smoothing_0_8() {
  let (_dir, mut game) = default_world("smooth");
  let stats = game.session_mut().expect("a world is open").stats_mut();
  stats.record(10.0);
  let first = stats.average_ms();
  assert!(first > 0.0, "a 10 ms tick moves the average");
  stats.record(0.0);
  let second = stats.average_ms();
  assert!(
    (second - 0.8 * first).abs() < EPS,
    "expected {}, actual {second}",
    0.8 * first
  );
}

#[test]
fn spec_11_2_2_stats_span_100_ticks() {
  let (_dir, mut game) = default_world("span");
  let stats = game.session_mut().expect("a world is open").stats_mut();
  for _ in 0..100 {
    stats.record(10.0);
  }
  assert!((stats.span_mean_ms() - 10.0).abs() < EPS, "first span");
  for _ in 0..100 {
    stats.record(30.0);
  }
  assert!(
    (stats.span_mean_ms() - 30.0).abs() < EPS,
    "second span is 30 ms, actual {}",
    stats.span_mean_ms()
  );
}

// Spec 12.10.1: default key bindings.

#[test]
fn spec_12_10_1_movement_bindings() {
  let mut bad = Vec::new();
  let b = &mut bad;
  expect_binding(b, "Walk Forward", "walk_forward", Key::W);
  expect_binding(b, "Strafe Left", "strafe_left", Key::A);
  expect_binding(b, "Walk Backward", "walk_backward", Key::S);
  expect_binding(b, "Strafe Right", "strafe_right", Key::D);
  expect_binding(b, "Jump", "jump", Key::Space);
  expect_binding(b, "Sneak", "sneak", Key::LeftShift);
  expect_binding(b, "Sprint", "sprint", Key::LeftControl);
  assert!(bad.is_empty(), "{}", bad.join("; "));
}

#[test]
fn spec_12_10_1_gameplay_mouse_bindings() {
  let mut bad = Vec::new();
  let b = &mut bad;
  expect_binding(b, "Attack/Destroy", "attack", Key::MouseLeft);
  expect_binding(b, "Use Item/Place", "use_item", Key::MouseRight);
  expect_binding(b, "Pick Block", "pick_block", Key::MouseMiddle);
  assert!(bad.is_empty(), "{}", bad.join("; "));
}

#[test]
fn spec_12_10_1_inventory_bindings() {
  let mut bad = Vec::new();
  let b = &mut bad;
  expect_binding(b, "Open/Close Inventory", "inventory", Key::E);
  expect_binding(b, "Swap Off Hand", "swap_off_hand", Key::F);
  expect_binding(b, "Drop Selected Item", "drop_item", Key::Q);
  let digits = [
    Key::Digit1,
    Key::Digit2,
    Key::Digit3,
    Key::Digit4,
    Key::Digit5,
    Key::Digit6,
    Key::Digit7,
    Key::Digit8,
    Key::Digit9,
  ];
  for (i, key) in digits.into_iter().enumerate() {
    let action = format!("hotbar_{}", i + 1);
    expect_binding(b, "Hotbar Slot", &action, key);
  }
  assert!(bad.is_empty(), "{}", bad.join("; "));
}

#[test]
fn spec_12_10_1_multiplayer_bindings() {
  // Friends Screen (O) and Social Interactions (P) are not checked: both
  // screens are DEFER (12.3.5, 12.3.6; R116).
  let mut bad = Vec::new();
  let b = &mut bad;
  expect_binding(b, "Open Chat", "open_chat", Key::T);
  expect_binding(b, "Open Command", "open_command", Key::Slash);
  assert!(bad.is_empty(), "{}", bad.join("; "));
}

#[test]
fn spec_12_10_1_miscellaneous_bindings() {
  // Toggle Fullscreen (F11), Advancements (L), Quick Actions (G) and
  // Toggle Spectator Shader Effects (F4) are not checked (R116).
  let mut bad = Vec::new();
  let b = &mut bad;
  expect_binding(b, "Take Screenshot", "take_screenshot", Key::F2);
  expect_binding(b, "Toggle Perspective", "toggle_perspective", Key::F5);
  expect_binding(b, "Toggle GUI", "toggle_gui", Key::F1);
  assert!(bad.is_empty(), "{}", bad.join("; "));
}

// Spec 12.10.1: Save Hotbar Activator (C), Load Hotbar Activator (X),
// and Select On Hotbar (middle mouse) are SHOULD features and DEFER for
// v1 (R118), so they have no checks here.

#[test]
fn spec_12_10_1_debug_overlay_on_f3() {
  let mut bad = Vec::new();
  let b = &mut bad;
  expect_binding(b, "Toggle Overlay", "debug_overlay", Key::F3);
  assert!(bad.is_empty(), "{}", bad.join("; "));
}
