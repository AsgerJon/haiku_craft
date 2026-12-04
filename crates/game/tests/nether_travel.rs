//! A trip through a Nether Portal and back (Spec 1.3.2 to 1.3.5, R249):
//! a lit frame carries the player to the Nether, where a new portal is
//! built, and stepping back in returns them to the portal they left.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::{BlockKind, Content};
use haiku_core::{BlockPos, DimensionId, DimensionType, Vec3};
use haiku_game::{CreateWorldOptions, Game, GameConfig, Session};
use haiku_player::GameMode;
use haiku_world::{PortalFrame, SetBlockFlags};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How long a wait for the game may take, in seconds.
const WAIT_SECS: u64 = 300;

/// The render distance of the test world, in chunks, kept small so that
/// the terrain loads quickly.
const TEST_RENDER_DISTANCE: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_nether_{tag}_{}", std::process::id()));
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
fn wait_until(game: &mut Game, what: &str, done: impl Fn(&Session) -> bool) {
  let started = Instant::now();
  while !game.session().is_some_and(&done) {
    assert!(
      started.elapsed() < Duration::from_secs(WAIT_SECS),
      "gave up waiting for {what}"
    );
    game.tick().expect("the game ticks");
    thread::sleep(Duration::from_millis(2));
  }
}

/// Writes `kind` at `pos`, which is loaded.
fn put(session: &mut Session, pos: BlockPos, kind: BlockKind) {
  let s = session.world.content().blocks.default_state(kind);
  session
    .world
    .set_block(pos, s, SetBlockFlags::DEFAULT)
    .expect("the cell is loaded");
}

/// Builds a 2 by 3 Obsidian frame along x whose opening's corner is
/// `corner`, clearing the opening.
fn build_frame(session: &mut Session, corner: BlockPos) {
  for a in -1..=2 {
    for up in -1..=3 {
      let p = BlockPos::new(corner.x + a, corner.y + up, corner.z);
      let edge = a == -1 || a == 2 || up == -1 || up == 3;
      let kind = if edge {
        BlockKind::Obsidian
      } else {
        BlockKind::Air
      };
      put(session, p, kind);
    }
  }
}

/// Puts the player at `feet`, at rest.
fn place(session: &mut Session, feet: Vec3) {
  let body = &mut session.player.body;
  body.pos = feet;
  body.prev_pos = feet;
  body.velocity = Vec3::ZERO;
}

/// The opening of the portal the player stands in.
fn standing_in(session: &Session) -> Option<PortalFrame> {
  let feet = BlockPos::containing(session.player.body.pos);
  session.world.portal_frame_at(feet)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn spec_1_3_5_a_portal_trip_to_the_nether_and_back() {
  let mut game = open("trip");
  wait_until(&mut game, "the spawn to load", |s| s.spawn_ready());
  let (lit, marker) = {
    let session = game.session_mut().expect("world");
    session.player.set_game_mode(GameMode::Creative);
    let feet = BlockPos::containing(session.player.body.pos);
    let corner = BlockPos::new(feet.x + 3, feet.y + 1, feet.z);
    build_frame(session, corner);
    let marker = BlockPos::new(corner.x, corner.y + 6, corner.z);
    put(session, marker, BlockKind::Glowstone);
    let lit = session.world.light_portal(corner).expect("the frame lights");
    place(session, lit.arrival_feet());
    (lit, marker)
  };
  wait_until(&mut game, "the arrival in the Nether", |s| {
    s.dimension() == DimensionId::Nether && !s.arriving() && s.spawn_ready()
  });
  let there = {
    let session = game.session().expect("world");
    assert_eq!(session.world.dimension, DimensionType::NETHER);
    standing_in(session).expect("the player stands in a Nether portal")
  };
  // The arrival portal's cooldown holds while the player stands in it, so
  // the player steps out, waits, and steps back in.
  {
    let session = game.session_mut().expect("world");
    let out = there.arrival_feet() + Vec3::new(0.0, 0.0, 3.0);
    place(session, out);
  }
  for _ in 0..15 {
    game.tick().expect("the game ticks");
  }
  {
    let session = game.session_mut().expect("world");
    place(session, there.arrival_feet());
  }
  wait_until(&mut game, "the return to the Overworld", |s| {
    s.dimension() == DimensionId::Overworld
      && !s.arriving()
      && s.spawn_ready()
  });
  let session = game.session().expect("world");
  let back = standing_in(session).expect("the player is back in a portal");
  assert_eq!(back.corner, lit.corner, "the old portal was not found");
  let kept = session.world.block(marker).map(|s| {
    session.world.content().blocks.kind_of(s)
  });
  assert_eq!(kept, Some(BlockKind::Glowstone), "the Overworld was not kept");
}
