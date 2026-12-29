//! SkinFaces: a box of a model recorded as six skin faces, each with its
//! rectangle of the skin, so that the skin shows as it is laid out (R173,
//! lag stage 16). A part of a box can be recorded too, with the texels of
//! the box at its place (R650).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::flat_batch::FlatBatch;
use crate::skin_face::{SkinFace, FACE_TRIANGLES};
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One face of a box: the indices of its corners in `box_corners`, top
/// left, top right, bottom right, and bottom left as seen from outside,
/// and its texel rectangle (`u`, `v`, width, height) in the skin.
type Face = ([usize; 4], (u32, u32, u32, u32));

/// The place of a box in a picture: the origin of its net, and its size as
/// width, height and depth, in texels.
pub(crate) type Net = ((u32, u32), [u32; 3]);

/// A part of a box: its low corner, counted from that of the box, and its
/// width, height and depth, in the units of the net of the box (R650).
pub(crate) type BoxPart = ([u32; 3], [u32; 3]);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The eight corners of the box from `min` to `max`, grown by `grow` on
/// every side. Corner `i` takes its x from bit 0 of `i`, its y from bit
/// 1, and its z from bit 2: the bit is 0 for the low side and 1 for the
/// high side.
fn box_corners(min: Vec3, max: Vec3, grow: f64) -> [Vec3; 8] {
  let low = Vec3::new(min.x - grow, min.y - grow, min.z - grow);
  let high = Vec3::new(max.x + grow, max.y + grow, max.z + grow);
  let mut corners = [Vec3::ZERO; 8];
  for (i, corner) in corners.iter_mut().enumerate() {
    let pick = |bit: usize, lo: f64, hi: f64| {
      if i & bit == 0 { lo } else { hi }
    };
    *corner = Vec3::new(
      pick(1, low.x, high.x),
      pick(2, low.y, high.y),
      pick(4, low.z, high.z),
    );
  }
  corners
}

/// The six faces of a box, by the corners of `box_corners`. The faces
/// take their texels from the region at `origin` with `size` (width,
/// height, depth in texels), laid out as the skin lays them out (R162):
/// front (high z), back, the low x side, the high x side, top, bottom.
fn box_faces(origin: (u32, u32), size: [u32; 3]) -> [Face; 6] {
  part_faces((origin, size), ([0; 3], size))
}

/// The six faces of the part `part` of a box with the net `net`, in the
/// order of `box_faces`: each has the texels that the face of the whole box
/// on that side has over or under it (R650).
fn part_faces(net: Net, part: BoxPart) -> [Face; 6] {
  let ((u, v), [w, h, d]) = net;
  let ([x, y, z], [pw, ph, pd]) = part;
  // The rows run down from the top of the box, and the columns of a face
  // from its left edge as seen from outside.
  let row = v + d + h - y - ph;
  let (right, behind) = (w - x - pw, d - z - pd);
  [
    ([6, 7, 5, 4], (u + d + x, row, pw, ph)),
    ([3, 2, 0, 1], (u + 2 * d + w + right, row, pw, ph)),
    ([2, 6, 4, 0], (u + z, row, pd, ph)),
    ([7, 3, 1, 5], (u + d + w + behind, row, pd, ph)),
    ([2, 3, 7, 6], (u + d + x, v + z, pw, pd)),
    ([4, 5, 1, 0], (u + d + w + x, v + behind, pw, pd)),
  ]
}

/// Records the six faces of the box from `min` to `max`, grown by `grow`,
/// each with its texel rectangle of the picture `skin.0` (R173, lag stage
/// 16). `skin.1` is the overlay blended over every texel, or None.
/// `to_world` maps a point of the model into the world and must be
/// affine, so that a face stays flat. It is called once for each corner
/// of the box and once for its centre. `light` maps the unit normal of a
/// face to its brightness, as the flat boxes are lit. A face with no
/// texels is not recorded. Returns the number of triangles the faces are
/// on the GPU, two per face.
pub(crate) fn push_faces(
  batch: &mut FlatBatch,
  skin: (SkinKey, Option<(Rgb, f32)>),
  bounds: (Vec3, Vec3),
  grow: f64,
  texels: ((u32, u32), [u32; 3]),
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let (key, overlay) = skin;
  let skin = (key, None, overlay);
  push_tinted_faces(batch, skin, bounds, grow, texels, to_world, light)
}

/// As `push_faces`, with every texel multiplied by the colour `skin.1`
/// first, or left as it is for None (R565, R566). `skin.2` is the overlay
/// blended over every texel after that, or None.
pub(crate) fn push_tinted_faces(
  batch: &mut FlatBatch,
  skin: (SkinKey, Option<Rgb>, Option<(Rgb, f32)>),
  bounds: (Vec3, Vec3),
  grow: f64,
  texels: ((u32, u32), [u32; 3]),
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let ((min, max), (origin, size)) = (bounds, texels);
  let world = box_corners(min, max, grow).map(&to_world);
  let centre = to_world((min + max) * 0.5);
  record(batch, skin, (world, centre), box_faces(origin, size), light)
}

/// Records the faces of the part `part` of a box that lies in the picture
/// of `skin.0` with the net `net`, so that a frame of bars can be cut out of
/// one box (R650). `low` is the low corner of the whole box in the model,
/// whose unit is that of the net, and the picture has `skin.1` texels to
/// it. `to_world` and `light` are as for `push_faces`. Returns the number of
/// triangles that the faces are on the GPU.
///
/// # Panics
///
/// In a debug build, when the part does not lie in the box.
pub(crate) fn push_part_faces(
  batch: &mut FlatBatch,
  skin: (SkinKey, u32),
  net: Net,
  (low, part): (Vec3, BoxPart),
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let (key, fine) = skin;
  let corner = |at: [u32; 3]| {
    let [x, y, z] = at.map(f64::from);
    Vec3::new(x, y, z)
  };
  let min = low + corner(part.0);
  let max = min + corner(part.1);
  let world = box_corners(min, max, 0.0).map(&to_world);
  let centre = to_world((min + max) * 0.5);
  let faces = part_faces(net, part).map(|(ids, (u, v, w, h))| {
    (ids, (u * fine, v * fine, w * fine, h * fine))
  });
  record(batch, (key, None, None), (world, centre), faces, light)
}

/// Records `faces` of a box with the corners `world.0` and the middle
/// `world.1` in the world; `skin` and `light` are as for
/// `push_tinted_faces`. Returns the triangles they are on the GPU.
fn record(
  batch: &mut FlatBatch,
  skin: (SkinKey, Option<Rgb>, Option<(Rgb, f32)>),
  (world, centre): ([Vec3; 8], Vec3),
  faces: [Face; 6],
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let (key, tint, overlay) = skin;
  let mut count = 0;
  for (ids, rect) in faces {
    let (_, _, tw, th) = rect;
    if tw == 0 || th == 0 {
      continue;
    }
    let corners = ids.map(|id| world[id]);
    // The face is lit by its normal in the world, so the light turns with
    // the model: the normal is taken after the placement (R176).
    let [wtl, wtr, wbr, wbl] = corners;
    let mut normal = (wtr - wtl).cross(wbl - wtl);
    let len = normal.length();
    if len < 1e-12 {
      continue;
    }
    normal = normal * (1.0 / len);
    // The placement is affine, so the middle of the face in the world
    // is the middle of two opposite corners.
    let face_centre = (wtl + wbr) * 0.5;
    if normal.dot(face_centre - centre) < 0.0 {
      normal = -normal;
    }
    batch.push_face(SkinFace {
      corners,
      rect,
      key,
      light: light(normal),
      overlay,
      tint,
      glint: None,
    });
    count += FACE_TRIANGLES;
  }
  count
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;

  use super::*;
  use crate::camera::Camera;
  use crate::entity_model::EntityModel;
  use crate::framebuffer::Framebuffer;
  use crate::skin::{Skin, SKIN_SIDE};

  /// The models with a player skin whose texels are all `argb`.
  fn models(argb: u32) -> EntityModel {
    let mut model = EntityModel::new(Content::get());
    let count = (SKIN_SIDE * SKIN_SIDE) as usize;
    model.set_skin(Some(Skin::from_texels(vec![argb; count])));
    model
  }

  /// A box half a block wide and deep and half a block tall, two blocks
  /// ahead of the camera of `camera`.
  fn bounds() -> (Vec3, Vec3) {
    (Vec3::new(-0.25, -0.25, 1.75), Vec3::new(0.25, 0.25, 2.25))
  }

  /// A camera at the origin looking along +Z.
  fn camera() -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 256.0,
    }
  }

  /// The faces of the box of `bounds` with a 4 by 8 by 4 texel region.
  fn boxed() -> FlatBatch {
    let mut batch = FlatBatch::new();
    let drawn = push_faces(
      &mut batch,
      (SkinKey::Player, None),
      bounds(),
      0.0,
      ((0, 0), [4, 8, 4]),
      |p| p,
      |_| 1.0,
    );
    assert_eq!(drawn, 6 * FACE_TRIANGLES);
    batch
  }

  #[test]
  fn a_box_is_six_faces_with_the_texels_of_its_sides() {
    let batch = boxed();
    assert!(batch.triangles().is_empty());
    let rects: Vec<(u32, u32, u32, u32)> =
      batch.faces().iter().map(|f| f.rect).collect();
    // Front, back, right, left, top, bottom, as the skin lays a box out.
    assert_eq!(
      rects,
      vec![
        (4, 4, 4, 8),
        (12, 4, 4, 8),
        (0, 4, 4, 8),
        (8, 4, 4, 8),
        (4, 0, 4, 4),
        (8, 0, 4, 4),
      ]
    );
  }

  #[test]
  fn the_cpu_fills_one_quad_per_solid_texel_in_view() {
    // Only the face toward the camera is filled nearer than the others,
    // but every texel of every face is offered to the depth test: the
    // front, back, and two sides are 4 by 8 texels, the top and bottom 4
    // by 4, and each texel is two triangles.
    let batch = boxed();
    let mut fb = Framebuffer::new(64, 64);
    let filled = batch.fill(&mut fb, &camera(), &models(0xFF_20_90_F0));
    let texels = 4 * (4 * 8) + 2 * (4 * 4);
    assert_eq!(filled, 2 * texels);
    let centre = fb.color[32 * 64 + 32];
    assert_eq!(centre, Rgb::from_hex(0x20_90_F0).to_u32());
  }

  #[test]
  fn r650_a_part_of_a_box_has_the_texels_of_the_box_at_its_place() {
    // A box of 2 by 6 by 6 at (26, 0). Its upper bar, one unit high, has
    // the top row of the four sides and the whole top.
    let net = ((26, 0), [2, 6, 6]);
    let rects = |part: BoxPart| part_faces(net, part).map(|(_, rect)| rect);
    assert_eq!(
      rects(([0, 5, 0], [2, 1, 6])),
      [
        (32, 6, 2, 1),
        (40, 6, 2, 1),
        (26, 6, 6, 1),
        (34, 6, 6, 1),
        (32, 0, 2, 6),
        (34, 0, 2, 6),
      ]
    );
    // The bar at the back, between the two others: the sides show it at
    // the edge toward the back, which is the left one of the low side and
    // the right one of the high side.
    assert_eq!(
      rects(([0, 1, 0], [2, 4, 1])),
      [
        (32, 7, 2, 4),
        (40, 7, 2, 4),
        (26, 7, 1, 4),
        (39, 7, 1, 4),
        (32, 0, 2, 1),
        (34, 5, 2, 1),
      ]
    );
    // The whole box as a part is the box.
    assert_eq!(part_faces(net, ([0; 3], net.1)), box_faces(net.0, net.1));
  }

  #[test]
  fn r650_a_part_lies_in_its_box_and_reads_a_finer_picture() {
    let mut batch = FlatBatch::new();
    let low = Vec3::new(-1.0, -3.0, -0.5);
    let drawn = push_part_faces(
      &mut batch,
      (SkinKey::Player, 2),
      ((0, 0), [2, 6, 6]),
      (low, ([0, 5, 0], [2, 1, 6])),
      |p| p,
      |_| 1.0,
    );
    assert_eq!(drawn, 6 * FACE_TRIANGLES);
    assert_eq!(batch.faces()[0].rect, (12, 12, 4, 2), "twice as fine");
    for face in batch.faces() {
      for p in face.corners {
        assert!((-1.0..=1.0).contains(&p.x), "{p:?}");
        assert!((2.0..=3.0).contains(&p.y), "{p:?}");
        assert!((-0.5..=5.5).contains(&p.z), "{p:?}");
      }
    }
  }

  #[test]
  fn every_face_reads_upright_from_outside() {
    // Across the face (texel columns) times down it (texel rows) must point
    // against the outward normal, as it does for a texture seen from
    // outside, so that no face is mirrored.
    let (min, max) =
      (Vec3::new(-0.25, 0.0, -0.25), Vec3::new(0.25, 0.5, 0.25));
    let centre = (min + max) * 0.5;
    let at = box_corners(min, max, 0.0);
    let mirrored: Vec<usize> = box_faces((0, 0), [4, 8, 4])
      .iter()
      .enumerate()
      .filter(|(_, (ids, _))| {
        let [tl, tr, br, bl] = ids.map(|id| at[id]);
        let outward = (tl + br) * 0.5 - centre;
        (tr - tl).cross(bl - tl).dot(outward) >= 0.0
      })
      .map(|(index, _)| index)
      .collect();
    assert!(
      mirrored.is_empty(),
      "mirrored faces (0 front, 1 back, 2 right, 3 left, 4 top, 5 bottom): \
       {mirrored:?}"
    );
  }

  #[test]
  fn a_hole_texel_fills_nothing() {
    let batch = boxed();
    let mut fb = Framebuffer::new(64, 64);
    let filled = batch.fill(&mut fb, &camera(), &models(0x00_20_90_F0));
    assert_eq!(filled, 0);
    assert!(fb.color.iter().all(|&c| c == 0));
  }

  #[test]
  fn a_box_side_without_texels_records_no_face() {
    let mut batch = FlatBatch::new();
    let drawn = push_faces(
      &mut batch,
      (SkinKey::Player, None),
      bounds(),
      0.0,
      ((0, 0), [4, 8, 0]),
      |p| p,
      |_| 1.0,
    );
    // A box with no depth in texels keeps its front and its back.
    assert_eq!(drawn, 2 * FACE_TRIANGLES);
    assert_eq!(batch.faces().len(), 2);
  }

  #[test]
  fn the_faces_carry_the_light_and_the_overlay() {
    let mut batch = FlatBatch::new();
    let red = Rgb::from_hex(0xFF_00_00);
    push_faces(
      &mut batch,
      (SkinKey::Player, Some((red, 0.25))),
      bounds(),
      0.0,
      ((0, 0), [4, 4, 4]),
      |p| p,
      |normal| if normal.y > 0.5 { 1.0 } else { 0.5 },
    );
    for face in batch.faces() {
      assert_eq!(face.overlay, Some((red, 0.25)));
      assert_eq!(face.key, SkinKey::Player);
    }
    // The top face is the fifth, and it alone looks up.
    let lights: Vec<f32> = batch.faces().iter().map(|f| f.light).collect();
    assert_eq!(lights, vec![0.5, 0.5, 0.5, 0.5, 1.0, 0.5]);
  }

  #[test]
  fn r565_tinted_faces_carry_the_tint_and_plain_ones_none() {
    let mut batch = FlatBatch::new();
    let dye = Rgb::from_hex(0x3C_44_AA);
    push_tinted_faces(
      &mut batch,
      (SkinKey::Player, Some(dye), None),
      bounds(),
      0.0,
      ((0, 0), [4, 8, 4]),
      |p| p,
      |_| 1.0,
    );
    assert_eq!(batch.faces().len(), 6);
    assert!(batch.faces().iter().all(|f| f.tint == Some(dye)));
    assert!(boxed().faces().iter().all(|f| f.tint.is_none()));
    // The CPU fills the white picture in the colour of the dye.
    let mut fb = Framebuffer::new(64, 64);
    batch.fill(&mut fb, &camera(), &models(0xFF_FF_FF_FF));
    assert_eq!(fb.color[32 * 64 + 32], dye.to_u32());
  }

  #[test]
  fn the_faces_follow_the_placement() {
    let mut batch = FlatBatch::new();
    let shift = Vec3::new(10.0, 0.0, 0.0);
    push_faces(
      &mut batch,
      (SkinKey::Player, None),
      bounds(),
      0.0,
      ((0, 0), [4, 4, 4]),
      |p| p + shift,
      |_| 1.0,
    );
    for face in batch.faces() {
      for corner in face.corners {
        assert!(corner.x > 9.0, "a corner stayed at {corner:?}");
      }
    }
  }

  #[test]
  fn the_corners_of_a_box_follow_their_bits() {
    let (min, max) = (Vec3::new(0.0, 1.0, 2.0), Vec3::new(3.0, 4.0, 5.0));
    let at = box_corners(min, max, 0.5);
    assert_eq!(at[0], Vec3::new(-0.5, 0.5, 1.5));
    assert_eq!(at[1], Vec3::new(3.5, 0.5, 1.5));
    assert_eq!(at[2], Vec3::new(-0.5, 4.5, 1.5));
    assert_eq!(at[4], Vec3::new(-0.5, 0.5, 5.5));
    assert_eq!(at[7], Vec3::new(3.5, 4.5, 5.5));
  }

  #[test]
  fn every_face_lies_in_one_side_of_its_box() {
    // The four corners of a face share the coordinate of its side: z for
    // the front and the back, x for the two sides, y for top and bottom.
    let at = box_corners(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0), 0.0);
    let axis_of = [2, 2, 0, 0, 1, 1];
    let side_of = [3.0, 0.0, 0.0, 1.0, 2.0, 0.0];
    let faces = box_faces((0, 0), [4, 8, 4]);
    for (face, (ids, _)) in faces.iter().enumerate() {
      for id in ids {
        let p = at[*id];
        let value = [p.x, p.y, p.z][axis_of[face]];
        assert_eq!(value, side_of[face], "face {face}, corner {id}");
      }
    }
  }

  #[test]
  fn the_placement_runs_once_per_corner_and_once_for_the_centre() {
    let calls = std::cell::Cell::new(0);
    let mut batch = FlatBatch::new();
    push_faces(
      &mut batch,
      (SkinKey::Player, None),
      bounds(),
      0.0,
      ((0, 0), [4, 8, 4]),
      |p| {
        calls.set(calls.get() + 1);
        p
      },
      |_| 1.0,
    );
    assert_eq!(calls.get(), 9);
  }
}
