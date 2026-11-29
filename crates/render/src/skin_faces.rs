//! SkinFaces: a box of the player model drawn one flat quad per texel of
//! its skin region, so that the skin shows as it is laid out (R173).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::flat_batch::FlatBatch;
use crate::skin::Skin;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One face of a box: its corners top left, top right, bottom right, and
/// bottom left as seen from outside, and its texel rectangle (`u`, `v`,
/// width, height) in the skin.
type Face = ([Vec3; 4], (u32, u32, u32, u32));

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The six faces of the box from `min` to `max`, grown by `grow` on every
/// side. The faces take their texels from the region at `origin` with
/// `size` (width, height, depth in texels), laid out as the skin lays them
/// out (R162).
fn box_faces(
  min: Vec3,
  max: Vec3,
  grow: f64,
  origin: (u32, u32),
  size: [u32; 3],
) -> [Face; 6] {
  let (x0, y0, z0) = (min.x - grow, min.y - grow, min.z - grow);
  let (x1, y1, z1) = (max.x + grow, max.y + grow, max.z + grow);
  let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
  let [w, h, d] = size;
  let (u, v) = origin;
  [
    (
      [c(x0, y1, z1), c(x1, y1, z1), c(x1, y0, z1), c(x0, y0, z1)],
      (u + d, v + d, w, h),
    ),
    (
      [c(x1, y1, z0), c(x0, y1, z0), c(x0, y0, z0), c(x1, y0, z0)],
      (u + 2 * d + w, v + d, w, h),
    ),
    (
      [c(x0, y1, z0), c(x0, y1, z1), c(x0, y0, z1), c(x0, y0, z0)],
      (u, v + d, d, h),
    ),
    (
      [c(x1, y1, z1), c(x1, y1, z0), c(x1, y0, z0), c(x1, y0, z1)],
      (u + d + w, v + d, d, h),
    ),
    (
      [c(x0, y1, z0), c(x1, y1, z0), c(x1, y1, z1), c(x0, y1, z1)],
      (u + d, v, w, d),
    ),
    (
      [c(x0, y0, z1), c(x1, y0, z1), c(x1, y0, z0), c(x0, y0, z0)],
      (u + d + w, v, w, d),
    ),
  ]
}

/// Records every solid texel of the box from `min` to `max`, grown by
/// `grow`, as a flat quad of the texel's colour (R173). `to_world` maps a
/// point of the model into the world, and `light` maps the unit normal of
/// a face to its brightness, as the flat boxes are lit. Texels with a hole
/// alpha are not recorded. Returns the number of triangles recorded.
pub(crate) fn push_texels(
  batch: &mut FlatBatch,
  skin: &Skin,
  bounds: (Vec3, Vec3),
  grow: f64,
  texels: ((u32, u32), [u32; 3]),
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let ((min, max), (origin, size)) = (bounds, texels);
  let centre = (min + max) * 0.5;
  let mut count = 0;
  for (corners, (tu, tv, tw, th)) in box_faces(min, max, grow, origin, size)
  {
    let [tl, tr, _, bl] = corners;
    let across = tr - tl;
    let down = bl - tl;
    // The face is lit by its normal in the world, so the light turns with
    // the model: the normal is taken after the placement (R176).
    let (wtl, wtr, wbl) = (to_world(tl), to_world(tr), to_world(bl));
    let mut normal = (wtr - wtl).cross(wbl - wtl);
    let len = normal.length();
    if len < 1e-12 {
      continue;
    }
    normal = normal * (1.0 / len);
    let face_centre = to_world((corners[0] + corners[2]) * 0.5);
    if normal.dot(face_centre - to_world(centre)) < 0.0 {
      normal = -normal;
    }
    let face_light = light(normal);
    for j in 0..th {
      for i in 0..tw {
        let texel = skin.texel(tu + i, tv + j);
        if !Skin::is_solid(texel) {
          continue;
        }
        let colour = Rgb::from_hex(texel & 0xFF_FF_FF).scale(face_light);
        let (s0, s1) = (
          f64::from(i) / f64::from(tw),
          f64::from(i + 1) / f64::from(tw),
        );
        let (t0, t1) = (
          f64::from(j) / f64::from(th),
          f64::from(j + 1) / f64::from(th),
        );
        let point = |s: f64, t: f64| tl + across * s + down * t;
        let q = [
          to_world(point(s0, t0)),
          to_world(point(s1, t0)),
          to_world(point(s1, t1)),
          to_world(point(s0, t1)),
        ];
        for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
          batch.push_triangle(tri, colour);
          count += 1;
        }
      }
    }
  }
  count
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_pack_image::encode_png;

  /// A skin whose texels are all `argb`.
  fn solid(argb: [u8; 4]) -> Skin {
    let side = crate::skin::SKIN_SIDE;
    let data: Vec<u8> = (0..side * side)
      .flat_map(|_| [argb[1], argb[2], argb[3], argb[0]])
      .collect();
    let png = encode_png(side, side, png::ColorType::Rgba, &data);
    Skin::from_png(&png).expect("a solid skin")
  }

  #[test]
  fn a_box_is_one_quad_per_texel_of_its_faces() {
    let mut batch = FlatBatch::new();
    let skin = solid([0xFF, 0x20, 0x90, 0xF0]);
    let (min, max) =
      (Vec3::new(-0.25, 0.0, -0.25), Vec3::new(0.25, 0.5, 0.25));
    let drawn = push_texels(
      &mut batch,
      &skin,
      (min, max),
      0.0,
      ((0, 0), [4, 8, 4]),
      |p| p,
      |_| 1.0,
    );
    // The front, back, and two sides are 4 by 8 texels; the top and bottom
    // are 4 by 4. Each texel is two triangles.
    let texels = 4 * (4 * 8) + 2 * (4 * 4);
    assert_eq!(drawn, 2 * texels as u32);
    assert_eq!(batch.triangles().len(), 2 * texels);
  }

  #[test]
  fn every_face_reads_upright_from_outside() {
    // Across the face (texel columns) times down it (texel rows) must point
    // against the outward normal, as it does for a texture seen from
    // outside, so that no face is mirrored.
    let (min, max) =
      (Vec3::new(-0.25, 0.0, -0.25), Vec3::new(0.25, 0.5, 0.25));
    let centre = (min + max) * 0.5;
    let mirrored: Vec<usize> = box_faces(min, max, 0.0, (0, 0), [4, 8, 4])
      .iter()
      .enumerate()
      .filter(|(_, (corners, _))| {
        let [tl, tr, _, bl] = *corners;
        let outward = (corners[0] + corners[2]) * 0.5 - centre;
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
  fn a_hole_texel_records_nothing() {
    let mut batch = FlatBatch::new();
    let skin = solid([0x00, 0x20, 0x90, 0xF0]);
    let (min, max) =
      (Vec3::new(-0.25, 0.0, -0.25), Vec3::new(0.25, 0.5, 0.25));
    let drawn = push_texels(
      &mut batch,
      &skin,
      (min, max),
      0.0,
      ((0, 0), [4, 8, 4]),
      |p| p,
      |_| 1.0,
    );
    assert_eq!(drawn, 0);
  }

  #[test]
  fn the_front_face_takes_the_texels_of_the_front_region() {
    let mut batch = FlatBatch::new();
    let skin = solid([0xFF, 0x20, 0x90, 0xF0]);
    let (min, max) =
      (Vec3::new(-0.25, 0.0, -0.25), Vec3::new(0.25, 0.5, 0.25));
    push_texels(
      &mut batch,
      &skin,
      (min, max),
      0.0,
      ((0, 0), [4, 4, 4]),
      |p| p,
      |_| 1.0,
    );
    let front = batch
      .triangles()
      .iter()
      .find(|t| t.corners.iter().all(|p| p.z > 0.2))
      .expect("a triangle on the +z face");
    assert_eq!(front.colour, Rgb::from_hex(0x20_90_F0).scale(1.0));
  }
}
