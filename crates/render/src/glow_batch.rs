//! GlowBatch: the lights of a frame, as triangles that are added to the
//! picture (docs/dragon_design.md, 10.4; R646). Beams, round lights, rings,
//! dust and motes are all made of them.
//!
//! They are drawn after everything else of the world and are hidden by what
//! stands before them, but hide nothing themselves. The GPU adds them with a
//! pipeline of its own (`gpu_flat.rs`), and `fill` does the same without a
//! GPU, after the fog and the clouds. Both start from `seen`, so both show
//! the same but for the rounding.
//!
//! The fog takes a light at each corner by its own distance and not in each
//! pixel, and only by two thirds of the way, so a light is seen half as far
//! again as the land. A long beam therefore has a corner every few blocks
//! (`glow_shapes.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::camera::Camera;
use crate::fog::Fog;
use crate::framebuffer::Framebuffer;
use crate::glow_triangle::GlowTriangle;
use crate::gpu_frame::push_floats;
use crate::renderer::{half_tangents, view_basis};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of its way by which the fog takes a light, so that it outlasts
/// the land by half (APPROX, docs/dragon_design.md, 10.4; R646).
const FOG_SHARE: f64 = 2.0 / 3.0;

/// The largest value of a colour channel, 255 (structural).
const BYTE_MAX: f64 = 255.0;

/// The light of a channel that rounds to nothing in a picture of 8 bits a
/// channel. A triangle that has no more at any corner is left out.
const NOTHING: f32 = 0.5 / 255.0;

/// The most corners a triangle has once the near plane has cut it
/// (structural).
const MAX_CORNERS: usize = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The triangles of light of one frame, in world space.
#[derive(Debug, Default)]
pub(crate) struct GlowBatch {
  /// The triangles, in the order they were recorded.
  triangles: Vec<GlowTriangle>,
}

/// A corner before the camera: its blocks to the right, up and ahead, then
/// its red, green and blue. On the screen the first three are the pixels
/// across and down and 1 over the depth, and the light is divided by the
/// depth.
type Corner = [f64; 6];

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GlowBatch {
  /// An empty batch.
  pub(crate) fn new() -> GlowBatch {
    GlowBatch::default()
  }

  /// Empties the batch for the next frame and keeps its capacity.
  pub(crate) fn clear(&mut self) {
    self.triangles.clear();
  }

  /// Whether nothing is recorded.
  pub(crate) fn is_empty(&self) -> bool {
    self.triangles.is_empty()
  }

  /// The recorded triangles, in recording order.
  #[cfg(test)]
  pub(crate) fn triangles(&self) -> &[GlowTriangle] {
    &self.triangles
  }

  /// Records a triangle with world-space `corners` and the light `light` at
  /// each of them, red, green and blue, 1 for a full channel.
  pub(crate) fn push(&mut self, corners: [Vec3; 3], light: [[f32; 3]; 3]) {
    self.triangles.push(GlowTriangle { corners, light });
  }

  /// The vertices of the triangles for the GPU, in the layout of the flat
  /// ones: the place from `eye`, moved there in double precision, and the
  /// light that is left there of the fog `fog` at a render distance of
  /// `blocks` blocks.
  pub(crate) fn bytes(&self, eye: Vec3, fog: &Fog, blocks: f64) -> Vec<u8> {
    let mut out = Vec::new();
    for (from, light) in self.seen(eye, (fog, blocks)) {
      for (place, light) in from.into_iter().zip(light) {
        let place = [place.x as f32, place.y as f32, place.z as f32];
        push_floats(&mut out, &place);
        push_floats(&mut out, &light);
      }
    }
    out
  }

  /// Adds the triangles to `fb` as `cam` sees them, each pixel only where
  /// nothing stands before it: the way without a GPU. `fog` is the fog with
  /// the render distance in blocks, as for `bytes`.
  ///
  /// A triangle that reaches behind the eye is cut at the near plane, as the
  /// GPU cuts it. The depth is not changed.
  ///
  /// # Panics
  ///
  /// When `fb` has no rows.
  pub(crate) fn fill(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    fog: (&Fog, f64),
  ) {
    if self.is_empty() {
      return;
    }
    let (forward, right, up) = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let size = (f64::from(fb.width), f64::from(fb.height));
    let near = f64::from(cam.near);
    for (from, light) in self.seen(cam.eye, fog) {
      let corners: [Corner; 3] = std::array::from_fn(|k| {
        let place = from[k];
        let [red, green, blue] = light[k].map(f64::from);
        let (x, y) = (place.dot(right), place.dot(up));
        [x, y, place.dot(forward), red, green, blue]
      });
      let (cut, count) = cut_near(&corners, near);
      let shown = cut.map(|corner| on_screen(corner, tangents, size));
      for k in 2..count {
        add_triangle(fb, [shown[0], shown[k - 1], shown[k]]);
      }
    }
  }

  /// The corners of each triangle from `eye` on, with the light that the fog
  /// leaves of them. Those of which nothing is left to see are not among
  /// them.
  fn seen<'a>(
    &'a self,
    eye: Vec3,
    fog: (&'a Fog, f64),
  ) -> impl Iterator<Item = ([Vec3; 3], [[f32; 3]; 3])> + 'a {
    self.triangles.iter().filter_map(move |triangle| {
      let from = triangle.corners.map(|corner| corner - eye);
      let mut light = triangle.light;
      for (light, place) in light.iter_mut().zip(from) {
        let left = light_left(place, fog);
        *light = light.map(|channel| channel * left);
      }
      let shows = light.iter().flatten().any(|&one| one > NOTHING);
      shows.then_some((from, light))
    })
  }
}

/// How much the fog `fog.0`, at a render distance of `fog.1` blocks, leaves
/// of a light that lies at `offset` from the eye, from 0 to 1: as much as it
/// leaves of the land at two thirds of that way.
pub(crate) fn light_left(offset: Vec3, fog: (&Fog, f64)) -> f32 {
  1.0 - fog.0.amount(offset * FOG_SHARE, fog.1)
}

/// Cuts a triangle at the plane `near` blocks before the eye. Gives the
/// corners that are left and how many of them there are: 0, 3 or 4.
fn cut_near(
  corners: &[Corner; 3],
  near: f64,
) -> ([Corner; MAX_CORNERS], usize) {
  let mut out = [corners[0]; MAX_CORNERS];
  let mut count = 0;
  for (k, now) in corners.iter().enumerate() {
    let last = &corners[(k + 2) % 3];
    if (now[2] >= near) != (last[2] >= near) {
      let share = (near - last[2]) / (now[2] - last[2]);
      out[count] =
        std::array::from_fn(|i| last[i] + (now[i] - last[i]) * share);
      // To the bit, so that no corner is divided by less than `near`.
      out[count][2] = near;
      count += 1;
    }
    if now[2] >= near {
      out[count] = *now;
      count += 1;
    }
  }
  (out, count)
}

/// The place of `corner` on a screen of `size` pixels (see `Corner`), for a
/// camera with these tangents of half its field of view.
fn on_screen(
  corner: Corner,
  tangents: (f64, f64),
  size: (f64, f64),
) -> Corner {
  let [x, y, ahead, red, green, blue] = corner;
  let depth = 1.0 / ahead;
  let across = (1.0 + x * depth / tangents.0) * 0.5 * size.0;
  let down = (1.0 - y * depth / tangents.1) * 0.5 * size.1;
  [across, down, depth, red * depth, green * depth, blue * depth]
}

/// Adds the light of one triangle on the screen to `fb`, wherever it is
/// nearer than what is there.
///
/// A pixel whose middle lies on the edge between two triangles belongs to
/// one of them, by the rule that the GPU has: the one for which it is a left
/// or an upper edge. Or a round light, which is a fan of triangles, would
/// have a bright pixel in its middle.
fn add_triangle(fb: &mut Framebuffer, corners: [Corner; 3]) {
  let [a, mut b, mut c] = corners;
  let area = side(&a, &b, (c[0], c[1]));
  if area == 0.0 || !area.is_finite() {
    return;
  }
  if area < 0.0 {
    std::mem::swap(&mut b, &mut c);
  }
  let area = area.abs();
  let (last_x, last_y) =
    (f64::from(fb.width) - 1.0, f64::from(fb.height) - 1.0);
  let low_x = a[0].min(b[0]).min(c[0]).floor().max(0.0);
  let high_x = a[0].max(b[0]).max(c[0]).ceil().min(last_x);
  let low_y = a[1].min(b[1]).min(c[1]).floor().max(0.0);
  let high_y = a[1].max(b[1]).max(c[1]).ceil().min(last_y);
  if high_x < low_x || high_y < low_y {
    return;
  }
  let stride = fb.width as usize;
  for row in low_y as usize..=high_y as usize {
    for column in low_x as usize..=high_x as usize {
      let at = (column as f64 + 0.5, row as f64 + 0.5);
      let shares = [side(&b, &c, at), side(&c, &a, at), side(&a, &b, at)];
      let inside = covers(shares[0], &b, &c)
        && covers(shares[1], &c, &a)
        && covers(shares[2], &a, &b);
      if !inside {
        continue;
      }
      let mix = |k: usize| {
        (shares[0] * a[k] + shares[1] * b[k] + shares[2] * c[k]) / area
      };
      let depth = mix(2);
      let index = row * stride + column;
      if depth <= f64::from(fb.depth[index]) {
        continue;
      }
      let light = [mix(3), mix(4), mix(5)].map(|part| part / depth);
      fb.color[index] = added(fb.color[index], light);
    }
  }
}

/// Twice the area of the triangle of `a`, `b` and the point `at`, above 0
/// when `at` lies on the inner side of the edge from `a` to `b`. The edge
/// from `b` to `a` gives the same number to the bit, below 0.
fn side(a: &Corner, b: &Corner, at: (f64, f64)) -> f64 {
  if (a[0], a[1]) > (b[0], b[1]) {
    return -side(b, a, at);
  }
  (b[0] - a[0]) * (at.1 - a[1]) - (b[1] - a[1]) * (at.0 - a[0])
}

/// Whether a point for which `side` gives `share` belongs to the triangle on
/// the inner side of the edge from `a` to `b` (`add_triangle`).
fn covers(share: f64, a: &Corner, b: &Corner) -> bool {
  let (across, down) = (b[0] - a[0], b[1] - a[1]);
  let owns = down < 0.0 || (down == 0.0 && across > 0.0);
  share > 0.0 || (share == 0.0 && owns)
}

/// The colour `under` (0x00RRGGBB) with `light` added to it, 1 for a full
/// channel. No channel goes over.
fn added(under: u32, light: [f64; 3]) -> u32 {
  let part = |shift: u32, light: f64| {
    let more = (light.clamp(0.0, 1.0) * BYTE_MAX).round() as u32;
    (((under >> shift) & 0xFF) + more).min(0xFF) << shift
  };
  let [red, green, blue] = light;
  part(16, red) | part(8, green) | part(0, blue)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::{Biome, Content};
  use haiku_core::{Rgb, Rng};
  use haiku_world::World;

  /// The side of the frames of these tests in pixels: odd, so that there is
  /// a pixel in the middle.
  const SIDE: u32 = 33;

  /// The index of the pixel in the middle.
  const MIDDLE: usize = 16 * 33 + 16;

  /// The fog of the open End, which begins at 0.9 of the render distance.
  fn open_fog() -> Fog {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let biome = content.biome(Biome::Plains);
    Fog::for_view(&world, Vec3::ZERO, biome, Rgb::from_hex(0x0C_0614))
  }

  /// A camera at the origin that looks along +z.
  fn camera() -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 90.0,
      near: 0.05,
      far: 512.0,
    }
  }

  /// The four triangles of the square from -`half` to `half` at `ahead`
  /// blocks, round its middle, in the light `light`.
  fn square(batch: &mut GlowBatch, ahead: f64, half: f64, light: [f32; 3]) {
    let round = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let corner = |k: usize| {
      let (x, y) = round[k % 4];
      Vec3::new(x * half, y * half, ahead)
    };
    for k in 0..4 {
      let middle = Vec3::new(0.0, 0.0, ahead);
      batch.push([middle, corner(k), corner(k + 1)], [light; 3]);
    }
  }

  /// The frame that `batch` leaves over a grey one of 0x20 with a wall
  /// `wall` blocks before the eye, at a render distance of `blocks`.
  fn frame(batch: &GlowBatch, wall: f32, blocks: f64) -> Framebuffer {
    let mut fb = Framebuffer::new(SIDE, SIDE);
    fb.clear(Rgb::from_hex(0x20_2020));
    fb.depth.fill(1.0 / wall);
    batch.fill(&mut fb, &camera(), (&open_fog(), blocks));
    fb
  }

  #[test]
  fn r646_light_is_added_once_and_hides_nothing() {
    let mut batch = GlowBatch::new();
    square(&mut batch, 4.0, 8.0, [0.4, 0.2, 1.0]);
    let fb = frame(&batch, 10.0, 192.0);
    // It fills the frame. The four triangles meet in the middle pixel and
    // along both diagonals, and none of these is added to twice.
    let want = 0x00_86_53_FF;
    assert!(fb.color.iter().all(|&px| px == want), "{:06x}", fb.color[0]);
    assert!(fb.depth.iter().all(|&depth| depth == 0.1), "no depth");
  }

  #[test]
  fn r646_a_light_hides_behind_a_block_and_not_before_it() {
    let mut batch = GlowBatch::new();
    square(&mut batch, 4.0, 1.0, [1.0, 1.0, 1.0]);
    let lit = |wall: f32| {
      let fb = frame(&batch, wall, 192.0);
      fb.color.iter().filter(|&&px| px != 0x20_2020).count()
    };
    assert_eq!(lit(3.9), 0, "the wall stands before it");
    // A quarter of the 16.5 pixels to each side.
    assert_eq!(lit(4.1), 9 * 9);
  }

  #[test]
  fn r646_a_soft_edge_is_a_corner_without_light() {
    let mut batch = GlowBatch::new();
    let at = |x: f64, y: f64| Vec3::new(x, y, 4.0);
    let light = [[0.8, 0.0, 0.0], [0.0; 3], [0.0; 3]];
    batch.push([at(0.0, 0.0), at(4.0, -4.0), at(4.0, 4.0)], light);
    let fb = frame(&batch, 10.0, 192.0);
    // +x is on the left. The light sinks in even steps from the middle.
    let red: Vec<u32> = (0..16)
      .map(|step| (fb.color[MIDDLE - step] >> 16) - 0x20)
      .collect();
    let mut steps = red[1..].windows(2).map(|two| two[0] - two[1]);
    assert!(steps.all(|step| (11..=14).contains(&step)), "{red:?}");
    assert!(red[1] > 180 && red[15] < 25, "{red:?}");
    let right = fb.color[MIDDLE + 5];
    assert_eq!(right, 0x20_2020, "nothing lies on the other side");
  }

  #[test]
  fn r646_a_light_that_reaches_behind_the_eye_is_cut_and_not_lost() {
    // A band under the eye from 6 blocks behind it to 6 before it.
    let mut batch = GlowBatch::new();
    let at = |x: f64, z: f64| Vec3::new(x, -1.0, z);
    let light = [[0.4; 3]; 3];
    batch.push([at(-9.0, -6.0), at(9.0, -6.0), at(9.0, 6.0)], light);
    batch.push([at(-9.0, -6.0), at(9.0, 6.0), at(-9.0, 6.0)], light);
    let fb = frame(&batch, 100.0, 192.0);
    let row = |y: usize| fb.color[y * SIDE as usize + 16];
    // Its far edge is 9.5 degrees down: 2.75 pixels under the middle.
    assert_eq!((row(15), row(18)), (0x20_2020, 0x20_2020));
    for y in 19..SIDE as usize {
      assert_eq!(row(y), 0x86_8686, "row {y}");
    }
  }

  #[test]
  fn r646_a_light_outlasts_the_land_by_half() {
    let fog = open_fog();
    let blocks = 100.0;
    let at = |away: f64| Vec3::new(0.0, 0.0, away);
    for away in [10.0, 89.0, 95.0, 100.0] {
      let land = 1.0 - fog.amount(at(away), blocks);
      let light = light_left(at(away * 1.5), (&fog, blocks));
      assert!((land - light).abs() < 1e-6, "{away}: {land} and {light}");
    }
    assert_eq!(light_left(at(134.9), (&fog, blocks)), 1.0);
    // What the fog has taken gives no vertex, nor does a black one.
    let mut batch = GlowBatch::new();
    square(&mut batch, 151.0, 1.0, [1.0; 3]);
    square(&mut batch, 5.0, 1.0, [0.0; 3]);
    assert!(batch.bytes(Vec3::ZERO, &fog, blocks).is_empty());
    square(&mut batch, 142.5, 1.0, [1.0; 3]);
    let bytes = batch.bytes(Vec3::ZERO, &fog, blocks);
    assert_eq!(bytes.len(), 4 * 3 * 24);
    let (words, _) = bytes.as_chunks::<4>();
    let first: Vec<f32> =
      words[..6].iter().map(|word| f32::from_le_bytes(*word)).collect();
    assert_eq!(first[..3], [0.0, 0.0, 142.5]);
    assert!((first[3] - 0.5).abs() < 1e-4, "{first:?}");
    assert_eq!((first[3], first[3]), (first[4], first[5]));
  }
}
