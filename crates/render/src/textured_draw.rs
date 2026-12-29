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
use crate::world_glint::WorldGlint;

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
/// with the same texel shading, light, and fog as the terrain (R156). The
/// light of `glint` is added to the triangles of enchanted items (R590).
///
/// Returns the number of triangles that reached the frame.
pub(crate) fn draw_textured(
  frame: &mut Framebuffer,
  cam: &Camera,
  atlas: &TextureAtlas,
  light: &LightMap,
  fog: Rgb,
  batch: &TexturedBatch,
  glint: &WorldGlint<'_>,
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
      looks: None,
    });
    triangles += rast.draw_triangle(frame, corners, false, |v: &Vertex| {
      let (colour, alpha) = texel_colour(atlas, light, (fog, 1.0), v);
      let seen = if tri.shimmers {
        glint.over_tile(colour, v.uv)
      } else {
        colour
      };
      (alpha >= CUTOUT_ALPHA).then_some((seen, 1.0))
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
  use crate::glint_art::GlintArt;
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
      &WorldGlint::at(&GlintArt::default(), 0.0),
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
      &WorldGlint::at(&GlintArt::default(), 0.0),
    );
    assert!(frame.color.iter().all(|&c| c == 0));
  }

  #[test]
  fn r590_the_shimmer_lies_on_an_enchanted_item_and_moves() {
    use haiku_content::{Enchantment, ItemKind, ToolKind, ToolMaterial};
    use haiku_items::ItemStack;
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let light = LightMap::build(1.0, Rgb::from_hex(0xFF_FF_FF), 0.5);
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let plain = ItemStack::of(kind, 1, content);
    let sharp = plain
      .clone()
      .with_enchants(vec![(Enchantment::Sharpness, 1)], content);
    let art = GlintArt::default();
    // The tile of oak leaves, which has holes, drawn as the item `stack`.
    let leaves = haiku_content::BlockKind::Leaves(
      haiku_content::LeafType::Oak,
    );
    let tile = crate::texture_id::TextureId::for_face(
      content.blocks.id(leaves),
      haiku_core::Direction::North,
      None,
    );
    let corners = [
      Vec3::new(-1.0, -1.0, 2.0),
      Vec3::new(1.0, -1.0, 2.0),
      Vec3::new(1.0, 1.0, 2.0),
      Vec3::new(-1.0, 1.0, 2.0),
    ];
    let picture = |stack: &ItemStack, seconds: f64| {
      let mut batch = TexturedBatch::new();
      let tile = tile.index() as u32;
      batch.push_quad(corners, tile, (0.0, 0.0), 1.0, [1.0; 3]);
      batch.shimmer_from(0, stack, content);
      let mut frame = Framebuffer::new(64, 64);
      draw_textured(
        &mut frame,
        &camera(),
        &atlas,
        &light,
        Rgb::from_hex(0),
        &batch,
        &WorldGlint::at(&art, seconds),
      );
      frame
    };
    let still = picture(&plain, 0.0);
    assert_eq!(still.color, picture(&plain, 1.0).color, "no shimmer");
    let first = picture(&sharp, 0.0);
    let second = picture(&sharp, 1.0);
    assert_ne!(first.color, second.color, "it moves");
    assert_eq!(first.depth, still.depth, "it is no surface of its own");
    assert!(still.depth.iter().any(|&depth| depth > 0.0), "it is seen");
    let pixels = still.color.iter().zip(&first.color).zip(&still.depth);
    for ((&dark, &lit), &depth) in pixels {
      if depth > 0.0 {
        // In the dark the tile itself is faint and the shimmer is not: its
        // light has at least 31 in blue.
        assert!((lit & 0xFF) >= (dark & 0xFF) + 31, "{dark:06x} {lit:06x}");
      } else {
        assert_eq!(lit, dark, "a hole shows no shimmer");
      }
    }
  }
}
