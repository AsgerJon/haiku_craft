//! Rasterizer: near-plane clipping and a perspective triangle fill.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Direction, Rgb, Vec3};

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Floats per packed corner: position, uv, light, shade, and tint.
///
/// Structural, see R123. `pack` and `unpack` fix the layout.
const ATTRS: usize = 11;

/// Floats per projected corner: pixel x, pixel y, 1 / z, then ATTRS.
///
/// Structural, see R123.
const CORNER: usize = ATTRS + 3;

/// Most corners a triangle has after clipping by one plane.
///
/// Structural, see R123.
const MAX_CLIP_CORNERS: usize = 4;

/// Samples sit at the centre of each pixel (architecture section 8).
const PIXEL_CENTRE: f32 = 0.5;

/// The largest colour channel value, 255. Structural, see R123.
const CHANNEL_MAX: f32 = 255.0;

/// A half turn in degrees. Structural, see R123.
const HALF_TURN_DEGREES: f32 = 180.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The attributes of one camera-space corner (see `pack`).
type Packed = [f32; ATTRS];

/// A projected corner: pixel x, pixel y, 1 / z, then attributes / z.
type Corner = [f32; CORNER];

/// A rasterizer for one camera and one framebuffer size.
///
/// Built once per frame (architecture section 8). It maps world points
/// into camera space, clips triangles at the near plane, and fills them
/// with a 1 / z depth test. Triangles are drawn whatever their winding.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Rasterizer {
  eye: Vec3,
  right: Vec3,
  up: Vec3,
  forward: Vec3,
  focal: f32,
  near: f32,
  far: f32,
  width: u32,
  height: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Rasterizer {
  /// A rasterizer that looks through `camera` at a `width` by `height`
  /// framebuffer.
  ///
  /// The right and up axes follow the yaw and pitch as `Vec3` does,
  /// then turn by the roll. Yaw 0 faces +Z with +X on the left.
  ///
  /// # Panics
  ///
  /// When the field of view is not strictly between 0 and 180 degrees,
  /// or when the near plane is not positive or the far plane is not
  /// beyond it.
  pub(crate) fn new(camera: &Camera, width: u32, height: u32) -> Rasterizer {
    assert!(
      camera.fov_y_degrees > 0.0 && camera.fov_y_degrees < HALF_TURN_DEGREES,
      "field of view must be between 0 and 180 degrees, got {}",
      camera.fov_y_degrees
    );
    assert!(
      camera.near > 0.0 && camera.far > camera.near,
      "need 0 < near < far, got near {} and far {}",
      camera.near,
      camera.far
    );
    let yaw = f64::from(camera.yaw).to_radians();
    let forward = Vec3::from_angles(camera.yaw, camera.pitch);
    let flat_right = Vec3::new(-yaw.cos(), 0.0, -yaw.sin());
    let flat_up = flat_right.cross(forward);
    let (sin, cos) = f64::from(camera.roll).to_radians().sin_cos();
    let half_fov = f64::from(camera.fov_y_degrees).to_radians() / 2.0;
    let focal = f64::from(height) / 2.0 / half_fov.tan();
    Rasterizer {
      eye: camera.eye,
      right: flat_right * cos + flat_up * sin,
      up: flat_up * cos - flat_right * sin,
      forward,
      focal: focal as f32,
      near: camera.near,
      far: camera.far,
      width,
      height,
    }
  }

  /// The camera-space point `[x, y, z]` of a world point, in blocks.
  ///
  /// The subtraction of the eye happens in double precision, so far
  /// world points keep their accuracy in single precision.
  ///
  /// # Panics
  ///
  /// When a component of `p` is not finite.
  pub(crate) fn to_view(&self, p: Vec3) -> [f32; 3] {
    assert!(
      p.x.is_finite() && p.y.is_finite() && p.z.is_finite(),
      "cannot view a point that is not finite: {p:?}"
    );
    let d = p - self.eye;
    [
      d.dot(self.right) as f32,
      d.dot(self.up) as f32,
      d.dot(self.forward) as f32,
    ]
  }

  /// The place of the eye, in the coordinates of the world.
  pub(crate) fn eye(&self) -> Vec3 {
    self.eye
  }

  /// Whether the eye sees a face that looks to `looks` and lies in the plane
  /// through the point `p`, across that way (R683).
  ///
  /// A face with a way is seen only from the side to which it looks, and one
  /// without from both. `turned_away` in the terrain shader is the same rule
  /// on the GPU.
  pub(crate) fn sees(&self, looks: Option<Direction>, p: Vec3) -> bool {
    let Some(way) = looks else {
      return true;
    };
    let (dx, dy, dz) = way.offset();
    let out = Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz));
    out.dot(self.eye - p) > 0.0
  }

  /// Fills a camera-space triangle and returns how many triangles went
  /// to the fill after clipping at the near plane.
  ///
  /// `shade` receives the interpolated attributes of each covered pixel
  /// and returns its colour and alpha, or None to discard the pixel
  /// (cutout blocks). An opaque triangle writes colour and depth. A
  /// translucent one blends by the alpha and tests depth without
  /// writing it, so the renderer sorts translucent triangles itself.
  ///
  /// # Panics
  ///
  /// When the framebuffer size differs from the rasterizer size, when a
  /// position is not finite, or when the corners do not share a tile.
  pub(crate) fn draw_triangle<F>(
    &self,
    fb: &mut Framebuffer,
    tri: [Vertex; 3],
    translucent: bool,
    shade: F,
  ) -> u32
  where
    F: Fn(&Vertex) -> Option<(Rgb, f32)>,
  {
    assert!(
      fb.width == self.width && fb.height == self.height,
      "framebuffer {}x{} does not match rasterizer {}x{}",
      fb.width,
      fb.height,
      self.width,
      self.height
    );
    assert!(
      tri.iter().all(|v| v.position.iter().all(|c| c.is_finite())),
      "triangle positions must be finite"
    );
    let tile = tri[0].tile;
    assert!(
      tri.iter().all(|v| v.tile == tile),
      "triangle corners must share one tile"
    );
    let packed = [pack(&tri[0]), pack(&tri[1]), pack(&tri[2])];
    let mut clipped = [[0.0_f32; ATTRS]; MAX_CLIP_CORNERS];
    let count = clip_near(&packed, self.near, &mut clipped);
    if count < 3 {
      return 0;
    }
    for i in 1..count - 1 {
      let corners = [
        self.project(&clipped[0]),
        self.project(&clipped[i]),
        self.project(&clipped[i + 1]),
      ];
      self.fill(fb, corners, tile, translucent, &shade);
    }
    (count - 2) as u32
  }

  /// The screen corner of a camera-space corner.
  ///
  /// The attributes are divided by depth, so a linear interpolation
  /// over the screen followed by a division gives perspective-correct
  /// values.
  fn project(&self, p: &Packed) -> Corner {
    let inv_z = 1.0 / p[2];
    let mut corner = [0.0_f32; CORNER];
    corner[0] = self.width as f32 / 2.0 + self.focal * p[0] * inv_z;
    corner[1] = self.height as f32 / 2.0 - self.focal * p[1] * inv_z;
    corner[2] = inv_z;
    for (slot, &value) in corner[3..].iter_mut().zip(p.iter()) {
      *slot = value * inv_z;
    }
    corner
  }

  /// Fills one projected triangle pixel by pixel.
  fn fill<F>(
    &self,
    fb: &mut Framebuffer,
    tri: [Corner; 3],
    tile: u32,
    translucent: bool,
    shade: &F,
  ) where
    F: Fn(&Vertex) -> Option<(Rgb, f32)>,
  {
    let [a, b, c] = tri;
    let area = edge(a, b, c[0], c[1]);
    if area == 0.0 {
      return;
    }
    let last_x = self.width as f32 - 1.0;
    let last_y = self.height as f32 - 1.0;
    let min_x = a[0].min(b[0]).min(c[0]).floor().max(0.0);
    let max_x = a[0].max(b[0]).max(c[0]).ceil().min(last_x);
    let min_y = a[1].min(b[1]).min(c[1]).floor().max(0.0);
    let max_y = a[1].max(b[1]).max(c[1]).ceil().min(last_y);
    if max_x < min_x || max_y < min_y {
      return;
    }
    let stride = self.width as usize;
    let (x_lo, x_hi) = (min_x as usize, max_x as usize);
    let (y_lo, y_hi) = (min_y as usize, max_y as usize);
    for y in y_lo..=y_hi {
      let py = y as f32 + PIXEL_CENTRE;
      for x in x_lo..=x_hi {
        let px = x as f32 + PIXEL_CENTRE;
        let w0 = edge(b, c, px, py) / area;
        let w1 = edge(c, a, px, py) / area;
        let w2 = edge(a, b, px, py) / area;
        if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
          continue;
        }
        let inv_z = w0 * a[2] + w1 * b[2] + w2 * c[2];
        let idx = y * stride + x;
        if inv_z <= fb.depth[idx] || 1.0 / inv_z > self.far {
          continue;
        }
        let mut attrs = [0.0_f32; ATTRS];
        for (k, slot) in attrs.iter_mut().enumerate() {
          let mix = w0 * a[3 + k] + w1 * b[3 + k] + w2 * c[3 + k];
          *slot = mix / inv_z;
        }
        let Some((rgb, alpha)) = shade(&unpack(&attrs, tile)) else {
          continue;
        };
        if translucent {
          fb.color[idx] = blend(rgb, alpha, fb.color[idx]);
        } else {
          fb.color[idx] = rgb.to_u32();
          fb.depth[idx] = inv_z;
        }
      }
    }
  }
}

/// The attributes of a camera-space corner, in `ATTRS` order.
fn pack(v: &Vertex) -> Packed {
  let [x, y, z] = v.position;
  let [u, w] = v.uv;
  let [r, g, b] = v.tint;
  [x, y, z, u, w, v.block_light, v.sky_light, v.shade, r, g, b]
}

/// Rebuilds a vertex from packed attributes.
fn unpack(a: &Packed, tile: u32) -> Vertex {
  Vertex {
    position: [a[0], a[1], a[2]],
    uv: [a[3], a[4]],
    tile,
    block_light: a[5],
    sky_light: a[6],
    shade: a[7],
    tint: [a[8], a[9], a[10]],
    // The face was asked for its side before it came here (`sees`).
    looks: None,
  }
}

/// Twice the signed area of `a`, `b`, and the point `(px, py)`.
fn edge(a: Corner, b: Corner, px: f32, py: f32) -> f32 {
  (b[0] - a[0]) * (py - a[1]) - (b[1] - a[1]) * (px - a[0])
}

/// Clips a triangle to the half space `z >= near`.
///
/// Writes up to `MAX_CLIP_CORNERS` corners to `out` and returns how many
/// were written. A triangle gives 0, 3, or 4 corners.
fn clip_near(
  input: &[Packed; 3],
  near: f32,
  out: &mut [Packed; MAX_CLIP_CORNERS],
) -> usize {
  let mut count = 0;
  for (i, &cur) in input.iter().enumerate() {
    let prev = input[(i + 2) % 3];
    let cur_in = cur[2] >= near;
    let prev_in = prev[2] >= near;
    if cur_in != prev_in {
      out[count] = crossing(&prev, &cur, near);
      count += 1;
    }
    if cur_in {
      out[count] = cur;
      count += 1;
    }
  }
  count
}

/// The point where the edge from `a` to `b` meets the plane at `near`.
fn crossing(a: &Packed, b: &Packed, near: f32) -> Packed {
  let t = (near - a[2]) / (b[2] - a[2]);
  let mut out = [0.0_f32; ATTRS];
  for (k, slot) in out.iter_mut().enumerate() {
    *slot = a[k] + (b[k] - a[k]) * t;
  }
  out
}

/// Mixes `src` over the packed colour `dst` by `alpha`.
fn blend(src: Rgb, alpha: f32, dst: u32) -> u32 {
  let over = |s: u8, shift: u32| -> u32 {
    let d = ((dst >> shift) & 0xFF) as f32;
    let mixed = f32::from(s) * alpha + d * (1.0 - alpha);
    u32::from(channel(mixed))
  };
  (over(src.r, 16) << 16) | (over(src.g, 8) << 8) | over(src.b, 0)
}

/// Rounds a colour channel to the range 0 to 255.
fn channel(value: f32) -> u8 {
  value.round().clamp(0.0, CHANNEL_MAX) as u8
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::cell::Cell;

  /// Pixel index of the centre of a 16 by 16 framebuffer (R121).
  const CENTRE: usize = 8 * 16 + 8;

  fn camera(fov: f32) -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: fov,
      near: 0.05,
      far: 100.0,
    }
  }

  fn corner(x: f32, y: f32, z: f32, tile: u32) -> Vertex {
    Vertex {
      position: [x, y, z],
      uv: [0.5, 0.5],
      tile,
      block_light: 15.0,
      sky_light: 15.0,
      shade: 1.0,
      tint: [1.0, 1.0, 1.0],
      looks: None,
    }
  }

  fn solid(c: u32) -> impl Fn(&Vertex) -> Option<(Rgb, f32)> {
    move |_| Some((Rgb::from_hex(c), 1.0))
  }

  /// A triangle that covers the centre of the view at depth `z`.
  fn centred(z: f32) -> [Vertex; 3] {
    [
      corner(-1.0, -1.0, z, 0),
      corner(1.0, -1.0, z, 0),
      corner(0.0, 1.0, z, 0),
    ]
  }

  #[test]
  fn to_view_puts_east_on_the_left_when_facing_south() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let east = r.to_view(Vec3::new(1.0, 0.0, 0.0));
    assert!((east[0] + 1.0).abs() < 1e-6, "{east:?}");
    let ahead = r.to_view(Vec3::new(0.0, 0.0, 5.0));
    assert!((ahead[2] - 5.0).abs() < 1e-6, "{ahead:?}");
  }

  #[test]
  fn to_view_puts_up_on_positive_y() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let up = r.to_view(Vec3::new(0.0, 1.0, 0.0));
    assert!((up[1] - 1.0).abs() < 1e-6, "{up:?}");
  }

  #[test]
  fn to_view_subtracts_the_eye_first() {
    let mut cam = camera(70.0);
    cam.eye = Vec3::new(10.0, 20.0, 30.0);
    let r = Rasterizer::new(&cam, 16, 16);
    let v = r.to_view(Vec3::new(10.0, 20.0, 35.0));
    assert!((v[2] - 5.0).abs() < 1e-6, "{v:?}");
  }

  #[test]
  fn spec_12_12_fov_70_top_edge_is_35_degrees() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let top = 2.0_f32 * 35.0_f32.to_radians().tan();
    let screen = r.project(&pack(&corner(0.0, top, 2.0, 0)));
    assert!(screen[1].abs() < 1e-3, "top edge at row {}", screen[1]);
    let middle = r.project(&pack(&corner(0.0, 0.0, 2.0, 0)));
    assert!((middle[0] - 8.0).abs() < 1e-4, "{middle:?}");
    assert!((middle[1] - 8.0).abs() < 1e-4, "{middle:?}");
  }

  #[test]
  fn draw_fills_the_centre_and_reports_one_triangle() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    let n = r.draw_triangle(&mut fb, centred(2.0), false, solid(0x00_FF_00));
    assert_eq!(n, 1);
    assert_eq!(fb.color[CENTRE], 0x00_FF_00);
    assert!(
      (fb.depth[CENTRE] - 0.5).abs() < 1e-5,
      "{}",
      fb.depth[CENTRE]
    );
  }

  #[test]
  fn nearer_surface_overwrites_the_farther_one() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    r.draw_triangle(&mut fb, centred(4.0), false, solid(0xFF_00_00));
    r.draw_triangle(&mut fb, centred(2.0), false, solid(0x00_FF_00));
    assert_eq!(fb.color[CENTRE], 0x00_FF_00);
    r.draw_triangle(&mut fb, centred(4.0), false, solid(0xFF_00_00));
    assert_eq!(fb.color[CENTRE], 0x00_FF_00);
  }

  #[test]
  fn farther_surface_does_not_overwrite_the_nearer_one() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    r.draw_triangle(&mut fb, centred(2.0), false, solid(0x00_FF_00));
    r.draw_triangle(&mut fb, centred(4.0), false, solid(0xFF_00_00));
    assert_eq!(fb.color[CENTRE], 0x00_FF_00);
    assert!((fb.depth[CENTRE] - 0.5).abs() < 1e-5);
  }

  #[test]
  fn shader_sees_the_depth_of_a_flat_triangle() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    let seen = Cell::new(0.0_f32);
    r.draw_triangle(&mut fb, centred(2.0), false, |v| {
      seen.set(v.position[2]);
      Some((Rgb::from_hex(0x00_00_00), 1.0))
    });
    assert!((seen.get() - 2.0).abs() < 1e-4, "{}", seen.get());
  }

  #[test]
  fn triangle_behind_the_near_plane_draws_nothing() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    let behind = [
      corner(-1.0, -1.0, -2.0, 0),
      corner(1.0, -1.0, -2.0, 0),
      corner(0.0, 1.0, -2.0, 0),
    ];
    let n = r.draw_triangle(&mut fb, behind, false, solid(0xFF_FF_FF));
    assert_eq!(n, 0);
    assert!(fb.depth.iter().all(|&d| d == 0.0));
  }

  #[test]
  fn spec_12_12_near_clip_keeps_the_part_in_front() {
    let r = Rasterizer::new(&camera(70.0), 8, 8);
    let mut fb = Framebuffer::new(8, 8);
    let crossing_tri = [
      corner(0.0, 1.0, -1.0, 0),
      corner(1.0, -1.0, 2.0, 0),
      corner(-1.0, -1.0, 2.0, 0),
    ];
    let n = r.draw_triangle(&mut fb, crossing_tri, false, solid(0xFF_FF_FF));
    assert_eq!(n, 2);
    assert!(fb.depth.iter().any(|&d| d > 0.0), "nothing was drawn");
    let nearest = 1.0 / 0.05;
    assert!(fb.depth.iter().all(|&d| d <= nearest + 1e-3));
  }

  #[test]
  fn translucent_blends_and_leaves_depth_alone() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    fb.clear(Rgb::from_hex(0x00_00_00));
    let half = |_: &Vertex| Some((Rgb::from_hex(0xFF_FF_FF), 0.5));
    r.draw_triangle(&mut fb, centred(2.0), true, half);
    assert_eq!(fb.color[CENTRE], 0x00_80_80_80);
    assert_eq!(fb.depth[CENTRE], 0.0);
  }

  #[test]
  fn discarded_pixels_leave_both_buffers_alone() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    let n = r.draw_triangle(&mut fb, centred(2.0), false, |_| None);
    assert_eq!(n, 1);
    assert!(fb.color.iter().all(|&c| c == 0));
    assert!(fb.depth.iter().all(|&d| d == 0.0));
  }

  #[test]
  #[should_panic(expected = "not finite")]
  fn to_view_panics_on_a_nan_point() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    r.to_view(Vec3::new(f64::NAN, 0.0, 0.0));
  }

  #[test]
  #[should_panic(expected = "field of view")]
  fn new_panics_on_a_zero_field_of_view() {
    Rasterizer::new(&camera(0.0), 16, 16);
  }

  #[test]
  #[should_panic(expected = "does not match")]
  fn draw_panics_on_a_framebuffer_of_another_size() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(8, 8);
    r.draw_triangle(&mut fb, centred(2.0), false, solid(0));
  }

  #[test]
  #[should_panic(expected = "share one tile")]
  fn draw_panics_when_corners_use_different_tiles() {
    let r = Rasterizer::new(&camera(70.0), 16, 16);
    let mut fb = Framebuffer::new(16, 16);
    let mixed = [
      corner(-1.0, -1.0, 2.0, 0),
      corner(1.0, -1.0, 2.0, 1),
      corner(0.0, 1.0, 2.0, 0),
    ];
    r.draw_triangle(&mut fb, mixed, false, solid(0));
  }
}
