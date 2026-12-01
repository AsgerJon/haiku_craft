//! The haiku_craft binary: window, input mapping, frame loop,
//! command-line parsing, and headless modes.
//!
//! Contract: docs/architecture.md section 3.11.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod app;
mod app_error;
mod cli;
mod cli_mode;
mod headless;
mod hud_bridge;
mod key_map;
mod skin_fetch;
mod texture_setup;
mod ui_bridge;

use std::path::PathBuf;
use std::process::ExitCode;

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_game::{Game, GameConfig};

use crate::app::App;
use crate::app_error::AppError;
use crate::cli::{Cli, USAGE};
use crate::cli_mode::CliMode;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The exit status of a run that fails (architecture 3.11, R72).
const FAILURE_STATUS: u8 = 1;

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
    CliMode::Window { no_audio } => run_window(no_audio),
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
  }
}

/// Runs the window game, with the working directory as the game folder.
///
/// The sound handle is opened first, so a missing device stops the run at
/// start (R379).
///
/// # Errors
///
/// `AppError::Audio` when the sound output does not open and `no_audio` is
/// false, `AppError::Io` when the working directory cannot be read,
/// `AppError::Game` when the game cannot start, and the errors of the
/// window and its frame loop.
fn run_window(no_audio: bool) -> Result<(), AppError> {
  let audio = open_audio(no_audio)?;
  let game_dir = std::env::current_dir().map_err(|source| AppError::Io {
    path: PathBuf::from("."),
    source,
  })?;
  let threads = GameConfig::default_gen_threads()?;
  let config = GameConfig::in_game_dir(game_dir.clone(), threads);
  // The game and its sessions hold the handle until the run ends, since
  // dropping it closes the device (R380).
  let game = Game::new(config, Content::get(), audio)?;
  App::run(game, Content::get(), game_dir)
}

/// The sound handle of the window: the silent handle with `--no-audio`,
/// otherwise the default output device.
///
/// # Errors
///
/// `AppError::Audio` when the default device does not open and `no_audio`
/// is false. There is no silent fallback (R379).
fn open_audio(no_audio: bool) -> Result<Audio, AppError> {
  if no_audio {
    return Ok(Audio::silent());
  }
  Audio::open_default().map_err(AppError::Audio)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
