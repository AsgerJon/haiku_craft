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
use haiku_content::{Content, DamageSource, DamageType, StatusEffect};
use haiku_core::{Rng, Vec3};
use haiku_game::{CreateWorldOptions, Game, GameConfig};
use haiku_player::EffectInstance;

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

#[test]
fn r597_l7_a_death_and_the_respawn_after_it_leave_no_effect_icon() {
  let mut game = open("effect_icons");
  wait_until(&mut game, "the spawn to load", |g| {
    g.session().is_some_and(|s| s.spawn_ready())
  });
  {
    let session = game.session_mut().expect("world");
    let player = &mut session.player;
    player.effects.add(EffectInstance::timed(StatusEffect::Speed, 0, 9000));
    player.effects.add(EffectInstance::timed(StatusEffect::Luck, 0, 1));
    player.effects.tick(false);
    assert_eq!(player.shown_effects(true).len(), 2, "one of them in red");
    let blow = DamageSource::new(DamageType::GenericKill);
    player.hurt(&blow, 1000.0, &mut session.world, &mut Rng::new(1));
    assert!(player.dead, "the blow kills");
  }
  game.tick().expect("the game ticks");
  let shown = |game: &Game| {
    let player = &game.session().expect("world").player;
    player.shown_effects(true).len()
  };
  assert_eq!(shown(&game), 0, "the death takes the icons");
  game.session_mut().expect("world").respawn();
  wait_until(&mut game, "the respawn", |g| {
    g.session().is_some_and(|s| !s.player.dead)
  });
  assert_eq!(shown(&game), 0, "nothing of the first life lingers");
}

#[test]
fn r572_the_player_looks_the_way_of_the_spawn_after_a_respawn() {
  // A respawn from far off waits for its chunks and so comes inside a
  // tick, whose input still carries the look of the death.
  for (tag, far) in [("look_near", false), ("look_far", true)] {
    let mut game = open(tag);
    wait_until(&mut game, "the spawn to load", |g| {
      g.session().is_some_and(|s| s.spawn_ready())
    });
    // He looks down as he dies.
    game.set_look(0.0, 60.0);
    {
      let session = game.session_mut().expect("world");
      if far {
        session.player.body.pos = FAR;
        session.player.body.prev_pos = FAR;
      }
      session.world.spawn_angle = 90.0;
      session.player.health = 0.0;
    }
    wait_until(&mut game, "the death", |g| {
      g.session().is_some_and(|s| s.player.dead)
    });
    game.session_mut().expect("world").respawn();
    wait_until(&mut game, "the respawn", |g| {
      g.session().is_some_and(|s| !s.player.dead)
    });
    // The look of the next input is the game's own; it has taken this.
    for _ in 0..3 {
      game.tick().expect("the game ticks");
    }
    let body = &game.session().expect("world").player.body;
    assert_eq!(body.yaw, 90.0, "{tag}: the yaw of the world spawn");
    assert_eq!(body.pitch, 0.0, "{tag}: a respawn levels the look");
  }
}
