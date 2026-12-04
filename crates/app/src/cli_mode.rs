//! CliMode: the program mode chosen by the command line.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use crate::frame_bench_options::FrameBenchOptions;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the program does, as chosen by the command line (architecture
/// section 3.11).
#[derive(Clone, Debug, PartialEq)]
pub enum CliMode {
  /// The windowed game, with no arguments or with only the switches of
  /// the window: `--no-audio` and `--cpu-present`.
  Window {
    /// Whether the game runs silent: it accepts every sound and plays
    /// none (`--no-audio`, R379).
    no_audio: bool,
    /// Whether the frames are presented the old way (`--cpu-present`):
    /// read back from the GPU and scaled into the window on the CPU.
    /// Without it they go straight to the window's own GPU surface (lag
    /// stage 27, the present to the window).
    cpu_present: bool,
  },
  /// Print the usage text and exit with status 0.
  Help,
  /// Run game ticks in one world folder with no window (section 9).
  Headless {
    /// The world folder. Its parent folder holds the saves.
    world: PathBuf,
    /// The seed text for a new world, or None for a random seed.
    seed: Option<String>,
    /// The number of game ticks to run.
    ticks: u64,
  },
  /// Write one PNG of a fresh world around spawn (section 9).
  Screenshot {
    /// The PNG file to write.
    path: PathBuf,
    /// The seed text for the new world, or None for a random seed.
    seed: Option<String>,
    /// The window size in pixels, or None for the default size.
    size: Option<(u32, u32)>,
    /// The world clock in ticks, or None to keep the new world's clock.
    time: Option<u64>,
    /// Whether the frame is drawn on the GPU instead of the CPU (R135).
    gpu: bool,
    /// The resource packs whose textures the frame uses, highest priority
    /// first, or None for the default stack (spec 11.7, R150, R195).
    resource_packs: Option<Vec<PathBuf>>,
  },
  /// Time terrain generation for a number of chunks (section 9).
  GenBench {
    /// The number of chunks to generate, at least 1.
    chunks: i32,
    /// The seed text, or None for the bench default seed.
    seed: Option<String>,
  },
  /// Time the parts of drawn frames of a fresh world (lag stage 15).
  FrameBench(FrameBenchOptions),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
