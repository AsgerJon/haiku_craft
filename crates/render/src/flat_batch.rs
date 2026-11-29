//! FlatBatch: the world-space geometry of entities, recorded in order and
//! rasterized into a framebuffer by the CPU path.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::camera::Camera;
use crate::flat_line::FlatLine;
use crate::flat_triangle::FlatTriangle;
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, project, view_basis};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slack in the edge tests, so pixels on a shared edge are kept (own
/// tunable, R121).
const EPS: f64 = -1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The recorded geometry of a set of entities: triangles and lines in
/// world space (architecture section 8).
///
/// Entity models record into a batch, and the batch is filled into a
/// framebuffer later, in the order the geometry was recorded.
#[derive(Debug, Default)]
pub(crate) struct FlatBatch {
  /// The triangles, in the order they were recorded.
  triangles: Vec<FlatTriangle>,
  /// The lines, in the order they were recorded.
  lines: Vec<FlatLine>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FlatBatch {
  /// An empty batch.
  pub(crate) fn new() -> FlatBatch {
    FlatBatch::default()
  }

  /// Empties both lists and keeps their capacity.
  pub(crate) fn clear(&mut self) {
    self.triangles.clear();
    self.lines.clear();
  }

  /// Records a triangle with world-space `corners`, filled in `colour`.
  pub(crate) fn push_triangle(&mut self, corners: [Vec3; 3], colour: Rgb) {
    self.triangles.push(FlatTriangle { corners, colour });
  }

  /// Records a line from `a` to `b` in world space, drawn in `colour`.
  pub(crate) fn push_line(&mut self, a: Vec3, b: Vec3, colour: Rgb) {
    self.lines.push(FlatLine { a, b, colour });
  }

  /// The recorded triangles, in recording order.
  pub(crate) fn triangles(&self) -> &[FlatTriangle] {
    &self.triangles
  }

  /// The recorded lines, in recording order.
  pub(crate) fn lines(&self) -> &[FlatLine] {
    &self.lines
  }

  /// Fills every recorded triangle into `fb` as seen from `cam`.
  ///
  /// A triangle is skipped when any corner does not project, that is
  /// when a corner lies nearer than the near plane. The others are
  /// filled in recording order, each pixel kept only when nearer than
  /// the depth buffer. Returns the number of triangles filled.
  ///
  /// # Panics
  ///
  /// When `fb` has no rows.
  pub(crate) fn fill(&self, fb: &mut Framebuffer, cam: &Camera) -> u32 {
    let axes = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let size = (fb.width, fb.height);
    let mut count = 0;
    for tri in self.triangles() {
      let mut screen = [(0.0, 0.0, 0.0); 3];
      let mut visible = true;
      for (slot, p) in screen.iter_mut().zip(tri.corners) {
        match project(cam, axes, tangents, size, p) {
          Some(point) => *slot = point,
          None => visible = false,
        }
      }
      if visible {
        fill_triangle(fb, screen, tri.colour.to_u32());
        count += 1;
      }
    }
    count
  }

  /// Draws every recorded line into `fb` as seen from `cam`.
  ///
  /// Each segment is clipped at the near plane, then drawn with depth
  /// testing, in recording order.
  pub(crate) fn draw_lines(&self, fb: &mut Framebuffer, cam: &Camera) {
    for line in self.lines() {
      draw_segment(fb, cam, line.a, line.b, line.colour.to_u32());
    }
  }
}

/// Draws a line segment with depth testing, clipped at the near plane.
///
/// Serves the hitbox and chunk border overlays (12.10.2).
fn draw_segment(
  fb: &mut Framebuffer,
  cam: &Camera,
  a: Vec3,
  b: Vec3,
  colour: u32,
) {
  let axes = view_basis(cam);
  let near = f64::from(cam.near);
  let za = (a - cam.eye).dot(axes.0);
  let zb = (b - cam.eye).dot(axes.0);
  if za < near && zb < near {
    return;
  }
  let (a, b) = if za < near {
    (a.lerp(b, (near - za) / (zb - za)), b)
  } else if zb < near {
    (a, a.lerp(b, (near - za) / (zb - za)))
  } else {
    (a, b)
  };
  let tangents = half_tangents(cam, fb.width, fb.height);
  let size = (fb.width, fb.height);
  let Some((x0, y0, z0)) = project(cam, axes, tangents, size, a) else {
    return;
  };
  let Some((x1, y1, z1)) = project(cam, axes, tangents, size, b) else {
    return;
  };
  let dx = x1 - x0;
  let dy = y1 - y0;
  let steps = dx.abs().max(dy.abs()).ceil().clamp(1.0, 8192.0) as u32;
  let stride = fb.width as usize;
  for s in 0..=steps {
    let t = f64::from(s) / f64::from(steps);
    let px = (x0 + dx * t).floor();
    let py = (y0 + dy * t).floor();
    if px < 0.0 || py < 0.0 {
      continue;
    }
    if px >= f64::from(fb.width) || py >= f64::from(fb.height) {
      continue;
    }
    let inv = z0 + (z1 - z0) * t;
    let idx = py as usize * stride + px as usize;
    if inv > f64::from(fb.depth[idx]) {
      fb.depth[idx] = inv as f32;
      fb.color[idx] = colour;
    }
  }
}

/// Fills a screen triangle of (x, y, 1/z) points with a flat colour,
/// keeping only pixels nearer than the depth buffer.
fn fill_triangle(
  fb: &mut Framebuffer,
  tri: [(f64, f64, f64); 3],
  colour: u32,
) {
  let [(ax, ay, az), (bx, by, bz), (cx, cy, cz)] = tri;
  let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
  if area.abs() < 1e-12 {
    return;
  }
  let width = fb.width as f64;
  let height = fb.height as f64;
  let min_x = ax.min(bx).min(cx).floor().max(0.0);
  let max_x = ax.max(bx).max(cx).ceil().min(width - 1.0);
  let min_y = ay.min(by).min(cy).floor().max(0.0);
  let max_y = ay.max(by).max(cy).ceil().min(height - 1.0);
  if min_x > max_x || min_y > max_y {
    return;
  }
  let stride = fb.width as usize;
  for py in min_y as usize..=max_y as usize {
    for px in min_x as usize..=max_x as usize {
      let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
      let w0 = ((bx - x) * (cy - y) - (by - y) * (cx - x)) / area;
      let w1 = ((x - ax) * (cy - ay) - (y - ay) * (cx - ax)) / area;
      let w2 = 1.0 - w0 - w1;
      if w0 < EPS || w1 < EPS || w2 < EPS {
        continue;
      }
      let inv = w0 * az + w1 * bz + w2 * cz;
      let idx = py * stride + px;
      if inv > f64::from(fb.depth[idx]) {
        fb.depth[idx] = inv as f32;
        fb.color[idx] = colour;
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A camera at the origin looking along +Z, 70 degrees high.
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

  /// A triangle at depth `z` that covers every pixel of a 4 by 4 frame.
  fn wide(z: f64) -> [Vec3; 3] {
    [
      Vec3::new(-10.0, -10.0, z),
      Vec3::new(30.0, -10.0, z),
      Vec3::new(-10.0, 30.0, z),
    ]
  }

  #[test]
  fn clear_empties_both_lists() {
    let mut batch = FlatBatch::new();
    batch.push_triangle([Vec3::ZERO; 3], Rgb::from_hex(0));
    batch.push_line(Vec3::ZERO, Vec3::ZERO, Rgb::from_hex(0));
    assert_eq!(batch.triangles().len(), 1);
    assert_eq!(batch.lines().len(), 1);
    batch.clear();
    assert!(batch.triangles().is_empty());
    assert!(batch.lines().is_empty());
  }

  #[test]
  fn fill_triangle_writes_nearer_pixels_only() {
    let mut fb = Framebuffer::new(4, 4);
    let near = [(0.0, 0.0, 2.0), (4.0, 0.0, 2.0), (0.0, 4.0, 2.0)];
    fill_triangle(&mut fb, near, 0x0000_FF00);
    assert_eq!(fb.color[0], 0x0000_FF00);
    let far = [(0.0, 0.0, 1.0), (4.0, 0.0, 1.0), (0.0, 4.0, 1.0)];
    fill_triangle(&mut fb, far, 0x00FF_0000);
    assert_eq!(fb.color[0], 0x0000_FF00);
  }

  #[test]
  fn fill_keeps_the_nearer_triangle_in_either_order() {
    let cam = camera();
    let red = Rgb::from_hex(0xFF_00_00);
    let green = Rgb::from_hex(0x00_FF_00);
    let mut far_first = FlatBatch::new();
    far_first.push_triangle(wide(4.0), red);
    far_first.push_triangle(wide(2.0), green);
    let mut fb = Framebuffer::new(4, 4);
    assert_eq!(far_first.fill(&mut fb, &cam), 2);
    assert!(fb.color.iter().all(|&c| c == green.to_u32()));
    let mut near_first = FlatBatch::new();
    near_first.push_triangle(wide(2.0), green);
    near_first.push_triangle(wide(4.0), red);
    let mut fb = Framebuffer::new(4, 4);
    assert_eq!(near_first.fill(&mut fb, &cam), 2);
    assert!(fb.color.iter().all(|&c| c == green.to_u32()));
  }

  #[test]
  fn fill_skips_a_triangle_with_a_corner_behind_the_eye() {
    let cam = camera();
    let mut batch = FlatBatch::new();
    let behind = [
      Vec3::new(-10.0, -10.0, 2.0),
      Vec3::new(30.0, -10.0, 2.0),
      Vec3::new(0.0, 0.0, -1.0),
    ];
    batch.push_triangle(behind, Rgb::from_hex(0xFF_FF_FF));
    let mut fb = Framebuffer::new(4, 4);
    assert_eq!(batch.fill(&mut fb, &cam), 0);
    assert!(fb.color.iter().all(|&c| c == 0));
    assert!(fb.depth.iter().all(|&d| d == 0.0));
  }

  #[test]
  fn draw_lines_writes_the_centre_row_of_a_line_ahead() {
    let cam = camera();
    let red = Rgb::from_hex(0xFF_00_00);
    let mut batch = FlatBatch::new();
    let a = Vec3::new(-10.0, 0.0, 2.0);
    let b = Vec3::new(10.0, 0.0, 2.0);
    batch.push_line(a, b, red);
    let mut fb = Framebuffer::new(4, 4);
    batch.draw_lines(&mut fb, &cam);
    for (i, &c) in fb.color.iter().enumerate() {
      let want = if i / 4 == 2 { red.to_u32() } else { 0 };
      assert_eq!(c, want);
    }
  }

  #[test]
  fn draw_lines_skips_a_line_wholly_behind_the_eye() {
    let cam = camera();
    let mut batch = FlatBatch::new();
    let a = Vec3::new(0.0, 0.0, -5.0);
    let b = Vec3::new(0.0, 0.0, -1.0);
    batch.push_line(a, b, Rgb::from_hex(0xFF_FF_FF));
    let mut fb = Framebuffer::new(4, 4);
    batch.draw_lines(&mut fb, &cam);
    assert!(fb.color.iter().all(|&c| c == 0));
  }
}
