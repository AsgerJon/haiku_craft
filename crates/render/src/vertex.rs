//! Vertex: one triangle corner with the attributes a shader reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One triangle corner in camera space (architecture section 8).
///
/// The rasterizer interpolates every field except `tile` and `looks`, with
/// perspective-correct weights, and hands each covered pixel's
/// interpolated vertex to its shader. Light stays raw (0 to 15), so
/// the light map applies at draw time and time of day never remeshes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Vertex {
  /// Camera-space position in blocks: x right, y up, z forward.
  pub position: [f32; 3],
  /// Texture coordinates across the tile, each from 0 to 1.
  pub uv: [f32; 2],
  /// Atlas tile index. All three corners of a triangle share it.
  pub tile: u32,
  /// Block light level, from 0 to 15.
  pub block_light: f32,
  /// Sky light level, from 0 to 15.
  pub sky_light: f32,
  /// Face shade: top 1.0, bottom 0.5, north and south 0.8,
  /// west and east 0.6 (L6014).
  pub shade: f32,
  /// Biome tint per channel, from 0 to 1. White is no tint.
  pub tint: [f32; 3],
  /// The way that a face of a closed see-through block looks: only an eye
  /// on that side of its plane sees it (R683). None for a face that is seen
  /// from both sides. All corners of a face share it.
  pub looks: Option<Direction>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
