//! The input path of the game, driven through the same events the window
//! sends: walking with a held key, and mining a block with a held button.
//! Each test runs on a clean stage, so terrain does not block the player
//! (Spec 4.1.1, 6.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use haiku_content::ItemKind;
use haiku_content::{BlockKind, Content, RockKind};
use haiku_core::{BlockPos, Vec3};
use haiku_game::{CreateWorldOptions, Game, GameConfig, InputEvent, Key};
use haiku_items::{Hand, ItemStack};
use haiku_world::SetBlockFlags;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

fn scratch(tag: &str) -> PathBuf {
  let dir = std::env::temp_dir()
    .join(format!("haiku_input_{tag}_{}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("the old scratch dir can be removed");
  }
  fs::create_dir_all(&dir).expect("scratch dir");
  dir
}

fn open(tag: &str) -> Game {
  let config = GameConfig::in_game_dir(scratch(tag), 1);
  let mut game = Game::new(config, Content::get()).expect("game starts");
  let mut options = CreateWorldOptions::defaults();
  options.seed_text = "haiku".to_string();
  game.create_world(options).expect("world created");
  game
}

/// Ticks until no menu is open, or gives up after the time limit.
fn wait_for_control(game: &mut Game) {
  let started = Instant::now();
  while !game.mouse_grabbed() {
    assert!(started.elapsed() < Duration::from_secs(300), "no control");
    game.tick().expect("tick");
    thread::sleep(Duration::from_millis(2));
  }
}

/// A flat stone floor under the player, with air above it, so nothing
/// blocks the walk or the look.
fn clear_stage(game: &mut Game) -> BlockPos {
  clear_stage_of(game, 4)
}

/// The same stage, `radius` blocks out from the player in each direction.
fn clear_stage_of(game: &mut Game, radius: i32) -> BlockPos {
  let c = Content::get();
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  let air = c.blocks.default_state(BlockKind::Air);
  let session = game.session_mut().expect("world");
  let feet = session.player.body.pos;
  let (cx, fy, cz) = (
    feet.x.floor() as i32,
    feet.y.floor() as i32,
    feet.z.floor() as i32,
  );
  for x in cx - radius..=cx + radius {
    for z in cz - radius..=cz + radius {
      session
        .world
        .set_block(BlockPos::new(x, fy - 1, z), stone, SetBlockFlags::RAW)
        .expect("floor");
      for y in fy..fy + 4 {
        session
          .world
          .set_block(BlockPos::new(x, y, z), air, SetBlockFlags::RAW)
          .expect("air");
      }
    }
  }
  BlockPos::new(cx, fy - 1, cz)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn holding_w_walks_on_open_ground() {
  let mut game = open("walk");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  let start = game.session().expect("world").player.body.pos.z;
  game
    .handle_input(InputEvent::KeyDown {
      key: Key::W,
      repeat: false,
    })
    .expect("key down");
  for _ in 0..24 {
    game.tick().expect("tick");
  }
  game
    .handle_input(InputEvent::KeyUp(Key::W))
    .expect("key up");
  let end = game.session().expect("world").player.body.pos.z;
  assert!(
    end - start > 2.0,
    "holding W for 24 ticks moved only {:.3} blocks",
    end - start
  );
}

#[test]
fn holding_the_button_mines_stone_and_keeps_swinging() {
  let mut game = open("mine");
  wait_for_control(&mut game);
  let target = clear_stage(&mut game);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  let mut looks = 0;
  while game.session().expect("world").player.look().y > -0.95 && looks < 400
  {
    game
      .handle_input(InputEvent::MouseMove { dx: 0.0, dy: 40.0 })
      .expect("look");
    game.tick().expect("tick");
    looks += 1;
  }
  game
    .handle_input(InputEvent::KeyDown {
      key: Key::MouseLeft,
      repeat: false,
    })
    .expect("button down");
  let mut broke = false;
  let mut widest_swing = 0;
  for _ in 0..400 {
    game.tick().expect("tick");
    let session = game.session().expect("world");
    if session.player.mining.is_some() {
      widest_swing = widest_swing.max(session.player.ticks_since_swing);
    }
    let state = session.world.block(target).expect("loaded");
    if state == Content::get().blocks.default_state(BlockKind::Air) {
      broke = true;
      break;
    }
  }
  game
    .handle_input(InputEvent::KeyUp(Key::MouseLeft))
    .expect("button up");
  assert!(
    broke,
    "holding the button for 400 ticks did not break stone"
  );
  assert!(
    widest_swing < 6,
    "the swing stopped looping while mining: {widest_swing} ticks"
  );
}

#[test]
fn right_click_places_the_held_block_in_front() {
  let mut game = open("place");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  let c = Content::get();
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  let air = c.blocks.default_state(BlockKind::Air);
  // Everything is placed relative to the player, since the spawn moves
  // with the terrain.
  let (cx, fy, cz) = {
    let feet = game.session().expect("world").player.body.pos;
    (
      feet.x.floor() as i32,
      feet.y.floor() as i32,
      feet.z.floor() as i32,
    )
  };
  {
    let session = game.session_mut().expect("world");
    for x in cx - 4..=cx + 4 {
      for y in fy..=fy + 2 {
        session
          .world
          .set_block(BlockPos::new(x, y, cz + 5), stone, SetBlockFlags::RAW)
          .expect("wall");
      }
    }
    session.player.body.pos =
      Vec3::new(cx as f64 + 0.5, fy as f64, cz as f64 + 2.5);
    *session.player.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(
      ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
      64,
      c,
    ));
  }
  for _ in 0..20 {
    game.tick().expect("settle");
  }
  let cell = BlockPos::new(cx, fy + 1, cz + 4);
  let before = game.session().expect("world").world.block(cell);
  assert_eq!(before, Some(air), "the cell in front starts as air");
  game
    .handle_input(InputEvent::KeyDown {
      key: Key::MouseRight,
      repeat: false,
    })
    .expect("button down");
  for _ in 0..5 {
    game.tick().expect("tick");
  }
  game
    .handle_input(InputEvent::KeyUp(Key::MouseRight))
    .expect("button up");
  let session = game.session().expect("world");
  let after = session.world.block(cell);
  assert_eq!(after, Some(stone), "right click must place the held stone");
  let left = session.player.inventory.hand(Hand::Main).map(|s| s.count);
  assert_eq!(
    left,
    Some(63),
    "placing one block must use one from the stack"
  );
}

#[test]
fn right_click_places_a_block_held_in_the_off_hand() {
  let mut game = open("offhand");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  let c = Content::get();
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  let air = c.blocks.default_state(BlockKind::Air);
  let (cx, fy, cz) = {
    let feet = game.session().expect("world").player.body.pos;
    (
      feet.x.floor() as i32,
      feet.y.floor() as i32,
      feet.z.floor() as i32,
    )
  };
  {
    let session = game.session_mut().expect("world");
    for x in cx - 4..=cx + 4 {
      for y in fy..=fy + 2 {
        session
          .world
          .set_block(BlockPos::new(x, y, cz + 5), stone, SetBlockFlags::RAW)
          .expect("wall");
      }
    }
    session.player.body.pos =
      Vec3::new(cx as f64 + 0.5, fy as f64, cz as f64 + 2.5);
    // The main hand is empty; the stone is in the off hand only.
    *session.player.inventory.hand_mut(Hand::Off) = Some(ItemStack::of(
      ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
      64,
      c,
    ));
  }
  for _ in 0..20 {
    game.tick().expect("settle");
  }
  let cell = BlockPos::new(cx, fy + 1, cz + 4);
  assert_eq!(
    game.session().expect("world").world.block(cell),
    Some(air),
    "the cell in front starts as air"
  );
  game
    .handle_input(InputEvent::KeyDown {
      key: Key::MouseRight,
      repeat: false,
    })
    .expect("button down");
  for _ in 0..5 {
    game.tick().expect("tick");
  }
  game
    .handle_input(InputEvent::KeyUp(Key::MouseRight))
    .expect("button up");
  let session = game.session().expect("world");
  assert_eq!(
    session.world.block(cell),
    Some(stone),
    "right click must place the stone held in the off hand"
  );
  let left = session.player.inventory.hand(Hand::Off).map(|s| s.count);
  assert_eq!(
    left,
    Some(63),
    "placing one block uses one from the off hand"
  );
}

/// The signed angle, in degrees, from `from` to `to` on the ground plane.
fn angle_between(from: (f64, f64), to: (f64, f64)) -> f64 {
  let cross = from.0 * to.1 - from.1 * to.0;
  let dot = from.0 * to.0 + from.1 * to.1;
  cross.atan2(dot).to_degrees()
}

/// The ground-plane look direction of the player, as (x, z).
fn look_ground(game: &Game) -> (f64, f64) {
  let look = game.session().expect("world").player.look();
  (look.x, look.z)
}

/// Puts the player back in the middle of the stage and lets it settle.
fn recentre(game: &mut Game) {
  {
    let session = game.session_mut().expect("world");
    let p = session.player.body.pos;
    session.player.body.pos = Vec3::new(0.5, p.y, 0.5);
  }
  for _ in 0..4 {
    game.tick().expect("settle");
  }
}

/// Holds `key` for `ticks` ticks and returns the walked (x, z) path.
fn hold_and_walk(game: &mut Game, key: Key, ticks: u32) -> (f64, f64) {
  let before = game.session().expect("world").player.body.pos;
  game
    .handle_input(InputEvent::KeyDown { key, repeat: false })
    .expect("key down");
  for _ in 0..ticks {
    game.tick().expect("tick");
  }
  game.handle_input(InputEvent::KeyUp(key)).expect("key up");
  let after = game.session().expect("world").player.body.pos;
  (after.x - before.x, after.z - before.z)
}

#[test]
fn walking_adds_the_distance_walked_for_the_bob() {
  let mut game = open("bob");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  let before = game.session().expect("world").player.walked;
  let walked = hold_and_walk(&mut game, Key::W, 20);
  let after = game.session().expect("world").player.walked;
  let length = (walked.0 * walked.0 + walked.1 * walked.1).sqrt();
  assert!(length > 1.0, "the walk covered {length:.3} blocks");
  assert!(
    (after - before - length).abs() < 1e-6,
    "distance walked {} for a walk of {length}",
    after - before
  );
}

/// Holds `keys` for `warm` ticks, then returns the blocks covered per
/// tick over the next `ticks`, measured across the ground only.
fn blocks_per_tick(
  game: &mut Game,
  keys: &[Key],
  warm: u32,
  ticks: u32,
) -> f64 {
  for &key in keys {
    game
      .handle_input(InputEvent::KeyDown { key, repeat: false })
      .expect("key down");
  }
  for _ in 0..warm {
    game.tick().expect("warm up");
  }
  let before = game.session().expect("world").player.body.pos;
  for _ in 0..ticks {
    game.tick().expect("tick");
  }
  let after = game.session().expect("world").player.body.pos;
  for &key in keys {
    game.handle_input(InputEvent::KeyUp(key)).expect("key up");
  }
  let (dx, dz) = (after.x - before.x, after.z - before.z);
  (dx * dx + dz * dz).sqrt() / f64::from(ticks)
}

#[test]
fn sprinting_covers_more_ground_than_walking() {
  let mut game = open("sprint");
  wait_for_control(&mut game);
  clear_stage_of(&mut game, 20);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  let walk = blocks_per_tick(&mut game, &[Key::W], 20, 20);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  let sprint =
    blocks_per_tick(&mut game, &[Key::W, Key::LeftControl], 20, 20);
  assert!(
    sprint > walk * 1.2,
    "sprint covers {sprint:.3} blocks a tick, walk {walk:.3}"
  );
}

#[test]
fn walking_forward_follows_the_view_at_every_yaw() {
  let mut game = open("yaw");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  for step in 0..8 {
    game
      .handle_input(InputEvent::MouseMove { dx: 60.0, dy: 0.0 })
      .expect("turn");
    game.tick().expect("tick");
    recentre(&mut game);
    let look = look_ground(&game);
    let walked = hold_and_walk(&mut game, Key::W, 8);
    let length = (walked.0 * walked.0 + walked.1 * walked.1).sqrt();
    let off = angle_between(look, walked);
    assert!(length > 1.0, "step {step}: walked only {length:.3} blocks");
    assert!(
      off.abs() < 10.0,
      "step {step}: walking is {off:.1} degrees off the view"
    );
  }
}

#[test]
fn strafing_right_goes_to_the_right_of_the_view() {
  let mut game = open("strafe");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  for step in 0..4 {
    game
      .handle_input(InputEvent::MouseMove { dx: 90.0, dy: 0.0 })
      .expect("turn");
    game.tick().expect("tick");
    recentre(&mut game);
    let (lx, lz) = look_ground(&game);
    let right = (-lz, lx);
    let walked = hold_and_walk(&mut game, Key::D, 8);
    let along = walked.0 * right.0 + walked.1 * right.1;
    assert!(
      along > 1.0,
      "step {step}: D walked {along:.3} along the right of the view"
    );
  }
}

#[test]
fn moving_the_mouse_right_turns_the_view_right() {
  let mut game = open("turn");
  wait_for_control(&mut game);
  clear_stage(&mut game);
  for _ in 0..40 {
    game.tick().expect("settle");
  }
  let (lx, lz) = look_ground(&game);
  let right = (-lz, lx);
  game
    .handle_input(InputEvent::MouseMove { dx: 60.0, dy: 0.0 })
    .expect("turn");
  game.tick().expect("tick");
  let (nx, nz) = look_ground(&game);
  let toward_right = nx * right.0 + nz * right.1;
  assert!(
    toward_right > 0.0,
    "a mouse move right turned the view away from the right"
  );
}
