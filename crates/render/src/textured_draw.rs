//! TexturedDraw: the CPU path of the textured batch (R156).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::light_map::LightMap;
use crate::rasterizer::Rasterizer;
use crate::renderer::{texel_colour, CUTOUT_ALPHA};
use crate::texture_atlas::TextureAtlas;
use crate::textured_batch::TexturedBatch;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Draws the textured triangles of `batch` into `frame` as seen by `cam`,
/// with the same texel shading, light, and fog as the terrain (R156).
///
/// Returns the number of triangles that reached the frame.
pub(crate) fn draw_textured(
  frame: &mut Framebuffer,
  cam: &Camera,
  atlas: &TextureAtlas,
  light: &LightMap,
  fog: Rgb,
  batch: &TexturedBatch,
) -> u32 {
  let rast = Rasterizer::new(cam, frame.width, frame.height);
  let mut triangles = 0;
  for tri in batch.triangles() {
    let corners = std::array::from_fn(|k| Vertex {
      position: rast.to_view(tri.corners[k]),
      uv: tri.uv[k],
      tile: tri.tile,
      block_light: tri.block_light,
      sky_light: tri.sky_light,
      shade: tri.shade,
      tint: tri.tint,
    });
    triangles += rast.draw_triangle(frame, corners, false, |v: &Vertex| {
      let (colour, alpha) = texel_colour(atlas, light, (fog, 1.0), v);
      (alpha >= CUTOUT_ALPHA).then_some((colour, 1.0))
    });
  }
  triangles
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::textured_batch::TexturedBatch;
  use haiku_content::Content;
  use haiku_core::Vec3;

  /// A camera at the origin looking along +z.
  fn camera() -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 64.0,
    }
  }

  #[test]
  fn a_quad_in_front_of_the_camera_covers_the_centre_pixel() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let light = LightMap::build(1.0, Rgb::from_hex(0xFF_FF_FF), 0.5);
    let mut batch = TexturedBatch::new();
    let corners = [
      Vec3::new(-1.0, -1.0, 4.0),
      Vec3::new(1.0, -1.0, 4.0),
      Vec3::new(1.0, 1.0, 4.0),
      Vec3::new(-1.0, 1.0, 4.0),
    ];
    // The stone tile is opaque, so the centre pixel must be painted.
    let stone = content.blocks.id(haiku_content::BlockKind::Rock(
      haiku_content::RockKind::Stone,
    ));
    let tile = crate::texture_id::TextureId::for_face(
      stone,
      haiku_core::Direction::North,
      None,
    );
    batch.push_quad(
      corners,
      tile.index() as u32,
      (15.0, 15.0),
      1.0,
      [1.0; 3],
    );
    let mut frame = Framebuffer::new(64, 64);
    let drawn = draw_textured(
      &mut frame,
      &camera(),
      &atlas,
      &light,
      Rgb::from_hex(0),
      &batch,
    );
    assert_eq!(drawn, 2);
    let centre = frame.color[32 * 64 + 32];
    assert_ne!(centre, 0, "the centre pixel was not painted");
  }

  #[test]
  fn a_quad_behind_the_camera_paints_nothing() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let light = LightMap::build(1.0, Rgb::from_hex(0xFF_FF_FF), 0.5);
    let mut batch = TexturedBatch::new();
    let corners = [
      Vec3::new(-1.0, -1.0, -4.0),
      Vec3::new(1.0, -1.0, -4.0),
      Vec3::new(1.0, 1.0, -4.0),
      Vec3::new(-1.0, 1.0, -4.0),
    ];
    batch.push_quad(corners, 0, (15.0, 15.0), 1.0, [1.0; 3]);
    let mut frame = Framebuffer::new(64, 64);
    draw_textured(
      &mut frame,
      &camera(),
      &atlas,
      &light,
      Rgb::from_hex(0),
      &batch,
    );
    assert!(frame.color.iter().all(|&c| c == 0));
  }
}
