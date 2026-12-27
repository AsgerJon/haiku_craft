//! Frame bench: times the parts of drawn frames of a fresh world, with a
//! chosen number of mobs in view (lag stage 15).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::{Content, MobKind};
use haiku_core::{BlockPos, Rng, Vec3};
use haiku_game::{CreateWorldOptions, Game, GameConfig, GameError};
use haiku_mobs::{SpawnReason, SummonError};
use haiku_player::GameMode;
use haiku_render::{write_png, Renderer};
use haiku_world::Difficulty;

use crate::app_error::AppError;
use crate::bench_frame::BenchFrame;
use crate::bench_report::BenchReport;
use crate::frame_bench_options::FrameBenchOptions;
use crate::headless::{new_world_options, scene_of, shot_settings};
use crate::hud_bridge::hud_state;
use crate::texture_setup::{
  apply_armour, apply_mob_looks, apply_mob_skins, load_textures,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The world folder name that a bench run creates. Own value.
const BENCH_FOLDER: &str = "bench_world";

/// The start of the temporary folder name of a bench run. Own value.
const BENCH_ROOT_PREFIX: &str = "haiku_craft_bench_";

/// The seed text of a bench without `--seed`, so that runs compare. Own
/// value.
const BENCH_SEED: &str = "1";

/// The window width of a bench without `--size`. Own value.
const DEFAULT_WIDTH: u32 = 1280;

/// The window height of a bench without `--size`. Own value.
const DEFAULT_HEIGHT: u32 = 720;

/// The most ticks a bench waits for its terrain. Own value.
const MAX_LOAD_TICKS: u64 = 60_000;

/// The pause between the ticks of the load, so the workers can run. Own
/// value.
const LOAD_POLL: Duration = Duration::from_millis(2);

/// The frames drawn and thrown away before the timed ones. Own value.
const WARM_UP_FRAMES: u64 = 10;

/// The mobs in one row in front of the player. Own value.
const ROW_LENGTH: u32 = 10;

/// The distance of the first row of mobs from the eye, in blocks. Own
/// value.
const FIRST_ROW: f64 = 6.0;

/// The distance between two rows of mobs, in blocks. Own value.
const ROW_STEP: f64 = 2.5;

/// The distance between two mobs of a row, in blocks. Own value.
const COLUMN_STEP: f64 = 1.5;

/// How far below the eye the feet of a mob start, in blocks. Own value.
const FEET_DROP: f64 = 1.5;

/// The most blocks a mob is lifted to find free space. Own value.
const MAX_LIFT: u32 = 64;

/// The world clock of a bench without `--time`, in ticks: noon, so that
/// every run shoots the same light. Own value.
const DEFAULT_TIME: u64 = 6000;

/// The kinds of mob a bench places, in turn, so that one picture shows
/// each of them. Own choice.
const BENCH_KINDS: [MobKind; 4] = [
  MobKind::Zombie,
  MobKind::Skeleton,
  MobKind::Creeper,
  MobKind::WitherSkeleton,
];

/// The seed of the mobs' own rolls (the facing, and a zombie being a
/// baby), so that every run places the same mobs. Own value.
const MOB_SEED: u64 = 7;

/// The steps a timed frame runs on the GPU, as the report says them. Own
/// text.
const GPU_STEPS: &str =
  "world, hud, overlay upload, composite at window size into an \
   offscreen Bgra8Unorm target, gpu wait; no readback, no present";

/// How far south of the Gatehouse door the `--gatehouse` view point
/// lies, in cells. Own value, R542.
const GATEHOUSE_BACK: i32 = 44;

/// How far above the plaza the `--gatehouse` view point lies, in cells.
/// Own value, R542.
const GATEHOUSE_UP: i32 = 14;

/// The yaw of the `--gatehouse` view: north, toward the door, which
/// faces south (R529). Yaw 0 looks south.
const GATEHOUSE_YAW: f32 = 180.0;

/// The pitch of the `--gatehouse` view, slightly downward. Own value,
/// R542.
const GATEHOUSE_PITCH: f32 = 4.0;

/// The steps a timed frame runs on the CPU (`--cpu`), as the report says
/// them. Own text.
const CPU_STEPS: &str =
  "world, hud with the composite on the CPU, present as the scaling \
   into a window buffer; no overlay upload, no GPU composite, no gpu \
   wait, no readback";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Times `options.frames` frames of a fresh world and prints the mean
/// and the range of each part (lag stage 15).
///
/// The world is made in a temporary game folder, which is deleted when
/// the run ends. The frames are drawn on the GPU, as the window draws
/// them, unless `options.cpu` asks for the CPU path. No tick runs between
/// the timed frames.
///
/// A timed frame on the GPU runs the steps of a frame that the window
/// shows (lag stage 27, the present to the window): the composite pass
/// lays the HUD over the world at the size of the window. No window can
/// be opened here, so the pass draws into an offscreen target of the
/// format a window's surface most often has, and the bench waits for the
/// GPU where the window would present. Nothing is read back and nothing
/// is scaled on the CPU. A timed frame on the CPU is as before: composed
/// on the CPU and scaled into a window-sized buffer. The report names
/// the steps that ran.
///
/// The picture of `options.shot` is the last frame as composed, at frame
/// size: the world with the HUD over it. On the GPU it is read back for
/// the picture alone, after the timing.
///
/// # Errors
///
/// `AppError::Io` for the temporary folder, `AppError::ChunksNotReady`
/// when the terrain does not load in time, `AppError::Bench` when a mob
/// finds no free space, and the game, GPU, and picture errors of the run.
pub fn run_frame_bench(
  options: &FrameBenchOptions,
  layers: &[PathBuf],
) -> Result<(), AppError> {
  let name = format!("{}{}", BENCH_ROOT_PREFIX, process::id());
  let root = std::env::temp_dir().join(name);
  fs::create_dir(&root).map_err(|source| AppError::Io {
    path: root.clone(),
    source,
  })?;
  let outcome = bench(&root, options, layers);
  let removed = fs::remove_dir_all(&root);
  match (outcome, removed) {
    (Ok(()), Ok(())) => Ok(()),
    (Ok(()), Err(source)) => Err(AppError::Io { path: root, source }),
    (Err(err), Ok(())) => Err(err),
    (Err(err), Err(source)) => {
      eprintln!(
        "haiku_craft: could not remove {}: {source}",
        root.display()
      );
      Err(err)
    }
  }
}

/// The body of `run_frame_bench`, run inside the temporary folder `root`.
///
/// # Errors
///
/// As for `run_frame_bench`.
fn bench(
  root: &Path,
  options: &FrameBenchOptions,
  layers: &[PathBuf],
) -> Result<(), AppError> {
  let threads = GameConfig::default_gen_threads()?;
  let config = GameConfig::in_game_dir(root.to_path_buf(), threads);
  let mut game = Game::new(config, Content::get(), Audio::silent())?;
  if let Some(distance) = options.distance {
    game.settings.render_distance = distance;
    game.settings.simulation_distance = distance;
  }
  let seed = options.seed.as_deref().unwrap_or(BENCH_SEED);
  // Peaceful, so that the only monsters are the ones the bench places.
  let world_options = CreateWorldOptions {
    difficulty: Difficulty::Peaceful,
    ..new_world_options(BENCH_FOLDER, Some(seed))
  };
  game.create_world(world_options)?;
  let settings = shot_settings(&game);
  let distance = settings.render_distance;
  let (width, height) =
    options.size.unwrap_or((DEFAULT_WIDTH, DEFAULT_HEIGHT));
  let textures = load_textures(Content::get(), layers)?;
  let mut renderer = Renderer::with_atlas(
    Content::get(),
    settings,
    width,
    height,
    textures.sheet,
  );
  apply_mob_skins(&mut renderer, &textures.mob_skins);
  apply_mob_looks(
    &mut renderer,
    &textures.mob_looks,
    textures.baby_wool.as_ref(),
  );
  apply_armour(&mut renderer, &textures.armour);
  renderer.set_wool(textures.wool.as_ref());
  renderer.set_wings(textures.wings.clone());
  renderer.set_sky_art(textures.sky.clone());
  renderer.set_armour_looks(textures.armour_looks);
  if !options.cpu {
    renderer.use_gpu().map_err(|err| AppError::Bench {
      reason: format!("starting the GPU renderer failed: {err}"),
    })?;
  }
  let started = Instant::now();
  let mut load_ticks = load_terrain(&mut game, &mut renderer, started)?;
  if options.gatehouse {
    // The move comes after the first load: the new world sets the
    // player at its spawn once the chunks there are ready, which would
    // undo an earlier move. The terrain at the Gatehouse then loads.
    face_gatehouse(&mut game)?;
    load_ticks += load_terrain(&mut game, &mut renderer, started)?;
  }
  let load_seconds = started.elapsed().as_secs_f64();
  // The clock is set after the load, whose tick count differs from run
  // to run and between the GPU and the CPU path. So every run times and
  // shoots the same time of day.
  let session = game.session_mut().ok_or(GameError::NoSession)?;
  session.world.clock.set(options.time.unwrap_or(DEFAULT_TIME));
  let placed = place_mobs(&mut game, options.mobs)?;
  // The CPU path scales each frame into a window buffer. It is made
  // once, as a window keeps its own, so the present time holds the
  // scaling alone. The GPU path has none: its composite pass draws at
  // the size of the window.
  let mut window = options
    .cpu
    .then(|| vec![0_u32; width as usize * height as usize]);
  let size = (width, height);
  for _ in 0..WARM_UP_FRAMES {
    let scaled = window.as_deref_mut();
    draw_frame(&game, &mut renderer, started, scaled, size)?;
  }
  let mut report = BenchReport::default();
  for _ in 0..options.frames {
    let scaled = window.as_deref_mut();
    let frame = draw_frame(&game, &mut renderer, started, scaled, size)?;
    report.add(&frame);
  }
  let scaled = window.as_deref_mut();
  let last = draw_frame(&game, &mut renderer, started, scaled, size)?;
  if let Some(path) = &options.shot {
    // The picture with the HUD, at frame size. The CPU path composed the
    // frame in `draw_frame`, and this call does nothing more. The GPU
    // path showed it without a readback, so the composite runs once
    // more here, into a target of frame size that is read back.
    renderer.compose();
    write_png(renderer.framebuffer(), path)?;
  }
  let (frame_w, frame_h) = renderer.frame_size();
  let gpu = renderer
    .gpu_adapter()
    .map_or("none, drawn on the CPU".to_string(), |adapter| {
      format!("{} ({})", adapter.name, adapter.backend)
    });
  println!(
    "frame-bench: {} frames, window {width}x{height}, frame \
     {frame_w}x{frame_h}, distance {distance}, mobs {placed}, seed {seed}",
    options.frames
  );
  println!("  gpu: {gpu}");
  let steps = if options.cpu { CPU_STEPS } else { GPU_STEPS };
  println!("  steps of a timed frame: {steps}");
  println!("  terrain ready after {load_ticks} ticks, {load_seconds:.1} s");
  for line in report.lines() {
    println!("{line}");
  }
  println!("{}", last.counts_line());
  game.save_and_quit()?;
  Ok(())
}

/// Ticks the game and draws frames until the terrain in range is built.
/// Returns the ticks run.
///
/// Each frame is composed as well as drawn. On the GPU path the composite
/// reads the frame back, which waits for the GPU, so the loop never
/// submits frames faster than the GPU draws them.
///
/// # Errors
///
/// `AppError::ChunksNotReady` when the terrain is not built within
/// `MAX_LOAD_TICKS`, and the game errors of the ticks.
fn load_terrain(
  game: &mut Game,
  renderer: &mut Renderer,
  started: Instant,
) -> Result<u64, AppError> {
  let mut ticks: u64 = 0;
  loop {
    game.tick()?;
    ticks += 1;
    let session = game.session().ok_or(GameError::NoSession)?;
    let eye = BlockPos::containing(session.player.eye_pos());
    if session.world.biome(eye).is_some() {
      let seconds = started.elapsed().as_secs_f64();
      renderer.draw_world(&scene_of(session, seconds));
      renderer.compose();
      if renderer.terrain_built() {
        return Ok(ticks);
      }
    }
    if ticks >= MAX_LOAD_TICKS {
      return Err(AppError::ChunksNotReady { ticks });
    }
    thread::sleep(LOAD_POLL);
  }
}

/// Moves the player in front of the Gatehouse nearest to the world
/// origin, raised and looking at the tower, and lets him hang there in
/// spectator flight while the terrain loads (R542).
///
/// The view point is `GATEHOUSE_BACK` cells south of the door, which
/// faces south (R529), and `GATEHOUSE_UP` cells above the plaza.
///
/// # Errors
///
/// `GameError::NoSession` when no world is open.
fn face_gatehouse(game: &mut Game) -> Result<(), AppError> {
  let session = game.session_mut().ok_or(GameError::NoSession)?;
  let door = session.generator.stronghold_site_nearest(0, 0).door();
  let feet = Vec3::new(
    f64::from(door.x) + 0.5,
    f64::from(door.y + GATEHOUSE_UP),
    f64::from(door.z + GATEHOUSE_BACK) + 0.5,
  );
  let player = &mut session.player;
  player.set_game_mode(GameMode::Spectator);
  player.body.pos = feet;
  player.body.prev_pos = feet;
  player.body.velocity = Vec3::ZERO;
  // The game hands its own look to the player on every tick.
  game.set_look(GATEHOUSE_YAW, GATEHOUSE_PITCH);
  Ok(())
}

/// Places `count` mobs in rows in front of the player and returns the
/// number placed. The kinds of `BENCH_KINDS` take turns, and each row is
/// centred on the view.
///
/// Each one starts a little below the eye and is lifted a block at a
/// time until its body is free of solid blocks, so some stand on the
/// ground and others hang in the air. That is fine for a bench that runs
/// no tick after it. The mobs roll with their own seed, so every run
/// places the same ones.
///
/// # Errors
///
/// `AppError::Bench` when a mob finds no free space within `MAX_LIFT`
/// blocks, or when its place is outside the world or not loaded, which
/// happens when the rows of `count` mobs pass the loaded chunks.
fn place_mobs(game: &mut Game, count: u32) -> Result<u32, AppError> {
  let session = game.session_mut().ok_or(GameError::NoSession)?;
  let eye = session.player.eye_pos();
  let yaw = session.player.body.yaw;
  let forward = Vec3::from_angles(yaw, 0.0);
  let right = Vec3::new(-forward.z, 0.0, forward.x);
  let mut rng = Rng::new(MOB_SEED);
  for index in 0..count {
    let row = f64::from(index / ROW_LENGTH);
    let column = f64::from(index % ROW_LENGTH);
    // The mobs of this row: a full row, or what is left for the last.
    let in_row = (count - (index / ROW_LENGTH) * ROW_LENGTH).min(ROW_LENGTH);
    let across = (column - f64::from(in_row - 1) / 2.0) * COLUMN_STEP;
    let kind = BENCH_KINDS[index as usize % BENCH_KINDS.len()];
    let base = eye
      + forward * (FIRST_ROW + row * ROW_STEP)
      + right * across
      - Vec3::new(0.0, FEET_DROP, 0.0);
    let mut placed = false;
    for lift in 0..=MAX_LIFT {
      let feet = base + Vec3::new(0.0, f64::from(lift), 0.0);
      let summoned = session.entities.summon(
        kind,
        feet,
        SpawnReason::Command,
        &session.world,
        &mut rng,
      );
      match summoned {
        Ok(_) => {
          placed = true;
          break;
        }
        // Only a blocked body is helped by a lift.
        Err(SummonError::Obstructed) => {}
        Err(err) => {
          return Err(AppError::Bench {
            reason: format!(
              "mob {index} of {count} cannot stand at {feet:?}: {err:?}; \
               fewer mobs or a larger --distance keep the rows inside \
               the loaded chunks"
            ),
          });
        }
      }
    }
    if !placed {
      return Err(AppError::Bench {
        reason: format!("mob {index} found no free space"),
      });
    }
  }
  Ok(count)
}

/// Draws one frame: the world, the HUD, and the composite that lays the
/// HUD over the world, for a window of `size` (width, height) pixels.
///
/// With a buffer in `scaled` the frame takes the CPU path of `--cpu`:
/// the overlay is laid over the frame on the CPU, and the frame is
/// scaled into the buffer, which holds `size` pixels. The HUD time holds
/// the emptying of the overlay, the painting of the HUD into it, and the
/// laying of the overlay over the frame. The present time is the
/// scaling.
///
/// With no buffer the frame takes the GPU path, with the steps of a
/// frame the window shows: `Renderer::show_offscreen` uploads the
/// overlay, runs the composite pass at the size of the window, and waits
/// for the GPU. Its steps join the parts of the frame. The HUD time is
/// the emptying of the overlay and the painting alone, and the present
/// time is zero, since nothing is read back or scaled.
///
/// # Errors
///
/// `GameError::NoSession` when the world has closed, and
/// `AppError::Bench` when the GPU cannot be waited for.
fn draw_frame(
  game: &Game,
  renderer: &mut Renderer,
  started: Instant,
  scaled: Option<&mut [u32]>,
  size: (u32, u32),
) -> Result<BenchFrame, AppError> {
  let session = game.session().ok_or(GameError::NoSession)?;
  let seconds = started.elapsed().as_secs_f64();
  let scene = scene_of(session, seconds);
  let frame_started = Instant::now();
  let timing = renderer.draw_world(&scene);
  let hud_started = Instant::now();
  let (fb_w, fb_h) = renderer.frame_size();
  let gui = game.gui_scale(fb_w, fb_h);
  let hud = hud_state(game, 0.0);
  renderer.draw_hud(&scene, &hud, gui);
  let (hud_time, composed, present) = match scaled {
    Some(window) => {
      let composed = renderer.compose();
      let hud_time =
        hud_started.elapsed().saturating_sub(composed.covered());
      let present_started = Instant::now();
      renderer.present(window, size.0, size.1);
      let present = present_started.elapsed();
      std::hint::black_box(&*window);
      (hud_time, composed, present)
    }
    None => {
      let hud_time = hud_started.elapsed();
      let composed =
        renderer.show_offscreen().map_err(|err| AppError::Bench {
          reason: format!("composing the frame on the GPU failed: {err}"),
        })?;
      (hud_time, composed, Duration::ZERO)
    }
  };
  let timing = timing.with_parts(timing.parts.plus(composed));
  let stats = renderer.stats();
  Ok(BenchFrame {
    total: frame_started.elapsed(),
    timing,
    hud: hud_time,
    present,
    triangles: stats.triangles,
    entities: stats.entities_drawn,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
