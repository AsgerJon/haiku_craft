//! The pop of a totem as the player sees it, and the command `totem`
//! (features/totem_of_undying.md; R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};

use haiku_audio::Audio;
use haiku_content::{Content, DamageSource, DamageType, ItemKind};
use haiku_core::Rng;
use haiku_game::{CommandError, CreateWorldOptions, Game, GameConfig};
use haiku_items::{Hand, ItemStack};
use haiku_player::{TotemAnimation, TotemFrames, TotemLibrary};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A new and empty scratch folder.
fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_totem_{tag}_{}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("the old scratch dir can be removed");
  }
  fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

/// A game in the folder `dir`, with no world.
fn start(dir: &Path) -> Game {
  let config = GameConfig::in_game_dir(dir.to_path_buf(), 1);
  Game::new(config, Content::get(), Audio::silent()).expect("game starts")
}

/// A new world in the folder `dir`, with or without commands.
fn open(dir: &Path, commands_allowed: bool) -> Game {
  let mut game = start(dir);
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  options.commands_allowed = commands_allowed;
  game.create_world(options).expect("world created");
  game
}

/// The animations `names` of a pack, which play in this order.
fn library(names: &[&str]) -> TotemLibrary {
  let animations = names
    .iter()
    .zip(1..)
    .map(|(name, order)| {
      let frames = TotemFrames::Files(Vec::new());
      let mut animation = TotemAnimation::new(name, frames);
      animation.order = Some(order);
      animation
    })
    .collect();
  TotemLibrary::new(animations, Vec::new())
}

/// The names of the pictures to draw and the ticks they have run.
fn shown(game: &Game) -> Vec<(String, f32)> {
  let session = game.session().expect("a world is open");
  session
    .totem_views(0.0)
    .iter()
    .map(|view| (view.animation.name.clone(), view.elapsed))
    .collect()
}

/// Puts a totem in the off hand.
fn hold_totem(game: &mut Game) {
  let totem = ItemStack::of(ItemKind::TotemOfUndying, 1, Content::get());
  let session = game.session_mut().expect("a world is open");
  *session.player.inventory.hand_mut(Hand::Off) = Some(totem);
}

/// Hurts the player with more than he can bear.
fn strike(game: &mut Game) {
  let src = DamageSource::new(DamageType::Magic);
  let mut rng = Rng::new(0);
  let session = game.session_mut().expect("a world is open");
  session.player.hurt(&src, 1000.0, &mut session.world, &mut rng);
}

/// Runs `line` and returns its lines.
fn run(game: &mut Game, line: &str) -> Vec<String> {
  let result = game.run_command(line);
  result.unwrap_or_else(|e| panic!("{line}: {e}")).lines
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r580_a_spent_totem_shows_its_flight_for_40_ticks() {
  let mut game = open(&scratch("flight"), false);
  game.tick().expect("the game ticks");
  assert!(shown(&game).is_empty(), "no pop, no picture");
  hold_totem(&mut game);
  strike(&mut game);
  game.tick().expect("the game ticks");
  assert_eq!(shown(&game), [("built_in".to_string(), 0.0)]);
  let session = game.session().expect("a world is open");
  assert!(!session.player.dead, "the totem saved him");
  assert!(session.player.inventory.hand(Hand::Off).is_none());
  for tick in 1..40 {
    game.tick().expect("the game ticks");
    assert_eq!(shown(&game)[0].1, tick as f32);
  }
  game.tick().expect("the game ticks");
  assert!(shown(&game).is_empty(), "40 ticks are over");
}

#[test]
fn r580_a_second_pop_starts_anew() {
  let mut game = open(&scratch("second"), false);
  for _ in 0..2 {
    hold_totem(&mut game);
    strike(&mut game);
    game.tick().expect("the game ticks");
    assert_eq!(shown(&game), [("built_in".to_string(), 0.0)]);
    for _ in 0..15 {
      game.tick().expect("the game ticks");
    }
    assert_eq!(shown(&game)[0].1, 15.0);
  }
}

#[test]
fn r580_a_preview_spends_no_totem_and_hurts_nobody() {
  let mut game = open(&scratch("preview"), true);
  hold_totem(&mut game);
  let health = game.session().expect("a world is open").player.health;
  let played = run(&mut game, "totem play");
  assert_eq!(played, ["Playing the totem animation built_in"]);
  assert_eq!(shown(&game).len(), 1);
  let session = game.session().expect("a world is open");
  assert_eq!(session.player.health, health);
  assert!(session.player.inventory.hand(Hand::Off).is_some());
  assert_eq!(run(&mut game, "totem stop"), ["Stopped the totem animation"]);
  assert!(shown(&game).is_empty());
  let again = run(&mut game, "totem stop");
  assert_eq!(again, ["No totem animation is playing"]);
}

#[test]
fn r580_the_command_plays_by_name_and_needs_permission() {
  let mut game = open(&scratch("name"), true);
  game.set_totem_library(library(&["a", "b"]));
  run(&mut game, "totem play b");
  assert_eq!(shown(&game), [("b".to_string(), 0.0)]);
  let unknown = game.run_command("totem play c");
  assert!(matches!(unknown, Err(CommandError::Failed(_))), "{unknown:?}");
  let info = run(&mut game, "totem info");
  assert_eq!(info[1], "1. a: 40 ticks, keyframes (next)");
  let mut game = open(&scratch("refused"), false);
  let refused = game.run_command("totem play");
  assert!(matches!(
    refused,
    Err(CommandError::PermissionDenied { .. })
  ));
}

#[test]
fn r580_the_turns_go_on_in_the_next_world_and_after_a_restart() {
  let dir = scratch("turns");
  let mut game = open(&dir, true);
  game.set_totem_library(library(&["a", "b", "c"]));
  run(&mut game, "totem play");
  assert_eq!(shown(&game), [("a".to_string(), 0.0)]);
  game.save_and_quit().expect("the world closes");
  assert_eq!(game.settings.totem_next, "b");
  let mut options = CreateWorldOptions::defaults();
  options.name = "second".to_string();
  options.seed_text = "haiku".to_string();
  options.commands_allowed = true;
  game.create_world(options).expect("a second world");
  assert!(shown(&game).is_empty(), "the pop ended with its world");
  run(&mut game, "totem play");
  assert_eq!(shown(&game), [("b".to_string(), 0.0)]);
  game.shutdown().expect("the game ends");
  let game = start(&dir);
  assert_eq!(game.settings.totem_next, "c");
}
