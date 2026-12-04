//! A respawn after a far teleport: the spawn area is not loaded when the
//! player dies, and the respawn must wait for it instead of panicking
//! (R166).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_core::Vec3;
use haiku_game::{CreateWorldOptions, Game, GameConfig};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How long a wait for the game may take, in seconds.
const WAIT_SECS: u64 = 120;

/// How far from the world spawn, in blocks, a respawn may land: the
/// respawn radius plus a block for the centre of the column.
const LANDING_REACH: f64 = 12.0;

/// The render distance of the test world, in chunks, kept small so that
/// the terrain around the far teleport loads quickly.
const TEST_RENDER_DISTANCE: u32 = 2;

/// Where the player is taken: far from the spawn, so that the spawn chunks
/// unload.
const FAR: Vec3 = Vec3::new(200.5, 220.0, 200.5);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_respawn_{tag}_{}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("the old scratch dir can be removed");
  }
  fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

fn open(tag: &str) -> Game {
  let config = GameConfig::in_game_dir(scratch(tag), 1);
  let mut game =
    Game::new(config, Content::get(), Audio::silent()).expect("game starts");
  game.settings.render_distance = TEST_RENDER_DISTANCE;
  game.settings.simulation_distance = TEST_RENDER_DISTANCE;
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  game.create_world(options).expect("world created");
  game
}

/// Ticks the game until `done` holds for the open session, or the time
/// limit passes.
fn wait_until(game: &mut Game, what: &str, done: impl Fn(&Game) -> bool) {
  let started = Instant::now();
  while !done(game) {
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "gave up waiting for {what}"
    );
    game.tick().expect("the game ticks");
    thread::sleep(Duration::from_millis(2));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn a_respawn_after_a_far_teleport_waits_for_the_spawn_area() {
  let mut game = open("far");
  wait_until(&mut game, "the spawn to load", |g| {
    g.session().is_some_and(|s| s.spawn_ready())
  });
  let spawn = game.session().expect("world").world.spawn;
  {
    let session = game.session_mut().expect("world");
    session.player.body.pos = FAR;
    session.player.body.prev_pos = FAR;
    session.player.health = 0.0;
  }
  wait_until(&mut game, "the death", |g| {
    g.session().is_some_and(|s| s.player.dead)
  });
  game.session_mut().expect("world").respawn();
  wait_until(&mut game, "the respawn", |g| {
    g.session().is_some_and(|s| !s.player.dead)
  });
  let feet = game.session().expect("world").player.body.pos;
  let dx = feet.x - f64::from(spawn.x);
  let dz = feet.z - f64::from(spawn.z);
  let reach = (dx * dx + dz * dz).sqrt();
  assert!(
    reach <= LANDING_REACH,
    "the respawn landed {reach:.1} blocks from the spawn"
  );
}
