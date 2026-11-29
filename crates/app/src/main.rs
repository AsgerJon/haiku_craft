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
    CliMode::Window => run_window(),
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
/// # Errors
///
/// `AppError::Io` when the working directory cannot be read,
/// `AppError::Game` when the game cannot start, and the errors of the
/// window and its frame loop.
fn run_window() -> Result<(), AppError> {
  let game_dir = std::env::current_dir().map_err(|source| AppError::Io {
    path: PathBuf::from("."),
    source,
  })?;
  let threads = GameConfig::default_gen_threads()?;
  let config = GameConfig::in_game_dir(game_dir.clone(), threads);
  let game = Game::new(config, Content::get())?;
  App::run(game, Content::get(), game_dir)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
