//! The haiku_craft binary: window, input mapping, frame loop,
//! command-line parsing, and headless modes.
//!
//! Contract: docs/architecture.md section 3.11.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod app;
mod app_error;
mod bench_frame;
mod bench_report;
mod bench_stat;
mod bench_weather;
mod cli;
mod cli_mode;
mod frame_bench;
mod frame_bench_options;
mod frame_clock;
mod frame_pace;
mod frame_pacer;
mod headless;
mod hud_bridge;
mod island_pictures;
#[cfg(test)]
mod island_shot;
mod key_map;
mod picture_clock;
mod picture_news;
mod picture_work;
mod skin_fetch;
mod system_clipboard;
mod texture_setup;
mod ui_bridge;
mod world_pictures;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_game::{Clipboard, Game, GameConfig, MemoryClipboard};

use crate::app::App;
use crate::app_error::AppError;
use crate::cli::{Cli, USAGE};
use crate::cli_mode::CliMode;
use crate::system_clipboard::SystemClipboard;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The exit status of a run that fails (architecture 3.11, R72).
const FAILURE_STATUS: u8 = 1;

/// The folder of the footstep clips, relative to the working folder, the
/// same convention as the resource packs (R452).
const STEP_SOUND_FOLDER: &str = "textures/sounds";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Program entry point: status 0 on success, 1 on any error.
///
/// An error is printed to standard error. A usage error also prints the
/// usage text.
fn main() -> ExitCode {
  match run() {
    Ok(()) => ExitCode::SUCCESS,
    Err(err) => {
      eprintln!("haiku_craft: {err}");
      if err.is_usage() {
        eprintln!("{USAGE}");
      }
      ExitCode::from(FAILURE_STATUS)
    }
  }
}

/// Parses the command line and runs the mode it selects.
///
/// # Errors
///
/// The usage errors of the command line, and whatever the chosen mode
/// returns.
fn run() -> Result<(), AppError> {
  let cli = Cli::parse(std::env::args().skip(1))?;
  match cli.into_mode() {
    CliMode::Window {
      no_audio,
      cpu_present,
    } => run_window(no_audio, cpu_present),
    CliMode::Help => {
      println!("{USAGE}");
      Ok(())
    }
    CliMode::Headless { world, seed, ticks } => {
      headless::run_ticks(&world, seed.as_deref(), ticks)
    }
    CliMode::Screenshot {
      path,
      seed,
      size,
      time,
      gpu,
      resource_packs,
    } => {
      let layers =
        resource_packs.unwrap_or_else(texture_setup::default_layers);
      headless::run_screenshot(
        &path,
        seed.as_deref(),
        size,
        time,
        gpu,
        &layers,
      )
    }
    CliMode::GenBench { chunks, seed } => {
      headless::run_gen_bench(chunks, seed.as_deref())
    }
    CliMode::FrameBench(options) => {
      let layers = options
        .resource_packs
        .clone()
        .unwrap_or_else(texture_setup::default_layers);
      frame_bench::run_frame_bench(&options, &layers)
    }
  }
}

/// Runs the window game, in the game folder (see `enter_game_folder`).
///
/// The game folder is entered before the sound handle opens, since the
/// footstep clips are read from it. The sound handle is opened first, so
/// a missing device stops the run at start (R379).
///
/// With `cpu_present` the window presents its frames the old way, read
/// back from the GPU and scaled on the CPU. Without it they go straight
/// to the window's GPU surface (lag stage 27, the present to the window).
///
/// # Errors
///
/// `AppError::Audio` when the sound output does not open and `no_audio` is
/// false, `AppError::Io` when the working directory cannot be read or
/// changed, `AppError::Game` when the game cannot start, and the errors of
/// the window and its frame loop, among them `AppError::Surface` when the
/// window's GPU surface fails and `cpu_present` is false.
fn run_window(no_audio: bool, cpu_present: bool) -> Result<(), AppError> {
  let game_dir = enter_game_folder()?;
  let audio = open_audio(no_audio)?;
  let threads = GameConfig::default_gen_threads()?;
  let config = GameConfig::in_game_dir(game_dir.clone(), threads);
  // The game and its sessions hold the handle until the run ends, since
  // dropping it closes the device (R380).
  let mut game = Game::new(config, Content::get(), audio)?;
  game.set_clipboard(clipboard());
  // Only the window keeps what is sent in the chat (R592).
  game.start_chat();
  App::run(game, Content::get(), game_dir, cpu_present)
}

/// The clipboard of the window: the system clipboard (issue cua). When no
/// system clipboard opens, the reason is printed and copy and paste stay
/// inside the game.
fn clipboard() -> Box<dyn Clipboard> {
  match SystemClipboard::open() {
    Ok(clipboard) => Box::new(clipboard),
    Err(reason) => {
      eprintln!(
        "haiku_craft: no system clipboard ({reason}); copy and paste \
         stay inside the game"
      );
      Box::new(MemoryClipboard::default())
    }
  }
}

/// The sound handle of the window: the silent handle with `--no-audio`,
/// otherwise the default output device, after the footstep clips of
/// `STEP_SOUND_FOLDER` load (R452). With `--no-audio` nothing is loaded.
///
/// # Errors
///
/// `AppError::Audio` when a footstep clip does not load, or the default
/// device does not open, and `no_audio` is false. There is no silent
/// fallback (R379, R452).
fn open_audio(no_audio: bool) -> Result<Audio, AppError> {
  if no_audio {
    return Ok(Audio::silent());
  }
  Audio::open_default(Path::new(STEP_SOUND_FOLDER)).map_err(AppError::Audio)
}

/// Enters the game folder and returns it (issue crash_on_launch).
///
/// The game keeps its options, saves and resource packs under the working
/// folder (R150), and reads the footstep clips from it too. When the
/// working folder holds the sound folder it is the game folder. When it
/// does not, the game folder is the nearest folder above it that does, so
/// a start from a subfolder such as CRITICAL still finds the repository.
/// The working folder is then changed to the game folder, and the change
/// is reported on standard error. With no such folder above, the working
/// folder stays, and the sound load reports the missing folder.
///
/// # Errors
///
/// `AppError::Io` when the working folder cannot be read or changed.
fn enter_game_folder() -> Result<PathBuf, AppError> {
  let start = std::env::current_dir().map_err(|source| AppError::Io {
    path: PathBuf::from("."),
    source,
  })?;
  let Some(game) = folder_with_sounds(&start) else {
    return Ok(start);
  };
  if game != start {
    std::env::set_current_dir(&game).map_err(|source| AppError::Io {
      path: game.clone(),
      source,
    })?;
    eprintln!(
      "haiku_craft: started in {}; the game folder is {}",
      start.display(),
      game.display()
    );
  }
  Ok(game)
}

/// The folder `start` or the nearest folder above it that holds the
/// footstep sound folder, or `None` when no folder above holds it.
fn folder_with_sounds(start: &Path) -> Option<PathBuf> {
  start
    .ancestors()
    .find(|dir| dir.join(STEP_SOUND_FOLDER).is_dir())
    .map(Path::to_path_buf)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn issue_crash_on_launch_the_repository_is_found_from_a_crate_folder() {
    // A test runs in its crate folder, two levels below the repository.
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let found = folder_with_sounds(crate_dir);
    assert!(found.is_some_and(|dir| dir.join(STEP_SOUND_FOLDER).is_dir()));
  }

  #[test]
  fn issue_crash_on_launch_no_folder_above_the_root_holds_the_sounds() {
    assert_eq!(folder_with_sounds(Path::new("/")), None);
  }
}
