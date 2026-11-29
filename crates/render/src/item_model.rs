//! ItemModel: an item sprite extruded into a thin solid, as the generated
//! item model is drawn (spec 13.2.5, R161).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::texture_atlas::TILE_SIDE;
use crate::textured_triangle::TexturedTriangle;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the thickness of the extruded sprite, in model blocks: one texel
/// deep in all, so the sprite is 1/16 thick (R161).
const HALF_DEPTH: f64 = 0.5 / TILE_SIDE as f64;

/// The alpha a texel needs to count as solid, 0 to 255 (R161).
const SOLID_ALPHA: u32 = 0x80;

/// Face shade of the front and back faces, as the north and south faces
/// (L6014).
const FRONT_SHADE: f32 = 0.8;

/// Face shade of the left and right edges, as the west and east faces
/// (L6014).
const SIDE_SHADE: f32 = 0.6;

/// Face shade of the top edge (L6014).
const TOP_SHADE: f32 = 1.0;

/// Face shade of the bottom edge (L6014).
const BOTTOM_SHADE: f32 = 0.5;

/// The shade and tint of an item model, before lighting (R161).
const UNIT_TINT: [f32; 3] = [1.0; 3];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The triangles of an item sprite extruded into a solid one texel thick.
///
/// The model is centred on the origin in model blocks, so the sprite spans
/// -0.5 to 0.5 across and up, and its front faces the positive z side. Each
/// solid texel gives a front and a back face, and a side face wherever it
/// touches a texel that is not solid (R161).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ItemModel {
  triangles: Vec<TexturedTriangle>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemModel {
  /// The model of the sprite `texels` (0xAARRGGBB, row by row) on atlas
  /// tile `tile`.
  pub(crate) fn from_texels(texels: &[u32], tile: u32) -> ItemModel {
    let side = TILE_SIDE as i32;
    let solid = |x: i32, y: i32| -> bool {
      if x < 0 || y < 0 || x >= side || y >= side {
        return false;
      }
      texels[(y * side + x) as usize] >> 24 >= SOLID_ALPHA
    };
    let mut model = ItemModel {
      triangles: Vec::new(),
    };
    let step = 1.0 / f64::from(side);
    for y in 0..side {
      for x in 0..side {
        if !solid(x, y) {
          continue;
        }
        let uv = [
          (x as f32 + 0.5) / side as f32,
          (y as f32 + 0.5) / side as f32,
        ];
        let x0 = f64::from(x) * step - 0.5;
        let x1 = x0 + step;
        let top = 0.5 - f64::from(y) * step;
        let bottom = top - step;
        let front = HALF_DEPTH;
        let back = -HALF_DEPTH;
        let tile_face = [
          [
            (x0, top, front),
            (x1, top, front),
            (x1, bottom, front),
            (x0, bottom, front),
          ],
          [
            (x0, top, back),
            (x1, top, back),
            (x1, bottom, back),
            (x0, bottom, back),
          ],
        ];
        for face in tile_face {
          model.push_quad(face, uv, tile, FRONT_SHADE);
        }
        if !solid(x - 1, y) {
          let quad = [
            (x0, top, back),
            (x0, top, front),
            (x0, bottom, front),
            (x0, bottom, back),
          ];
          model.push_quad(quad, uv, tile, SIDE_SHADE);
        }
        if !solid(x + 1, y) {
          let quad = [
            (x1, top, front),
            (x1, top, back),
            (x1, bottom, back),
            (x1, bottom, front),
          ];
          model.push_quad(quad, uv, tile, SIDE_SHADE);
        }
        if !solid(x, y - 1) {
          let quad = [
            (x0, top, front),
            (x1, top, front),
            (x1, top, back),
            (x0, top, back),
          ];
          model.push_quad(quad, uv, tile, TOP_SHADE);
        }
        if !solid(x, y + 1) {
          let quad = [
            (x0, bottom, back),
            (x1, bottom, back),
            (x1, bottom, front),
            (x0, bottom, front),
          ];
          model.push_quad(quad, uv, tile, BOTTOM_SHADE);
        }
      }
    }
    model
  }

  /// The triangles of the model, in model blocks, with no light yet.
  pub(crate) fn triangles(&self) -> &[TexturedTriangle] {
    &self.triangles
  }

  /// Adds the two triangles of a quad given by its corners `(x, y, z)`.
  fn push_quad(
    &mut self,
    corners: [(f64, f64, f64); 4],
    uv: [f32; 2],
    tile: u32,
    shade: f32,
  ) {
    let [a, b, c, d] = corners.map(|(x, y, z)| Vec3::new(x, y, z));
    for corners in [[a, b, c], [a, c, d]] {
      self.triangles.push(TexturedTriangle {
        corners,
        uv: [uv; 3],
        tile,
        block_light: 0.0,
        sky_light: 0.0,
        shade,
        tint: UNIT_TINT,
      });
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A tile of `side` by `side` texels, solid where `solid` says.
  fn texels(solid: impl Fn(i32, i32) -> bool) -> Vec<u32> {
    let side = TILE_SIDE as i32;
    (0..side * side)
      .map(|i| {
        if solid(i % side, i / side) {
          0xFF_00_00_00
        } else {
          0
        }
      })
      .collect()
  }

  #[test]
  fn a_single_solid_texel_is_a_thin_box() {
    let model = ItemModel::from_texels(&texels(|x, y| x == 5 && y == 5), 0);
    // Front, back, and four edges: six quads, twelve triangles.
    assert_eq!(model.triangles().len(), 12);
  }

  #[test]
  fn a_two_by_two_block_has_one_side_per_outer_edge() {
    let model = ItemModel::from_texels(
      &texels(|x, y| (4..6).contains(&x) && (4..6).contains(&y)),
      0,
    );
    // Four texels give four front and four back faces (16 triangles),
    // and the eight outer edges give eight side faces (16 triangles).
    assert_eq!(model.triangles().len(), 32);
  }

  #[test]
  fn the_model_stays_inside_the_sprite_and_its_thickness() {
    let model = ItemModel::from_texels(&texels(|_, _| true), 0);
    for tri in model.triangles() {
      for p in tri.corners {
        assert!(p.x.abs() <= 0.5 + 1e-12 && p.y.abs() <= 0.5 + 1e-12);
        assert!(p.z.abs() <= HALF_DEPTH + 1e-12);
      }
    }
  }

  #[test]
  fn transparent_texels_make_no_geometry() {
    let model = ItemModel::from_texels(&texels(|_, _| false), 0);
    assert!(model.triangles().is_empty());
  }
}
