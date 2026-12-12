//! What a save keeps of a world's history (R550): a world is created,
//! played and left through the game, and the world list reads it back.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_game::{CreateWorldOptions, Game, GameConfig};
use haiku_save::SaveLayout;
use haiku_world::{GameRuleKey, GameRuleValue};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The present moment in Unix milliseconds.
fn now() -> u64 {
  let since = SystemTime::now().duration_since(UNIX_EPOCH);
  u64::try_from(since.expect("after 1970").as_millis()).expect("fits")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r550_a_played_world_lists_its_times_and_rules() {
  let dir = std::env::temp_dir()
    .join(format!("haiku_world_info_{}", std::process::id()));
  fs::create_dir_all(&dir).expect("scratch dir");
  let config = GameConfig::in_game_dir(dir.clone(), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  let before = now();
  game.create_world(options).expect("world created");
  let created = now();
  let started = Instant::now();
  while game.session().expect("a session").world.game_time < 20 {
    assert!(started.elapsed() < Duration::from_secs(300), "no play");
    game.tick().expect("tick");
    thread::sleep(Duration::from_millis(1));
  }
  let session = game.session_mut().expect("a session");
  session
    .world
    .rules
    .set(GameRuleKey::KeepInventory, GameRuleValue::Bool(true))
    .expect("an on/off rule");
  let ticks = session.world.game_time;
  game.save_and_quit().expect("saved");
  let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
  let worlds = layout.list_worlds().expect("the saves are read");
  assert_eq!(worlds.len(), 1);
  let world = worlds[0].as_ref().expect("a whole world");
  let born = world.created_ms.expect("a new world knows its creation");
  assert!((before..=created).contains(&born));
  assert!((born..=now()).contains(&world.last_played_ms));
  assert!(world.played_ticks >= ticks);
  assert_eq!(
    world.changed_rules,
    [(GameRuleKey::KeepInventory, GameRuleValue::Bool(true))]
  );
  fs::remove_dir_all(&dir).expect("the scratch dir can be removed");
}
