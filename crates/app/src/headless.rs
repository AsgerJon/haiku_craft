//! Headless modes: ticks, screenshot, gen bench.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;
use std::thread;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_core::{
  BlockPos, ChunkPos, GateSight, ShipSight, TallySight, WorldSeed,
};
use haiku_game::{CreateWorldOptions, Game, GameConfig, GameError, Session};
use haiku_gen::Generator;
use haiku_mobs::EndSight;
use haiku_render::{write_png, RenderSettings, Renderer, Scene};
use haiku_world::ChunkStatus;

use crate::app_error::AppError;
use crate::hud_bridge::hud_state;
use crate::texture_setup::{
  apply_armour, apply_fight, apply_mob_looks, apply_mob_skins,
  apply_totems, load_textures,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The file that marks a folder as a saved world (architecture 7).
const LEVEL_FILE: &str = "level.dat";

/// The folder of "Make Backup" copies, beside the saves (architecture 7).
const BACKUPS_FOLDER: &str = "backups";

/// The world folder name that a screenshot run creates (architecture 9).
const SHOT_FOLDER: &str = "screenshot_world";

/// The start of the temporary folder name of a screenshot run.
const SHOT_ROOT_PREFIX: &str = "haiku_craft_shot_";

/// The window width of a screenshot without `--size`. Own value, R129;
/// architecture section 9 gives no default.
const DEFAULT_SHOT_WIDTH: u32 = 854;

/// The window height of a screenshot without `--size`. Own value, R129;
/// architecture section 9 gives no default.
const DEFAULT_SHOT_HEIGHT: u32 = 480;

/// The most ticks a screenshot run waits for its spawn chunks. Own
/// value, R129.
const MAX_SHOT_TICKS: u64 = 12_000;

/// The most frames a screenshot run draws while its meshes finish. Own
/// value, R129.
const MAX_SHOT_DRAWS: u64 = 600;

/// The pause between screenshot ticks, so the terrain workers can run.
/// Own value, R129.
const SHOT_POLL: Duration = Duration::from_millis(2);

/// The seed of `--gen-bench` when `--seed` is absent, so runs compare.
/// Own value, R129.
const BENCH_DEFAULT_SEED: i64 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Runs `ticks` game ticks in the world folder `world` (architecture 9).
///
/// The parent folder of `world` holds the saves. An existing world is
/// opened. Otherwise a new one is created in exactly that folder, with
/// `seed` as its seed text, or a random seed when `seed` is None.
///
/// # Errors
///
/// `AppError::BadWorldPath` for a path without a folder name, the game
/// errors of opening, creating, ticking, or saving the world, and
/// `AppError::WorldNotOpened` when the world opens no session (a newer,
/// incompatible, locked, or corrupt world).
pub fn run_ticks(
  world: &Path,
  seed: Option<&str>,
  ticks: u64,
) -> Result<(), AppError> {
  let (parent, folder) = world_layout(world)?;
  let config = GameConfig {
    game_dir: parent.clone(),
    saves_dir: parent.clone(),
    backups_dir: parent.join(BACKUPS_FOLDER),
    gen_threads: GameConfig::default_gen_threads()?,
  };
  // A headless run plays no sound, so it gives the silent handle (R380).
  let mut game = Game::new(config, Content::get(), Audio::silent())?;
  open_or_create(&mut game, world, &folder, seed)?;
  if game.session().is_none() {
    return Err(AppError::WorldNotOpened { folder });
  }
  for _ in 0..ticks {
    game.tick()?;
  }
  let session = game.session().ok_or(GameError::NoSession)?;
  let clock = session.world.clock.total_ticks;
  game.save_and_quit()?;
  println!(
    "haiku_craft: ran {ticks} ticks in {folder}, clock {clock}, saved"
  );
  Ok(())
}

/// Writes one PNG of a fresh world around spawn (architecture 9).
///
/// The world is made in a temporary game folder, which is deleted when
/// the run ends. `size` gives the window size, or the default size when
/// None. `time` sets the world clock before the run, when given.
///
/// The picture has the pixels of `size` over the render scale of the
/// settings. Drawn without `gpu` it has at most about those of Full HD
/// (R160, R706).
///
/// # Errors
///
/// `AppError::Io` for the temporary folder, `AppError::BadValue` for a
/// size below the render scale, `AppError::ChunksNotReady` when the spawn
/// chunks do not load in time, and the game and screenshot errors of the
/// run.
pub fn run_screenshot(
  path: &Path,
  seed: Option<&str>,
  size: Option<(u32, u32)>,
  time: Option<u64>,
  gpu: bool,
  layers: &[PathBuf],
) -> Result<(), AppError> {
  let name = format!("{}{}", SHOT_ROOT_PREFIX, process::id());
  let root = std::env::temp_dir().join(name);
  fs::create_dir(&root).map_err(|source| AppError::Io {
    path: root.clone(),
    source,
  })?;
  let outcome = shoot(&root, path, seed, size, time, gpu, layers);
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

/// Times terrain generation for `chunks` chunks in a row (architecture 9).
///
/// Prints the mean milliseconds per chunk. Chunks are generated in a row
/// from the origin with a `Generator`, and no world folder is used.
///
/// # Errors
///
/// `AppError::BadValue` when `seed` is text that is blank.
pub fn run_gen_bench(
  chunks: i32,
  seed: Option<&str>,
) -> Result<(), AppError> {
  let seed_value = match seed {
    None => BENCH_DEFAULT_SEED,
    Some(text) => match WorldSeed::from_text(text) {
      Some(WorldSeed(value)) => value,
      None => {
        return Err(AppError::BadValue {
          flag: "--seed".to_string(),
          value: text.to_string(),
          expected: "a seed that is not blank".to_string(),
        });
      }
    },
  };
  let generator = Generator::new(seed_value, Content::get());
  let started = Instant::now();
  for x in 0..chunks {
    let pos = ChunkPos::new(x, 0);
    std::hint::black_box(generator.generate_terrain(pos));
  }
  let elapsed = started.elapsed();
  let per_chunk = elapsed.as_secs_f64() * 1000.0 / f64::from(chunks);
  println!(
    "gen-bench: {chunks} chunks, {per_chunk:.3} ms per chunk, \
     seed {seed_value}"
  );
  Ok(())
}

/// The parent folder and the folder name of a world path.
///
/// # Errors
///
/// `AppError::BadWorldPath` when the path has no folder name, as for `.`,
/// `..`, a root path, or a name that is not UTF-8.
fn world_layout(world: &Path) -> Result<(PathBuf, String), AppError> {
  let bad = || AppError::BadWorldPath {
    path: world.to_path_buf(),
  };
  let name = world.file_name().and_then(|name| name.to_str());
  let folder = name.ok_or_else(bad)?;
  let parent = match world.parent() {
    Some(parent) if parent.as_os_str().is_empty() => PathBuf::from("."),
    Some(parent) => parent.to_path_buf(),
    None => return Err(bad()),
  };
  Ok((parent, folder.to_string()))
}

/// Whether the folder `world` holds a `level.dat` file.
///
/// # Errors
///
/// `AppError::Io` for a failure other than the file being absent.
fn level_exists(world: &Path) -> Result<bool, AppError> {
  let path = world.join(LEVEL_FILE);
  match fs::metadata(&path) {
    Ok(_) => Ok(true),
    Err(source) if source.kind() == io::ErrorKind::NotFound => Ok(false),
    Err(source) => Err(AppError::Io { path, source }),
  }
}

/// Opens the world in `world`, or creates it there when it has no
/// `level.dat`.
///
/// # Errors
///
/// `AppError::SeedForExistingWorld` when a seed is given for a world that
/// exists, `AppError::Io` when `level.dat` cannot be checked, and the game
/// errors of opening or creating the world.
fn open_or_create(
  game: &mut Game,
  world: &Path,
  folder: &str,
  seed: Option<&str>,
) -> Result<(), AppError> {
  if level_exists(world)? {
    if seed.is_some() {
      return Err(AppError::SeedForExistingWorld {
        folder: folder.to_string(),
      });
    }
    game.open_world(folder)?;
  } else {
    game.create_world(new_world_options(folder, seed))?;
  }
  Ok(())
}

/// The options of a new world in the folder `folder`.
///
/// A seed of None gives a blank seed text, which the game turns into a
/// random seed.
pub(crate) fn new_world_options(
  folder: &str,
  seed: Option<&str>,
) -> CreateWorldOptions {
  let seed_text = match seed {
    Some(text) => text.to_string(),
    None => String::new(),
  };
  CreateWorldOptions {
    name: folder.to_string(),
    seed_text,
    folder: Some(folder.to_string()),
    ..CreateWorldOptions::defaults()
  }
}

/// The body of `run_screenshot`, run inside the temporary folder `root`.
///
/// # Errors
///
/// As for `run_screenshot`.
fn shoot(
  root: &Path,
  path: &Path,
  seed: Option<&str>,
  size: Option<(u32, u32)>,
  time: Option<u64>,
  gpu: bool,
  layers: &[PathBuf],
) -> Result<(), AppError> {
  let threads = GameConfig::default_gen_threads()?;
  let config = GameConfig::in_game_dir(root.to_path_buf(), threads);
  let mut game = Game::new(config, Content::get(), Audio::silent())?;
  game.create_world(new_world_options(SHOT_FOLDER, seed))?;
  let settings = shot_settings(&game);
  let (width, height) = match size {
    Some(dims) => dims,
    None => (DEFAULT_SHOT_WIDTH, DEFAULT_SHOT_HEIGHT),
  };
  let scale = settings.render_scale;
  if width / scale == 0 || height / scale == 0 {
    return Err(AppError::BadValue {
      flag: "--size".to_string(),
      value: format!("{width}x{height}"),
      expected: format!("sides of at least {scale} pixels"),
    });
  }
  let session = game.session_mut().ok_or(GameError::NoSession)?;
  if let Some(total) = time {
    session.world.clock.set(total);
  }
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
  renderer.set_shield(textures.shield.clone());
  apply_fight(&mut renderer, &textures.fight);
  renderer.set_sky_art(textures.sky.clone());
  renderer.set_glint(textures.glint.clone());
  renderer.set_armour_looks(textures.armour_looks);
  renderer.set_arms_looks(textures.arms_looks);
  apply_totems(&mut game, &mut renderer, textures.totems);
  game.set_book_texts(textures.books.texts);
  if gpu {
    renderer.use_gpu().map_err(|err| AppError::Window {
      reason: format!("starting the GPU renderer failed: {err}"),
    })?;
  }
  let started = Instant::now();
  let mut ticks: u64 = 0;
  loop {
    game.tick()?;
    ticks += 1;
    let session = game.session().ok_or(GameError::NoSession)?;
    if spawn_chunks_full(session) {
      break;
    }
    if ticks >= MAX_SHOT_TICKS {
      return Err(AppError::ChunksNotReady { ticks });
    }
    thread::sleep(SHOT_POLL);
  }
  let mut draws: u64 = 0;
  loop {
    let session = game.session().ok_or(GameError::NoSession)?;
    let seconds = started.elapsed().as_secs_f64();
    let ships = session.ship_sights();
    let sight = session.end_sight(0.0);
    let gates = session.gate_sights();
    let tallies = session.tally_sights();
    let sight = sight.as_ref();
    let scene =
      scene_of(session, &ships, sight, &gates, &tallies, seconds);
    renderer.draw_world(&scene);
    let (fb_w, fb_h) = renderer.gui_size();
    let gui = game.hud_scale(fb_w, fb_h);
    let hud = hud_state(&game, 0.0, (fb_w, fb_h));
    renderer.draw_hud(&scene, &hud, gui);
    renderer.draw_totem(&session.totem_views(scene.partial_tick));
    // The HUD is laid over each frame, the last one included, before it
    // is read. On the GPU path the composite reads the frame back, which
    // waits for the GPU, so this loop never submits frames faster than
    // the GPU draws them.
    renderer.compose();
    let stats = renderer.stats();
    if stats.sections_drawn > 0 && stats.sections_meshing == 0 {
      break;
    }
    draws += 1;
    if draws >= MAX_SHOT_DRAWS {
      return Err(AppError::ChunksNotReady { ticks });
    }
    thread::sleep(SHOT_POLL);
  }
  write_png(renderer.framebuffer(), path)?;
  game.save_and_quit()?;
  println!("haiku_craft: wrote screenshot {}", path.display());
  Ok(())
}

/// The render settings of a screenshot: the game's settings, with the
/// chunk fade off so that the frame is drawn at once (architecture 9), and
/// the render distance that its session makes land for (R616).
pub(crate) fn shot_settings(game: &Game) -> RenderSettings {
  let s = &game.settings;
  RenderSettings {
    fov_degrees: s.fov_degrees,
    render_distance: game.drawn_distance(),
    view_bobbing: s.view_bobbing,
    fov_effects: s.fov_effects,
    damage_tilt: s.damage_tilt,
    smooth_lighting: s.smooth_lighting,
    fancy_clouds: s.fancy_clouds,
    gamma: s.gamma,
    render_scale: s.render_scale,
    chunk_fade_seconds: 0.0,
    main_hand: s.main_hand,
    lingering_effects: s.lingering_effects,
  }
}

/// Whether the nine chunks around the player's chunk are fully generated.
fn spawn_chunks_full(session: &Session) -> bool {
  let center = BlockPos::containing(session.player.body.pos).chunk();
  (-1..=1).all(|dx| {
    (-1..=1).all(|dz| {
      let pos = ChunkPos::new(center.x + dx, center.z + dz);
      session
        .world
        .chunk(pos)
        .is_some_and(|c| c.status == ChunkStatus::Full)
    })
  })
}

/// The scene of one frame of `session`, at `seconds` since the start, with
/// the End ships `ships` that the session has in view (R603), `sight`, what
/// the End shows of the story of the dragon (R640), the wing gates `gates`
/// that are on their way (R632), and the gates `tallies` before the
/// challenge rooms of a stronghold (R699).
pub(crate) fn scene_of<'a>(
  session: &'a Session,
  ships: &'a [ShipSight],
  sight: Option<&'a EndSight>,
  gates: &'a [GateSight],
  tallies: &'a [TallySight],
  seconds: f64,
) -> Scene<'a> {
  Scene {
    world: &session.world,
    player: &session.player,
    entities: &session.entities,
    block_entities: &session.block_entities,
    partial_tick: 0.0,
    look: None,
    target: session.target,
    show_hitboxes: false,
    show_chunk_borders: false,
    hide_hand: false,
    seconds,
    portal: session.portal_progress(),
    ships,
    gates,
    tallies,
    eye_drift: session.eye_drift(),
    veil: session.veil(0.0),
    sight,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::app::EYES_OPEN_REACH;
  use haiku_core::{DimensionId, DOCKS_FROM_CHUNK};

  #[test]
  fn world_layout_splits_parent_and_folder() {
    let (parent, folder) =
      world_layout(Path::new("/tmp/saves/w1")).expect("path splits");
    assert_eq!(parent, PathBuf::from("/tmp/saves"));
    assert_eq!(folder, "w1");
  }

  #[test]
  fn bare_folder_name_has_the_current_folder_as_parent() {
    let (parent, folder) =
      world_layout(Path::new("w1")).expect("bare name splits");
    assert_eq!(parent, PathBuf::from("."));
    assert_eq!(folder, "w1");
  }

  #[test]
  fn root_path_has_no_world_folder() {
    let result = world_layout(Path::new("/"));
    assert!(matches!(result, Err(AppError::BadWorldPath { .. })));
  }

  #[test]
  fn seed_for_a_new_world_is_passed_as_text() {
    let options = new_world_options("w1", Some("42"));
    assert_eq!(options.seed_text, "42");
    assert_eq!(options.folder, Some("w1".to_string()));
  }

  #[test]
  fn missing_seed_is_a_blank_seed_text() {
    let options = new_world_options("w1", None);
    assert!(options.seed_text.is_empty());
  }

  /// The longest that the loading screen may stand in the test below, in
  /// seconds.
  const DREAM_LOADS: u64 = 600;

  #[test]
  fn r616_the_loading_screen_of_the_dream_goes_away_at_any_distance() {
    // The render and the simulation distance of the options, and up to where
    // the land is drawn.
    for (drawn, live, want) in [(32, 32, 12), (2, 32, 2)] {
      let name = format!("haiku_dream_{drawn}_{}", std::process::id());
      let root = std::env::temp_dir().join(name);
      let config = GameConfig::in_game_dir(root.clone(), 1);
      let mut game = Game::new(config, Content::get(), Audio::silent())
        .expect("the game starts");
      // Little of the Overworld is made, which he leaves at once.
      game.settings.render_distance = 2;
      game.settings.simulation_distance = 2;
      let options = CreateWorldOptions {
        commands_allowed: true,
        ..new_world_options("dream", Some("42"))
      };
      game.create_world(options).expect("the world is made");
      game.run_command("dream").expect("he falls asleep");
      let dimension =
        |game: &Game| game.session().map(|open| open.dimension());
      while dimension(&game) != Some(DimensionId::Aether) {
        game.tick().expect("the game ticks");
      }
      game.settings.render_distance = drawn;
      game.settings.simulation_distance = live;
      let session = game.session_mut().expect("a world is open");
      session.render_distance = drawn;
      session.simulation_distance = live;
      let settings = shot_settings(&game);
      assert_eq!(settings.render_distance, want);
      let mut renderer = Renderer::new(Content::get(), settings, 64, 48);
      let started = Instant::now();
      // The mouse is free as long as a screen lies over the world. The game
      // is told what the window tells it in every frame. The screen of a
      // trip waits for the land near him (R618), and that of a world that is
      // opened in the dream for all of it, so both have to come.
      while !game.mouse_grabbed() || !renderer.terrain_built() {
        let waited = started.elapsed();
        assert!(waited < Duration::from_secs(DREAM_LOADS), "it stays up");
        let near = renderer.near_built(EYES_OPEN_REACH);
        game.set_terrain_built(renderer.terrain_built());
        game.set_near_built(near);
        let covered = !game.mouse_grabbed();
        game.tick().expect("the game ticks");
        let opens = covered && game.mouse_grabbed();
        assert!(near || !opens, "it goes before the land is drawn");
        for pos in game.drain_unloaded() {
          renderer.forget_chunk(pos);
        }
        let session = game.session().expect("a world is open");
        let eye = BlockPos::containing(session.player.eye_pos());
        if session.world.biome(eye).is_some() {
          let ships = session.ship_sights();
          let sight = session.end_sight(0.0);
          let seconds = waited.as_secs_f64();
          let gates = session.gate_sights();
          let tallies = session.tally_sights();
          let sight = sight.as_ref();
          let scene =
            scene_of(session, &ships, sight, &gates, &tallies, seconds);
          renderer.draw_world(&scene);
        }
        thread::sleep(SHOT_POLL);
      }
      // 14 chunks to each side, and one more that would stay. The docks of
      // the ship far out are loaded besides (R617).
      let session = game.session().expect("a world is open");
      let loaded = session.world.chunk_positions();
      let is_land = |pos: &&ChunkPos| pos.x < DOCKS_FROM_CHUNK;
      let land = loaded.iter().filter(is_land).count();
      assert!(land <= 31 * 31, "{land} chunks of land are loaded");
      game.save_and_quit().expect("the world is saved");
      drop(game);
      std::fs::remove_dir_all(&root).expect("the test folder goes");
    }
  }

  #[test]
  fn bench_rejects_a_blank_seed() {
    let result = run_gen_bench(1, Some("   "));
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }
}
