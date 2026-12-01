//! What the ambient choice reads about a listener's place (R384).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The facts of a listener's place that pick the ambient loop.
///
/// The caller fills this from the world: the biome, the cell's depth and
/// sky light, and the weather's displayed rain level. The choice only
/// reads it, so it needs no world, content, or device.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surroundings {
  /// The biome is a desert. A desert has no precipitation (L250), and
  /// its open sand has the desert wind (L6344).
  pub desert: bool,
  /// Blocks below the surface of the column; 0 or less at or above it.
  pub depth: i32,
  /// Sky light of the cell, 0 to 15 (L221, L245).
  pub sky_light: u8,
  /// The rain level, 0 to 1 (L239), which the weather fades.
  pub rain: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
