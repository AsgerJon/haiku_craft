//! FlatBatch: the world-space geometry of entities, recorded in order and
//! rasterized into a framebuffer by the CPU path.
//!
//! A batch holds flat triangles, lines, and skin faces. A skin face is
//! one face of a model box with the texels it shows (lag stage 16): the
//! GPU path draws it as two textured triangles, and the CPU path fills
//! one flat quad per solid texel.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::camera::Camera;
use crate::entity_model::EntityModel;
use crate::flat_line::FlatLine;
use crate::flat_triangle::FlatTriangle;
use crate::framebuffer::Framebuffer;
use crate::renderer::{half_tangents, project, scale_channels, view_basis};
use crate::skin_face::SkinFace;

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
  /// The skin faces, in the order they were recorded (lag stage 16).
  faces: Vec<SkinFace>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FlatBatch {
  /// An empty batch.
  pub(crate) fn new() -> FlatBatch {
    FlatBatch::default()
  }

  /// Empties every list and keeps their capacity.
  pub(crate) fn clear(&mut self) {
    self.triangles.clear();
    self.lines.clear();
    self.faces.clear();
  }

  /// Records a triangle with world-space `corners`, filled in `colour`.
  pub(crate) fn push_triangle(&mut self, corners: [Vec3; 3], colour: Rgb) {
    self.triangles.push(FlatTriangle { corners, colour });
  }

  /// Records a line from `a` to `b` in world space, drawn in `colour`.
  pub(crate) fn push_line(&mut self, a: Vec3, b: Vec3, colour: Rgb) {
    self.lines.push(FlatLine { a, b, colour });
  }

  /// Records a skin face (lag stage 16).
  ///
  /// # Panics
  ///
  /// When the face's texel rectangle is empty.
  pub(crate) fn push_face(&mut self, face: SkinFace) {
    let (_, _, tw, th) = face.rect;
    assert!(tw > 0 && th > 0, "a skin face shows at least one texel");
    self.faces.push(face);
  }

  /// How many triangles and skin faces are recorded, which `darken_since`
  /// takes as the place to start from (R572).
  pub(crate) fn mark(&self) -> (usize, usize) {
    (self.triangles.len(), self.faces.len())
  }

  /// Darkens the triangles and the skin faces recorded since `mark` by
  /// `lit`, a colour of the light map (L5997, R572). Both ways of drawing
  /// read the darkened values.
  ///
  /// A triangle is darkened channel by channel. A skin face carries one
  /// brightness to the shader and no colour, so it takes the mean of the
  /// channels, and the warm or blue hue of the light is lost on it
  /// (APPROX).
  ///
  /// # Panics
  ///
  /// When `mark` lies past the end of the batch.
  pub(crate) fn darken_since(&mut self, mark: (usize, usize), lit: Rgb) {
    let factor = [lit.r, lit.g, lit.b].map(|c| f32::from(c) / 255.0);
    for tri in &mut self.triangles[mark.0..] {
      tri.colour = scale_channels(tri.colour, factor);
    }
    let mean = factor.iter().sum::<f32>() / 3.0;
    for face in &mut self.faces[mark.1..] {
      face.light *= mean;
    }
  }

  /// The recorded triangles, in recording order.
  pub(crate) fn triangles(&self) -> &[FlatTriangle] {
    &self.triangles
  }

  /// The recorded skin faces, in recording order (lag stage 16).
  pub(crate) fn faces(&self) -> &[SkinFace] {
    &self.faces
  }

  /// The recorded lines, in recording order.
  pub(crate) fn lines(&self) -> &[FlatLine] {
    &self.lines
  }

  /// Fills every recorded triangle and skin face into `fb` as seen from
  /// `cam`.
  ///
  /// A triangle is skipped when any corner does not project, that is
  /// when a corner lies nearer than the near plane. The others are
  /// filled in recording order, each pixel kept only when nearer than
  /// the depth buffer. The skin faces follow the triangles: each solid
  /// texel of a face is filled as two flat triangles, with the texels
  /// read from the pictures of `models`. Returns the number of triangles
  /// filled.
  ///
  /// # Panics
  ///
  /// When `fb` has no rows, or a face names a picture `models` does not
  /// hold.
  pub(crate) fn fill(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    models: &EntityModel,
  ) -> u32 {
    let axes = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let size = (fb.width, fb.height);
    let to_screen = |p: Vec3| project(cam, axes, tangents, size, p);
    let mut count = 0;
    self.each_triangle(models, |tri| {
      let [a, b, c] = tri.corners.map(to_screen);
      if let (Some(a), Some(b), Some(c)) = (a, b, c) {
        fill_triangle(fb, [a, b, c], tri.colour.to_u32());
        count += 1;
      }
    });
    count
  }

  /// Calls `visit` with every flat triangle the CPU path fills: the
  /// recorded triangles in order, then two for each solid texel of every
  /// skin face, with the texels read from the pictures of `models`.
  ///
  /// # Panics
  ///
  /// When a face names a picture `models` does not hold.
  pub(crate) fn each_triangle(
    &self,
    models: &EntityModel,
    mut visit: impl FnMut(&FlatTriangle),
  ) {
    for tri in self.triangles() {
      visit(tri);
    }
    for face in self.faces() {
      let (tu, tv, tw, th) = face.rect;
      for j in 0..th {
        for i in 0..tw {
          let texel = models.skin_texel(face.key, tu + i, tv + j);
          let Some(colour) = face.texel_colour(texel) else {
            continue;
          };
          let q = face.texel_quad(i, j);
          for corners in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            visit(&FlatTriangle { corners, colour });
          }
        }
      }
    }
  }

  /// Every flat triangle the CPU path fills, as `each_triangle` gives
  /// them, for the tests that read colours and corners.
  #[cfg(test)]
  pub(crate) fn expanded(&self, models: &EntityModel) -> Vec<FlatTriangle> {
    let mut out = Vec::new();
    self.each_triangle(models, |tri| out.push(*tri));
    out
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
  use haiku_content::Content;

  use super::*;
  use crate::skin::{Skin, SKIN_SIDE};
  use crate::skin_key::SkinKey;

  /// The entity models, with a player skin of the one colour `argb`.
  fn models(argb: u32) -> EntityModel {
    let mut model = EntityModel::new(Content::get());
    let count = (SKIN_SIDE * SKIN_SIDE) as usize;
    model.set_skin(Some(Skin::from_texels(vec![argb; count])));
    model
  }

  /// A face at depth `z` that covers every pixel of a 4 by 4 frame, with
  /// two by two texels of the player's skin.
  fn wide_face(z: f64) -> SkinFace {
    SkinFace {
      corners: [
        Vec3::new(-10.0, 10.0, z),
        Vec3::new(10.0, 10.0, z),
        Vec3::new(10.0, -10.0, z),
        Vec3::new(-10.0, -10.0, z),
      ],
      rect: (0, 0, 2, 2),
      key: SkinKey::Player,
      light: 1.0,
      overlay: None,
      tint: None,
    }
  }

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
  fn clear_empties_every_list() {
    let mut batch = FlatBatch::new();
    batch.push_triangle([Vec3::ZERO; 3], Rgb::from_hex(0));
    batch.push_line(Vec3::ZERO, Vec3::ZERO, Rgb::from_hex(0));
    batch.push_face(wide_face(2.0));
    assert_eq!(batch.triangles().len(), 1);
    assert_eq!(batch.lines().len(), 1);
    assert_eq!(batch.faces().len(), 1);
    batch.clear();
    assert!(batch.triangles().is_empty());
    assert!(batch.lines().is_empty());
    assert!(batch.faces().is_empty());
  }

  #[test]
  fn r572_darkening_reaches_only_what_follows_the_mark() {
    let grey = Rgb::from_hex(0x80_80_80);
    let mut batch = FlatBatch::new();
    batch.push_triangle([Vec3::ZERO; 3], grey);
    batch.push_face(wide_face(2.0));
    let mark = batch.mark();
    batch.push_triangle([Vec3::ZERO; 3], grey);
    batch.push_face(wide_face(4.0));
    // The light of a torch: full red, half green, and no blue.
    batch.darken_since(mark, Rgb::from_hex(0xFF_80_00));
    assert_eq!(batch.triangles()[0].colour, grey);
    assert_eq!(batch.triangles()[1].colour, Rgb::from_hex(0x80_40_00));
    assert_eq!(batch.faces()[0].light, 1.0);
    let half = batch.faces()[1].light;
    assert!((half - 0.5).abs() < 0.01, "the mean of the three: {half}");
    // Full light changes nothing.
    batch.darken_since(mark, Rgb::from_hex(0xFF_FF_FF));
    assert_eq!(batch.triangles()[1].colour, Rgb::from_hex(0x80_40_00));
    assert_eq!(batch.faces()[1].light, half);
  }

  #[test]
  #[should_panic(expected = "at least one texel")]
  fn a_face_without_texels_is_refused() {
    let empty = SkinFace {
      rect: (0, 0, 0, 2),
      ..wide_face(2.0)
    };
    FlatBatch::new().push_face(empty);
  }

  #[test]
  fn a_face_fills_two_triangles_per_solid_texel() {
    let mut batch = FlatBatch::new();
    batch.push_face(wide_face(2.0));
    let skin = models(0xFF_30_60_90);
    let mut fb = Framebuffer::new(4, 4);
    assert_eq!(batch.fill(&mut fb, &camera(), &skin), 8);
    assert!(fb.color.iter().all(|&c| c == 0x00_30_60_90));
    assert_eq!(batch.expanded(&skin).len(), 8);
  }

  #[test]
  fn a_face_of_hole_texels_fills_nothing() {
    let mut batch = FlatBatch::new();
    batch.push_face(wide_face(2.0));
    let mut fb = Framebuffer::new(4, 4);
    let filled = batch.fill(&mut fb, &camera(), &models(0x00_30_60_90));
    assert_eq!(filled, 0);
    assert!(fb.color.iter().all(|&c| c == 0));
  }

  #[test]
  fn a_face_and_a_triangle_share_the_depth_test() {
    let green = Rgb::from_hex(0x00_FF_00);
    let skin = models(0xFF_30_60_90);
    let mut batch = FlatBatch::new();
    batch.push_face(wide_face(4.0));
    batch.push_triangle(wide(2.0), green);
    let mut fb = Framebuffer::new(4, 4);
    batch.fill(&mut fb, &camera(), &skin);
    assert!(fb.color.iter().all(|&c| c == green.to_u32()));
    let mut batch = FlatBatch::new();
    batch.push_face(wide_face(2.0));
    batch.push_triangle(wide(4.0), green);
    let mut fb = Framebuffer::new(4, 4);
    batch.fill(&mut fb, &camera(), &skin);
    assert!(fb.color.iter().all(|&c| c == 0x00_30_60_90));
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
    let plain = models(0);
    assert_eq!(far_first.fill(&mut fb, &cam, &plain), 2);
    assert!(fb.color.iter().all(|&c| c == green.to_u32()));
    let mut near_first = FlatBatch::new();
    near_first.push_triangle(wide(2.0), green);
    near_first.push_triangle(wide(4.0), red);
    let mut fb = Framebuffer::new(4, 4);
    assert_eq!(near_first.fill(&mut fb, &cam, &plain), 2);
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
    assert_eq!(batch.fill(&mut fb, &cam, &models(0)), 0);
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
