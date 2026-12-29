//! TexturedTriangle: one triangle of textured geometry in world space.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One triangle of textured geometry (R156).
///
/// The corners are in world space, as the flat batch keeps them, so the
/// CPU and GPU paths can each make them relative to the eye in double
/// precision. All three corners share the tile, light, shade, and tint,
/// as the corners of a section triangle do (`Vertex`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TexturedTriangle {
  /// The corners, in world space.
  pub(crate) corners: [Vec3; 3],
  /// The texture coordinates of each corner, from 0 to 1.
  pub(crate) uv: [[f32; 2]; 3],
  /// The atlas tile index.
  pub(crate) tile: u32,
  /// The block light of the corners, from 0 to 15.
  pub(crate) block_light: f32,
  /// The sky light of the corners, from 0 to 15.
  pub(crate) sky_light: f32,
  /// The face shade of the corners (`Vertex::shade`).
  pub(crate) shade: f32,
  /// The biome tint of the corners, per channel from 0 to 1.
  pub(crate) tint: [f32; 3],
  /// Whether the shimmer of an enchanted item lies over it (R590).
  pub(crate) shimmers: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_triangle_is_three_corners_and_one_tile() {
    let tri = TexturedTriangle {
      corners: [
        Vec3::ZERO,
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
      ],
      uv: [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
      tile: 7,
      block_light: 15.0,
      sky_light: 15.0,
      shade: 1.0,
      tint: [1.0; 3],
      shimmers: false,
    };
    assert_eq!(tri.corners.len(), 3);
    assert_eq!(tri.tile, 7);
  }
}
