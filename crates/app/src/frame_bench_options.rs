//! FrameBenchOptions: the settings of a `--frame-bench` run.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use crate::bench_weather::BenchWeather;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The settings of a `--frame-bench` run: how many frames it times, of
/// what world, and with how many mobs in view (lag stage 15).
#[derive(Clone, Debug, PartialEq)]
pub struct FrameBenchOptions {
  /// The number of frames to time, at least 1.
  pub frames: u64,
  /// The seed text for the new world, or None for the bench default.
  pub seed: Option<String>,
  /// The window size in pixels, or None for the default size.
  pub size: Option<(u32, u32)>,
  /// How many pixels of the window one of the world covers on each side, or
  /// None for the default of the game's setting. 1 is a world at the full
  /// resolution of the window (R706).
  pub render_scale: Option<u32>,
  /// The world clock in ticks, or None to keep the new world's clock.
  pub time: Option<u64>,
  /// The render distance in chunks, or None for the game's setting.
  pub distance: Option<u32>,
  /// The number of mobs placed in front of the player.
  pub mobs: u32,
  /// Whether the frames are drawn on the CPU instead of the GPU, which
  /// gives the reference picture of the same scene.
  pub cpu: bool,
  /// Whether the player is moved in front of the nearest Gatehouse, so
  /// that the frames show a stronghold's tower and plaza (R542).
  pub gatehouse: bool,
  /// How many ticks an End ship is on her way to the harbour with the
  /// player aboard, or None for a bench in the Overworld. She sails on, so
  /// a tick comes before each frame and is timed too (R605).
  pub sail: Option<u32>,
  /// Whether the player falls asleep and stands on the end of the pier in
  /// the dream, so that the frames show the sea of clouds from inside with
  /// the heaps over it: the one new load of that place (R617).
  pub aether: bool,
  /// The weather the frames are in, or None for clear weather (R710).
  pub weather: Option<BenchWeather>,
  /// The height at which the eye hangs over the spawn, or None for a player
  /// who stands there (R710).
  pub height: Option<f64>,
  /// The field of view in degrees, or None for the game's setting (R710).
  pub fov: Option<f32>,
  /// A PNG of the last frame to write, or None to write no picture.
  pub shot: Option<PathBuf>,
  /// The resource packs whose textures the frames use, highest priority
  /// first, or None for the default stack.
  pub resource_packs: Option<Vec<PathBuf>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
