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

/// Half the side of the sprite, in model blocks: the sprite spans one
/// block and is centred on the origin (structural, R161).
const HALF_SIDE: f64 = 0.5;

/// Half the thickness of the extruded sprite, in model blocks: the sprite
/// is 1/16 thick, whatever the size of its picture (R161, R556).
const HALF_DEPTH: f64 = 0.5 / 16.0;

/// The alpha a texel needs to count as solid, 0 to 255 (R161). The front
/// and the back of the model are cut by the alpha cutout of the textured
/// batch, so this is also the lowest alpha that `CUTOUT_ALPHA` keeps, and
/// a test holds the two together (lag stage 27).
const SOLID_ALPHA: u32 = 0x80;

/// The texture coordinates of the corners of the front and of the back,
/// in the order top left, top right, bottom right, bottom left of the
/// sprite: the whole tile (structural, lag stage 27).
const FACE_UV: [[f32; 2]; 4] =
  [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

/// The two triangles of a quad, as indices into its four corners, which
/// are given around its perimeter (structural, R161).
const QUAD_TRIANGLES: [[usize; 3]; 2] = [[0, 1, 2], [0, 2, 3]];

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

/// How far the front and back of a coloured layer stand outside those of
/// the sprite under it, in model blocks, so the layer wins the depth test
/// (R547). A fifth of a texel's depth: too small to see, enough to settle
/// the order.
const LAYER_LIFT: f64 = HALF_DEPTH / 16.0;

/// The shade and tint of an item model, before lighting (R161).
const UNIT_TINT: [f32; 3] = [1.0; 3];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The triangles of an item sprite extruded into a solid 1/16 thick.
///
/// The model is centred on the origin in model blocks, so the sprite spans
/// -0.5 to 0.5 across and up, and its front faces the positive z side. The
/// front and the back are one quad each over the whole tile, with the
/// tile's own texture coordinates: the textured batch is drawn with an
/// alpha cutout on the CPU and on the GPU, so the picture itself cuts the
/// holes of the sprite (lag stage 27). Each solid texel gives a side face
/// wherever it touches a texel that is not solid, which gives the sprite
/// its thickness (R161).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ItemModel {
  triangles: Vec<TexturedTriangle>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemModel {
  /// The model of the sprite `texels` (0xAARRGGBB, row by row) on atlas
  /// tile `tile`. A sprite without a solid texel has no triangles.
  ///
  /// # Panics
  ///
  /// When `texels` is not the texels of one tile.
  pub(crate) fn from_texels(texels: &[u32], tile: u32) -> ItemModel {
    assert_eq!(
      texels.len(),
      (TILE_SIDE * TILE_SIDE) as usize,
      "an item sprite is the texels of one tile"
    );
    let side = TILE_SIDE as i32;
    let solid = |x: i32, y: i32| -> bool {
      if x < 0 || y < 0 || x >= side || y >= side {
        return false;
      }
      is_solid(texels[(y * side + x) as usize])
    };
    let mut model = ItemModel {
      triangles: Vec::new(),
    };
    if !texels.iter().copied().any(is_solid) {
      return model;
    }
    let front = HALF_DEPTH;
    let back = -HALF_DEPTH;
    // The front and the back: one quad each over the whole tile. The
    // cutout of the textured batch discards the texels that are not
    // solid, so these two quads show what a quad per solid texel showed.
    for z in [front, back] {
      let face = [
        (-HALF_SIDE, HALF_SIDE, z),
        (HALF_SIDE, HALF_SIDE, z),
        (HALF_SIDE, -HALF_SIDE, z),
        (-HALF_SIDE, -HALF_SIDE, z),
      ];
      model.push_quad(face, FACE_UV, tile, FRONT_SHADE);
    }
    let step = 1.0 / f64::from(side);
    for y in 0..side {
      for x in 0..side {
        if !solid(x, y) {
          continue;
        }
        // A side face has the colour of its own texel at every corner.
        let centre = [
          (x as f32 + 0.5) / side as f32,
          (y as f32 + 0.5) / side as f32,
        ];
        let uv = [centre; 4];
        let x0 = f64::from(x) * step - HALF_SIDE;
        let x1 = x0 + step;
        let top = HALF_SIDE - f64::from(y) * step;
        let bottom = top - step;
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

  /// The model of a coloured layer drawn over a sprite: the front and the
  /// back of `texels` on atlas tile `tile`, a hair outside those of the
  /// sprite model, and no side faces (R547). The layer is the liquid of a
  /// potion bottle or the head of a tipped arrow, and its pixels are
  /// grey, so that `tinted` gives them the potion's colour. A layer with
  /// no solid texel has no triangles.
  ///
  /// # Panics
  ///
  /// When `texels` is not the texels of one tile.
  pub(crate) fn layer_from_texels(texels: &[u32], tile: u32) -> ItemModel {
    assert_eq!(
      texels.len(),
      (TILE_SIDE * TILE_SIDE) as usize,
      "a layer is the texels of one tile"
    );
    let mut model = ItemModel {
      triangles: Vec::new(),
    };
    if !texels.iter().copied().any(is_solid) {
      return model;
    }
    for z in [HALF_DEPTH + LAYER_LIFT, -(HALF_DEPTH + LAYER_LIFT)] {
      let face = [
        (-HALF_SIDE, HALF_SIDE, z),
        (HALF_SIDE, HALF_SIDE, z),
        (HALF_SIDE, -HALF_SIDE, z),
        (-HALF_SIDE, -HALF_SIDE, z),
      ];
      model.push_quad(face, FACE_UV, tile, FRONT_SHADE);
    }
    model
  }

  /// The same model with every triangle multiplied by `tint`, per channel
  /// from 0 to 1 (R547).
  pub(crate) fn tinted(&self, tint: [f32; 3]) -> ItemModel {
    ItemModel {
      triangles: self
        .triangles
        .iter()
        .map(|tri| TexturedTriangle { tint, ..*tri })
        .collect(),
    }
  }

  /// The same model with its front and its back a step further out, so
  /// that it lies over another one: the stitches of a piece of leather
  /// over the leather, and a trim over the stitches (R565, R566). Side
  /// faces are drawn out with them.
  pub(crate) fn raised(&self) -> ItemModel {
    let step = |p: Vec3| {
      Vec3::new(p.x, p.y, p.z + LAYER_LIFT.copysign(p.z))
    };
    ItemModel {
      triangles: self
        .triangles
        .iter()
        .map(|tri| TexturedTriangle {
          corners: tri.corners.map(step),
          ..*tri
        })
        .collect(),
    }
  }

  /// The triangles of the model, in model blocks, with no light yet.
  pub(crate) fn triangles(&self) -> &[TexturedTriangle] {
    &self.triangles
  }

  /// Adds the two triangles of a quad given by its corners `(x, y, z)`,
  /// around its perimeter, and the texture coordinates `uv` of each
  /// corner, in the same order.
  fn push_quad(
    &mut self,
    corners: [(f64, f64, f64); 4],
    uv: [[f32; 2]; 4],
    tile: u32,
    shade: f32,
  ) {
    let points = corners.map(|(x, y, z)| Vec3::new(x, y, z));
    for [i, j, k] in QUAD_TRIANGLES {
      self.triangles.push(TexturedTriangle {
        corners: [points[i], points[j], points[k]],
        uv: [uv[i], uv[j], uv[k]],
        tile,
        block_light: 0.0,
        sky_light: 0.0,
        shade,
        tint: UNIT_TINT,
        shimmers: false,
      });
    }
  }
}

/// Whether the texel `argb` (0xAARRGGBB) is solid: its alpha is at least
/// `SOLID_ALPHA` (R161).
fn is_solid(argb: u32) -> bool {
  argb >> 24 >= SOLID_ALPHA
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::camera::Camera;
  use crate::framebuffer::Framebuffer;
  use crate::glint_art::GlintArt;
  use crate::light_map::LightMap;
  use crate::renderer::CUTOUT_ALPHA;
  use crate::texture_atlas::TextureAtlas;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;
  use crate::textured_batch::TexturedBatch;
  use crate::textured_draw::draw_textured;
  use crate::world_glint::WorldGlint;
  use haiku_content::{Content, ItemKind};
  use haiku_core::Rgb;

  /// The side of the frame of the picture tests, in pixels. Own choice:
  /// with the 90 degree field of `camera`, a sprite one block from the
  /// eye is 64 pixels wide, two for each texel.
  const FRAME_SIDE: u32 = 128;

  /// The pixels a texel of the nearest face covers across and down in
  /// the front and the back pictures (see `FRAME_SIDE`).
  const TEXEL_PIXELS: u32 = 2;

  /// The first pixel column and row of the nearest face in the front and
  /// the back pictures: the face is centred in the frame.
  const FACE_ORIGIN: u32 = (FRAME_SIDE - TEXEL_PIXELS * TILE_SIDE) / 2;

  /// The distance from the eye to the centre of the sprite in the front
  /// and the back pictures, in blocks. Own choice: the nearest face is
  /// then exactly one block away, so every line between two texels falls
  /// between two pixels and no pixel centre lies on one.
  const FACE_ON_DISTANCE: f64 = 1.0 + HALF_DEPTH;

  /// The distance from the eye to the centre of the sprite in the slanted
  /// picture, in blocks (own choice).
  const SLANT_DISTANCE: f64 = 1.0;

  /// The cosine and the sine of the turn of the slanted picture about the
  /// vertical axis, about 37 degrees. Own choice: the fractions 4/5 and
  /// 3/5 make a turn without a sine function, so the picture is the same
  /// on every machine.
  const SLANT_TURN: (f64, f64) = (0.8, 0.6);

  /// The cosine and the sine of the tilt of the slanted picture about the
  /// x axis, about 16 degrees: the fractions 24/25 and 7/25 (own choice,
  /// as `SLANT_TURN`).
  const SLANT_TILT: (f64, f64) = (0.96, 0.28);

  /// The most pixels of the slanted picture that may differ between the
  /// per-texel model and the model. Own choice. Both models put the same
  /// texel under every point of the front and of the back, and their side
  /// faces are the same triangles, so a pixel can differ only when its
  /// centre lies within float rounding of the line between two texels:
  /// there the per-texel model decides by the edges of two quads and the
  /// model by rounding the interpolated texture coordinate. An emulation
  /// of the rasterizer in single precision found no such pixel in this
  /// view, for any of the three sprites, so the bound leaves room for a
  /// few and still fails on a wrong picture, which moves whole texels.
  const SLANT_BOUND: usize = 4;

  /// The least pixels the slanted picture paints for each solid texel of
  /// the sprite (own choice: a texel covers about three pixels there).
  const SLANT_PIXELS_PER_TEXEL: usize = 2;

  /// The light of the picture tests, block and sky: full light, which
  /// the light map of `picture` turns into white.
  const FULL_LIGHT: f32 = 15.0;

  /// The items whose sprites the picture tests replace. Own choice: any
  /// three items whose pack file is their own name.
  const SPRITE_ITEMS: [ItemKind; 3] =
    [ItemKind::Stick, ItemKind::Coal, ItemKind::Diamond];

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

  /// The triangles of `model` whose corners all lie at depth `z`: the
  /// front for `HALF_DEPTH` and the back for its negative. A side face
  /// reaches from the front to the back, so it is in neither.
  fn at_depth(model: &ItemModel, z: f64) -> Vec<TexturedTriangle> {
    model
      .triangles()
      .iter()
      .copied()
      .filter(|tri| tri.corners.iter().all(|p| p.z == z))
      .collect()
  }

  /// The model as it was built before lag stage 27, kept as the reference
  /// of the picture tests: a front and a back quad for every solid texel,
  /// each with the texture coordinates of the centre of its texel, and
  /// the same side faces as `from_texels`.
  fn per_texel_model(texels: &[u32], tile: u32) -> ItemModel {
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
        let centre = [
          (x as f32 + 0.5) / side as f32,
          (y as f32 + 0.5) / side as f32,
        ];
        let uv = [centre; 4];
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

  /// Whether texel (`x`, `y`) of picture sprite `index` is solid. Sprite
  /// 0 is a full tile, sprite 1 has a window of 4 by 4 texels and single
  /// holes, and sprite 2 is a diagonal one texel thin.
  fn in_sprite(index: usize, x: u32, y: u32) -> bool {
    let window = (6..10).contains(&x) && (6..10).contains(&y);
    match index {
      0 => true,
      1 => !window && !(x + 3 * y).is_multiple_of(7),
      2 => x == y,
      _ => panic!("there is no picture sprite {index}"),
    }
  }

  /// The texel (`x`, `y`) of picture sprite `index`, as 0xAARRGGBB. Every
  /// texel has its own colour, so a texel in the wrong place changes the
  /// picture. A solid texel has full alpha or the lowest solid alpha, in
  /// turns, and a hole has the highest alpha that is not solid and keeps
  /// its colour, so the cutout is tested at its threshold.
  fn sprite_texel(index: usize, x: u32, y: u32) -> u32 {
    let alpha = if !in_sprite(index, x, y) {
      SOLID_ALPHA - 1
    } else if (x + y).is_multiple_of(2) {
      0xFF
    } else {
      SOLID_ALPHA
    };
    let (red, green, blue) = (0x10 + 7 * x, 0x10 + 7 * y, 0x40);
    (alpha << 24) | (red << 16) | (green << 8) | blue
  }

  /// The texels of picture sprite `index`, row by row.
  fn sprite_texels(index: usize) -> Vec<u32> {
    (0..TILE_SIDE * TILE_SIDE)
      .map(|i| sprite_texel(index, i % TILE_SIDE, i / TILE_SIDE))
      .collect()
  }

  /// The sheet of a pack that gives the three picture sprites, and the
  /// tile and the texels of each, in the order of `SPRITE_ITEMS`.
  ///
  /// # Panics
  ///
  /// When the sheet does not hold a sprite as it was written.
  fn sprite_sheet() -> (TextureAtlas, Vec<(u32, Vec<u32>)>) {
    let content = Content::get();
    let mut files = Vec::new();
    for (index, kind) in SPRITE_ITEMS.into_iter().enumerate() {
      let data: Vec<u8> = sprite_texels(index)
        .into_iter()
        .flat_map(|argb| {
          [
            (argb >> 16) as u8,
            (argb >> 8) as u8,
            argb as u8,
            (argb >> 24) as u8,
          ]
        })
        .collect();
      let png =
        encode_png(TILE_SIDE, TILE_SIDE, png::ColorType::Rgba, &data);
      let name = content.items.def(content.items.id(kind)).name;
      files.push((format!("{name}.png"), png));
    }
    let pack = TexturePack::from_files(content, Vec::new(), files)
      .expect("the sprites load");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let mut sprites = Vec::new();
    for (index, kind) in SPRITE_ITEMS.into_iter().enumerate() {
      let id = atlas
        .item_tile(content.items.id(kind))
        .expect("the pack gives the sprite");
      let texels = sprite_texels(index);
      for (i, &texel) in texels.iter().enumerate() {
        let (x, y) = (i as u32 % TILE_SIDE, i as u32 / TILE_SIDE);
        assert_eq!(atlas.texel(id, x, y), texel, "sprite {index}");
      }
      sprites.push((id.index() as u32, texels));
    }
    (atlas, sprites)
  }

  /// A camera at the origin that looks along +z with a field of 90
  /// degrees, so a point one block ahead lands `FRAME_SIDE / 2` pixels
  /// from the centre of the frame for each block it is off the axis.
  fn camera() -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 90.0,
      near: 0.05,
      far: 64.0,
    }
  }

  /// The model point `p` seen from the front: the front face is one
  /// block from the eye. The camera has +x on its left, so x is turned
  /// round and the sprite reads as its picture does.
  fn front_view(p: Vec3) -> Vec3 {
    Vec3::new(-p.x, p.y, FACE_ON_DISTANCE - p.z)
  }

  /// The model point `p` seen from the back: the back face is one block
  /// from the eye, and the sprite reads mirrored.
  fn back_view(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.y, FACE_ON_DISTANCE + p.z)
  }

  /// The model point `p` seen from the front after a turn about the
  /// vertical axis and a tilt about the x axis, so that the front, the
  /// side faces, and the faces of the top and bottom edges all show.
  fn slanted_view(p: Vec3) -> Vec3 {
    let (cos, sin) = SLANT_TURN;
    let (x, z) = (p.x * cos + p.z * sin, -p.x * sin + p.z * cos);
    let (cos, sin) = SLANT_TILT;
    let (y, z) = (p.y * cos - z * sin, p.y * sin + z * cos);
    Vec3::new(-x, y, SLANT_DISTANCE - z)
  }

  /// The picture of `model` drawn by the CPU textured path in full light
  /// over a black frame, with each corner placed by `view`.
  fn picture(
    atlas: &TextureAtlas,
    model: &ItemModel,
    view: fn(Vec3) -> Vec3,
  ) -> Framebuffer {
    let mut batch = TexturedBatch::new();
    for tri in model.triangles() {
      batch.push_triangle(TexturedTriangle {
        corners: tri.corners.map(view),
        block_light: FULL_LIGHT,
        sky_light: FULL_LIGHT,
        ..*tri
      });
    }
    let light = LightMap::build(1.0, Rgb::from_hex(0xFF_FF_FF), 0.5);
    let mut frame = Framebuffer::new(FRAME_SIDE, FRAME_SIDE);
    let fog = Rgb::from_hex(0);
    let art = GlintArt::default();
    let glint = WorldGlint::at(&art, 0.0);
    draw_textured(
      &mut frame,
      &camera(),
      atlas,
      &light,
      fog,
      &batch,
      &glint,
    );
    frame
  }

  /// The pictures of the per-texel model and of the model of the sprite
  /// `texels` on tile `tile`, in that order, seen through `view`.
  fn both_pictures(
    atlas: &TextureAtlas,
    tile: u32,
    texels: &[u32],
    view: fn(Vec3) -> Vec3,
  ) -> (Framebuffer, Framebuffer) {
    let old = picture(atlas, &per_texel_model(texels, tile), view);
    let new = picture(atlas, &ItemModel::from_texels(texels, tile), view);
    (old, new)
  }

  /// The colour the front or the back shows for the solid texel `argb`
  /// in full light, as 0x00RRGGBB: each channel times the face shade,
  /// rounded, as the CPU path shades a texel under white light.
  fn face_colour(argb: u32) -> u32 {
    let channel = |shift: u32| -> u32 {
      let value = ((argb >> shift) & 0xFF) as f32;
      (value * FRONT_SHADE).round() as u32
    };
    (channel(16) << 16) | (channel(8) << 8) | channel(0)
  }

  /// Checks that `frame`, a front or a back picture, shows every solid
  /// texel of `texels` in its own colour on its own pixels. `mirrored`
  /// is true for the back picture, which reads from right to left.
  ///
  /// # Panics
  ///
  /// When a pixel of a solid texel has another colour.
  fn assert_face_shows(frame: &Framebuffer, texels: &[u32], mirrored: bool) {
    for (i, &texel) in texels.iter().enumerate() {
      if !is_solid(texel) {
        continue;
      }
      let (x, y) = (i as u32 % TILE_SIDE, i as u32 / TILE_SIDE);
      for dy in 0..TEXEL_PIXELS {
        for dx in 0..TEXEL_PIXELS {
          let across = FACE_ORIGIN + TEXEL_PIXELS * x + dx;
          let column = if mirrored {
            FRAME_SIDE - 1 - across
          } else {
            across
          };
          let row = FACE_ORIGIN + TEXEL_PIXELS * y + dy;
          let at = (row * FRAME_SIDE + column) as usize;
          assert_eq!(
            frame.color[at],
            face_colour(texel),
            "texel {x}, {y} at pixel {column}, {row}"
          );
        }
      }
    }
  }

  #[test]
  fn a_single_solid_texel_is_a_thin_box() {
    let sprite = texels(|x, y| x == 5 && y == 5);
    let model = ItemModel::from_texels(&sprite, 0);
    // Two triangles for the front, two for the back, and eight for the
    // four open edges: twelve, as the per-texel model had for one texel.
    assert_eq!(at_depth(&model, HALF_DEPTH).len(), 2);
    assert_eq!(at_depth(&model, -HALF_DEPTH).len(), 2);
    assert_eq!(model.triangles().len(), 12);
    assert_eq!(per_texel_model(&sprite, 0).triangles().len(), 12);
  }

  #[test]
  fn a_two_by_two_block_has_one_side_per_outer_edge() {
    let sprite = texels(|x, y| (4..6).contains(&x) && (4..6).contains(&y));
    let model = ItemModel::from_texels(&sprite, 0);
    // The front and the back are one quad each (4 triangles), and the
    // eight outer edges give eight side faces (16 triangles): 20. The
    // per-texel model had 32, with four front and four back quads.
    assert_eq!(at_depth(&model, HALF_DEPTH).len(), 2);
    assert_eq!(at_depth(&model, -HALF_DEPTH).len(), 2);
    assert_eq!(model.triangles().len(), 20);
    assert_eq!(per_texel_model(&sprite, 0).triangles().len(), 32);
  }

  #[test]
  fn a_full_tile_is_two_faces_and_its_border() {
    let sprite = texels(|_, _| true);
    let model = ItemModel::from_texels(&sprite, 0);
    // Four triangles for the front and the back, and two for each of
    // the 128 texel edges of the border: 260. The per-texel model had
    // 4,352, with a front and a back quad for each of the 1,024 texels.
    assert_eq!(model.triangles().len(), 260);
    assert_eq!(per_texel_model(&sprite, 0).triangles().len(), 4352);
  }

  #[test]
  fn the_front_and_the_back_span_the_tile_with_its_own_coordinates() {
    let model = ItemModel::from_texels(&texels(|x, y| x == 5 && y == 5), 9);
    for z in [HALF_DEPTH, -HALF_DEPTH] {
      let face = at_depth(&model, z);
      assert_eq!(face.len(), 2);
      let mut seen = [false; 4];
      for tri in &face {
        assert_eq!(tri.tile, 9);
        assert_eq!(tri.shade, FRONT_SHADE);
        for (p, uv) in tri.corners.iter().zip(tri.uv) {
          assert_eq!((p.x.abs(), p.y.abs()), (HALF_SIDE, HALF_SIDE));
          // The left edge of the picture is u 0 and its top edge is v 0.
          let wanted = [(p.x + HALF_SIDE) as f32, (HALF_SIDE - p.y) as f32];
          assert_eq!(uv, wanted, "the corner {p:?}");
          seen[usize::from(p.x > 0.0) + 2 * usize::from(p.y > 0.0)] = true;
        }
      }
      assert_eq!(seen, [true; 4], "a face misses a corner of the tile");
    }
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

  #[test]
  #[should_panic(expected = "texels of one tile")]
  fn a_sprite_that_is_not_one_tile_is_refused() {
    ItemModel::from_texels(&[0xFF_00_00_00; 4], 0);
  }

  #[test]
  fn the_solid_alpha_is_the_alpha_the_cutout_keeps() {
    // The front and the back rely on the cutout to cut the holes, so a
    // texel must be solid exactly when the textured batch keeps it.
    for alpha in 0..=0xFF_u32 {
      let kept = alpha as f32 / 255.0 >= CUTOUT_ALPHA;
      assert_eq!(is_solid(alpha << 24), kept, "alpha {alpha}");
    }
    // The GPU path has its own copy of the threshold in the shader of
    // the textured batch; it must stay the same number.
    let shader = include_str!("shaders/terrain.wgsl");
    assert!(
      shader.contains("const CUTOUT_ALPHA: f32 = 0.5;"),
      "the shader keeps a texel from alpha 0.5"
    );
    assert_eq!(CUTOUT_ALPHA, 0.5, "the CPU path keeps the same texels");
  }

  #[test]
  fn the_front_picture_is_the_per_texel_picture() {
    let (atlas, sprites) = sprite_sheet();
    for (index, (tile, texels)) in sprites.iter().enumerate() {
      let (old, new) = both_pictures(&atlas, *tile, texels, front_view);
      assert!(old.color == new.color, "sprite {index} from the front");
      assert_face_shows(&new, texels, false);
    }
  }

  #[test]
  fn the_back_picture_is_the_per_texel_picture() {
    let (atlas, sprites) = sprite_sheet();
    for (index, (tile, texels)) in sprites.iter().enumerate() {
      let (old, new) = both_pictures(&atlas, *tile, texels, back_view);
      assert!(old.color == new.color, "sprite {index} from the back");
      assert_face_shows(&new, texels, true);
    }
  }

  #[test]
  fn the_slanted_picture_is_the_per_texel_picture_within_the_bound() {
    let (atlas, sprites) = sprite_sheet();
    for (index, (tile, texels)) in sprites.iter().enumerate() {
      let (old, new) = both_pictures(&atlas, *tile, texels, slanted_view);
      let pairs = old.color.iter().zip(&new.color);
      let differing = pairs.filter(|(a, b)| a != b).count();
      assert!(
        differing <= SLANT_BOUND,
        "sprite {index}: {differing} pixels differ"
      );
      // The picture is not empty: the slanted sprite fills its pixels.
      let solid = texels.iter().copied().filter(|&t| is_solid(t)).count();
      let painted = new.color.iter().filter(|&&c| c != 0).count();
      assert!(
        painted >= SLANT_PIXELS_PER_TEXEL * solid,
        "sprite {index} paints only {painted} pixels"
      );
    }
  }

  #[test]
  fn r547_a_layer_is_a_front_and_a_back_just_outside_the_sprite() {
    let layer = ItemModel::layer_from_texels(&texels(|x, y| x == y), 3);
    assert_eq!(layer.triangles().len(), 4, "two quads, no sides");
    let depth = HALF_DEPTH + LAYER_LIFT;
    for tri in layer.triangles() {
      assert!(tri.corners.iter().all(|p| p.z.abs() == depth));
      assert_eq!(tri.tile, 3);
    }
    let sprite = ItemModel::from_texels(&texels(|x, y| x == y), 3);
    let max_front = sprite
      .triangles()
      .iter()
      .flat_map(|tri| tri.corners)
      .map(|p| p.z)
      .fold(f64::MIN, f64::max);
    assert!(depth > max_front, "the layer stands in front");
    let empty = ItemModel::layer_from_texels(&texels(|_, _| false), 3);
    assert!(empty.triangles().is_empty(), "no solid texel, no layer");
  }

  #[test]
  fn r547_a_tinted_model_keeps_its_triangles_and_changes_the_tint() {
    let layer = ItemModel::layer_from_texels(&texels(|_, _| true), 1);
    let tinted = layer.tinted([0.25, 0.5, 1.0]);
    assert_eq!(tinted.triangles().len(), layer.triangles().len());
    for (a, b) in tinted.triangles().iter().zip(layer.triangles()) {
      assert_eq!(a.tint, [0.25, 0.5, 1.0]);
      assert_eq!(a.corners, b.corners);
      assert_eq!(b.tint, UNIT_TINT, "the original is untouched");
    }
  }
}
