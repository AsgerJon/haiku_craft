//! The dragon without a GPU: the triangles of her mesh with one colour each
//! (docs/dragon_design.md, 23.4 and 24.1; R649, R700).
//!
//! It is the same mesh, bent by the same joints as in `shaders/dragon.wgsl`,
//! and the same colours and lights. What the shader works out for each pixel
//! is left out: scales, seams, veins, stars, and all that shines through
//! her. Of phase two there are the rim of light and the heart in the open
//! breast. So the two ways do not show the same picture of her.
//!
//! Every length here is in blocks of the model, as in the shader: she is
//! `DragonFrame::GROWN` times as large as that.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use haiku_core::{Rgb, Vec3};
use haiku_mobs::{DragonFrame, DragonPose};

use crate::dragon_body_mesh::ROUND;
use crate::dragon_kind::DragonKind;
use crate::dragon_look::DragonLook;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{bell, soft, unit};
use crate::dragon_part::DragonPart;
use crate::dragon_spine::HEART_LONG;
use crate::flat_batch::FlatBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// What follows has the same figures as `shaders/dragon.wgsl`, where each is
// told. All of them are our own (APPROX, R649).

/// The way to the one soft light.
const KEY: Vec3 = Vec3::new(0.35, 0.75, 0.55);

/// The light from the sky, from the stone below, and of `KEY`.
const LIGHTS: [Vec3; 3] = [
  Vec3::new(0.310, 0.291, 0.446),
  Vec3::new(0.344, 0.328, 0.232),
  Vec3::new(0.931, 0.884, 0.817),
];

/// The light at the edge of what one sees of her.
const EDGE: Vec3 = Vec3::new(0.62, 0.58, 1.00);

/// What the light that comes through a wing leaves of its colour.
const THROUGH: Vec3 = Vec3::new(1.045, 0.5225, 0.3025);

/// The four colours of her rim in phase two, of which the last is the first.
const OIL: [Vec3; 4] = [TEAL, BLUE, VIOLET, TEAL];

/// See `OIL`.
const TEAL: Vec3 = Vec3::new(0.10, 0.95, 0.80);

/// See `OIL`.
const BLUE: Vec3 = Vec3::new(0.22, 0.45, 1.00);

/// See `OIL`.
const VIOLET: Vec3 = Vec3::new(0.62, 0.30, 1.00);

/// The colour of heart and throat.
const ROSE: Vec3 = Vec3::new(1.00, 0.16, 0.72);

/// The middle of the heart.
const CORE: Vec3 = Vec3::new(1.00, 0.62, 0.92);

/// The light out of her wounds.
const WOUND: Vec3 = Vec3::new(1.00, 0.42, 0.85);

/// Her skin in phase two, before any light is on it.
const NIGHT: Vec3 = Vec3::new(0.012, 0.010, 0.035);

/// The flesh within the breast.
const WITHIN: Vec3 = Vec3::new(0.20, 0.03, 0.05);

/// White.
const WHITE: Vec3 = Vec3::new(1.0, 1.0, 1.0);

/// How white she is at the most before her end.
const WHITEST: f64 = 0.9;

/// The farthest point of her from her heart by the way through her, and the
/// blocks over which the night comes over a place.
const NIGHT_RUNS: (f64, f64) = (19.0, 3.0);

/// Where the breast parts along the body, and half of the width and of the
/// length of what stands open.
const BREAST: (f64, f64, f64) = (HEART_LONG - 0.42, 1.02, 1.25);

/// The blocks from her middle to her skin at the breast.
const GIRTH: f64 = 1.15;

/// How bright the skin of a wing is in phase two, where the GPU has curtains
/// of light, against the rim of the rest of her.
const WEB_NIGHT: f64 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The middle of one triangle of her: what the shader knows of a pixel.
#[derive(Clone, Copy, Debug)]
struct Middle {
  /// What it belongs to.
  kind: DragonKind,
  /// Its colour.
  rgb: Vec3,
  /// `DragonPoint::extra`.
  extra: f64,
  /// The measures of its skin.
  uv: (f64, f64),
  /// How far it is from her heart: by the way through her, and straight.
  far: (f64, f64),
  /// Out of the skin toward the eye, and to the eye, both 1 long.
  normal: Vec3,
  /// See `normal`.
  view: Vec3,
  /// Whether one sees the skin from within her.
  inside: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the dragon in the pose `pose` as an eye at `eye` sees her, by the
/// triangles of `mesh`, in the light `lit` of the frame. Is her heart
/// farther than `near` blocks away, she is drawn nearer and smaller, so that
/// the fog never takes her.
///
/// # Panics
///
/// When the pose looks nowhere (`DragonFrame::of`).
pub(crate) fn push_dragon(
  batch: &mut FlatBatch,
  mesh: &DragonMesh,
  lit: Rgb,
  pose: &DragonPose,
  eye: Vec3,
  near: f64,
) {
  let look = DragonLook::of(pose, eye, lit, 0.0, near);
  let points = mesh.points();
  let places: Vec<(Vec3, Vec3)> =
    points.iter().map(|point| look.place(point)).collect();
  for corners in mesh.triangles(DragonPart::Solid) {
    let corners = corners.map(|corner| corner as usize);
    let [a, b, c] = corners.map(|corner| &points[corner]);
    let third = 1.0 / 3.0;
    let mean = |of: fn(&(Vec3, Vec3)) -> Vec3| {
      let [a, b, c] = corners.map(|corner| of(&places[corner]));
      (a + b + c) * third
    };
    let at = mean(|place| place.0);
    let normal = unit(mean(|place| place.1));
    let view = unit(eye - at);
    let inside = normal.dot(view) < 0.0;
    let middle = Middle {
      kind: a.kind,
      rgb: (a.rgb + b.rgb + c.rgb) * third,
      extra: (a.extra + b.extra + c.extra) * third,
      uv: (
        (a.uv.0 + b.uv.0 + c.uv.0) * third,
        (a.uv.1 + b.uv.1 + c.uv.1) * third,
      ),
      far: (
        (a.far + b.far + c.far) * third,
        (at - look.heart).length() / DragonFrame::GROWN,
      ),
      normal: if inside { -normal } else { normal },
      view,
      inside,
    };
    if is_hidden(&middle, &look) {
      continue;
    }
    let shown = corners.map(|corner| look.drawn(places[corner].0));
    batch.push_triangle(shown, colour_of(&middle, &look));
  }
}

/// Whether nothing is seen of a triangle: it is cut away in the open breast,
/// or lies within a skin that is shut.
fn is_hidden(middle: &Middle, look: &DragonLook) -> bool {
  let shut = look.doors <= 0.0;
  match middle.kind {
    DragonKind::Heart | DragonKind::Wall => shut,
    DragonKind::Skin => middle.inside,
    DragonKind::Body if shut => middle.inside,
    DragonKind::Body => {
      let (breast, wide, long) = BREAST;
      let aside = (PI - middle.uv.1.abs() / ROUND) * GIRTH;
      let along = middle.uv.0 - breast;
      (aside / wide).hypot(along / long) < look.doors
    }
    _ => false,
  }
}

/// The colour that a triangle shows.
fn colour_of(middle: &Middle, look: &DragonLook) -> Rgb {
  let facing = middle.normal.dot(middle.view).clamp(0.0, 1.0);
  let colour = match middle.kind {
    DragonKind::Heart => {
      let core = ROSE.lerp(CORE, facing.powi(5));
      let bright = (0.42 + 0.62 * facing) * (0.16 + 1.3 * look.shine);
      shown(core * bright)
    }
    DragonKind::Wall => {
      let warm = (0.05 + 0.42 * look.shine) * 0.75;
      middle.rgb * (0.35 + 0.65 * facing) + ROSE * warm
    }
    _ => {
      let (farthest, front) = NIGHT_RUNS;
      let reach = look.anger * (farthest + front);
      let night = ((reach - middle.far.0) / front).clamp(0.0, 1.0);
      let day = animal(middle, look);
      let [red, green, blue] = look.light;
      let day = Vec3::new(day.x * red, day.y * green, day.z * blue);
      day.lerp(shown(at_night(middle, look)), soft(0.0, 1.0, night))
    }
  };
  let bright = Vec3::new(
    colour.x.clamp(0.0, 1.0),
    colour.y.clamp(0.0, 1.0),
    colour.z.clamp(0.0, 1.0),
  );
  let white = bright.lerp(WHITE, WHITEST * look.white);
  let byte = |channel: f64| (channel * 255.0).round() as u8;
  Rgb {
    r: byte(white.x),
    g: byte(white.y),
    b: byte(white.z),
  }
}

/// How much of a light is shown (`shown` in the shader).
fn shown(light: Vec3) -> Vec3 {
  let part = |channel: f64| 1.0 - (-1.25 * channel).exp();
  Vec3::new(part(light.x), part(light.y), part(light.z))
}

/// `colour` in the light of the sky, of the stone and of the one soft light
/// (`lit` in the shader).
fn in_light(middle: &Middle, colour: Vec3, shine: f64) -> Vec3 {
  let (normal, view) = (middle.normal, middle.view);
  let (up, key) = (normal.y, unit(KEY));
  let [sky, stone, sun] = LIGHTS;
  let light = sky * soft(-1.0, 1.0, up)
    + stone * soft(-1.0, 1.0, -up)
    + sun * (normal.dot(key) * 0.8 + 0.2).max(0.0);
  let gleam = normal.dot(unit(key + view)).max(0.0).powi(26) * shine;
  let rim = (1.0 - normal.dot(view).clamp(0.0, 1.0)).powi(3);
  Vec3::new(colour.x * light.x, colour.y * light.y, colour.z * light.z)
    + WHITE * gleam
    + EDGE * (rim * 0.13 * soft(-0.4, 0.8, up))
}

/// The colour of phase one (`animal` in the shader).
fn animal(middle: &Middle, look: &DragonLook) -> Vec3 {
  let throat = 1.0 - soft(0.02, 0.62, middle.extra);
  match middle.kind {
    DragonKind::Eye => {
      let (x, y) = middle.uv;
      let slit = x.abs() < 0.16 && y.abs() < 0.5;
      let dark = slit || x.hypot(y) > 0.62;
      if dark {
        NIGHT
      } else {
        middle.rgb
      }
    }
    DragonKind::Mouth => {
      in_light(middle, middle.rgb, 0.10) * 0.55
        + ROSE * (throat * look.glow * 0.95)
    }
    DragonKind::Web => {
      let facing = 0.4 + 0.6 * middle.normal.dot(middle.view).abs();
      let base = middle.rgb * facing;
      let through = Vec3::new(
        base.x * THROUGH.x,
        base.y * THROUGH.y,
        base.z * THROUGH.z,
      );
      in_light(middle, middle.rgb, 0.05) * 0.75
        + through * 0.55
        + WOUND * (look.glow * 0.40)
    }
    DragonKind::Body if middle.inside => {
      let warm = bell(middle.far.1, 0.0, 1.3) * 0.60 * look.shine;
      WITHIN * 0.7 + ROSE * warm
    }
    _ => {
      // At the cry light breaks out of the seams between her scales.
      in_light(middle, middle.rgb, 0.10) + WOUND * (look.glow * 0.18)
    }
  }
}

/// The light of phase two, of which there is only the rim (`glass` in the
/// shader).
fn at_night(middle: &Middle, look: &DragonLook) -> Vec3 {
  let edge = 1.0 - middle.normal.dot(middle.view).clamp(0.0, 1.0);
  let hue = edge * 0.75 + middle.far.0 * 0.035;
  let at = hue.fract() * 3.0;
  let step = (at as usize).min(2);
  let oil = OIL[step].lerp(OIL[step + 1], at - step as f64);
  let throat = 1.0 - soft(0.02, 0.62, middle.extra);
  match middle.kind {
    DragonKind::Eye => WHITE * 2.2,
    DragonKind::Mouth => ROSE * (throat * 0.95 + 0.05),
    DragonKind::Web => oil * WEB_NIGHT + WOUND * (look.glow * 0.3),
    _ => {
      let near = bell(middle.far.1, 0.0, 2.4);
      NIGHT
        + oil * (0.95 * edge.powf(2.4) + 0.07)
        + ROSE * (near * 0.35)
        + WOUND * (look.glow * 0.18)
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dragon_joints::GAZE;
  use crate::dragon_look::nearer_by;
  use crate::flat_triangle::FlatTriangle;
  use haiku_core::Turn;
  use haiku_mobs::DragonFace;

  /// What the light of the End leaves of white.
  const LIT: Rgb = Rgb::from_hex(0x40_40_40);

  /// A distance within which she is always drawn where she is.
  const NEVER: f64 = 1e9;

  /// She in `pose` as an eye at `eye` sees her: corners and colours.
  fn drawn(pose: &DragonPose, eye: Vec3, near: f64) -> FlatBatch {
    let mut batch = FlatBatch::new();
    push_dragon(&mut batch, &DragonMesh::new(), LIT, pose, eye, near);
    batch
  }

  /// Whether the way from `from` to `to` meets a triangle of `batch`.
  fn is_hidden_by(batch: &FlatBatch, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    batch.triangles().iter().any(|triangle| {
      let [a, b, c] = triangle.corners;
      let (p, q, at) = (b - a, c - a, from - a);
      let across = way.cross(q);
      let turn = p.dot(across);
      if turn.abs() < 1e-12 {
        return false;
      }
      let u = at.dot(across) / turn;
      let over = at.cross(p);
      let v = way.dot(over) / turn;
      let share = q.dot(over) / turn;
      u >= 0.0 && v >= 0.0 && u + v <= 1.0 && share > 0.0 && share < 1.0
    })
  }

  #[test]
  fn r649_the_open_heart_is_seen_from_before_her() {
    let mut seen = 0;
    let mut pose = DragonPose::DIVE;
    pose.shine = 1.0;
    for (aside, far) in [(0.07, 12.5), (-3.7, 30.0), (3.7, 100.0)] {
      let eye = Vec3::new(aside, -0.95, far);
      let batch = drawn(&pose, eye, NEVER);
      for x in [-0.4, -0.2, 0.0, 0.2, 0.4] {
        for y in [-0.5, -0.2, 0.1, 0.4] {
          // A place right before the front of the heart.
          let goal = Vec3::new(x, y, 0.56) * DragonFrame::GROWN;
          seen += usize::from(!is_hidden_by(&batch, eye, goal));
        }
      }
    }
    assert!(seen >= 54, "{seen} of 60 places are seen");
    // Shut, nothing of it is seen.
    let eye = Vec3::new(0.07, -0.95, 40.0);
    let shut = drawn(&DragonPose::GLIDE, eye, NEVER);
    assert!(is_hidden_by(&shut, eye, Vec3::new(0.0, 0.0, 1.4)));
  }

  #[test]
  fn r649_he_sees_the_eye_that_looks_at_him_as_she_smiles() {
    // As `dragon pose smile` has it, her heart at the origin.
    let bend = |aside: f64, down: f64| Turn {
      yaw: aside.to_radians(),
      ..Turn::nod(down.to_radians())
    };
    let pose = DragonPose {
      neck: [
        bend(14.0, 14.0),
        bend(12.0, 2.0),
        bend(-6.0, -4.0),
        bend(-20.0, -9.0),
        bend(-26.0, -5.0),
      ],
      head: bend(-26.0, 5.0),
      face: DragonFace {
        jaw: 0.03,
        corners: 1.0,
        lids: 1.0,
        bow: 0.0,
        tilt: 1.0,
      },
      ..DragonPose::LIE
    };
    let tip = DragonFrame::of(&DragonPose::LIE).snout();
    let up = 1.62 - DragonFrame::RESTS;
    let eye = Vec3::new(0.0, up, tip.z + 2.6);
    let batch = drawn(&pose, eye, NEVER);
    let skull = DragonFrame::of(&pose).skull;
    // The front of the ball of an eye, 0.21 blocks of the model before its
    // middle.
    let front = |side: f64| {
      let out = GAZE.normalized() * (0.212 / DragonFrame::DRAWN);
      let at = DragonFrame::EYE + out;
      skull.at(Vec3::new(at.x * side, at.y, at.z))
    };
    assert!(!is_hidden_by(&batch, eye, front(1.0)), "her left eye");
    assert!(is_hidden_by(&batch, eye, front(-1.0)), "not the right one");
    // Nothing of her is within 3 blocks of his eye.
    let corners = batch.triangles().iter().flat_map(|t| t.corners);
    let nearest =
      corners.map(|at| (at - eye).length()).fold(f64::MAX, f64::min);
    assert!((3.0..4.5).contains(&nearest), "{nearest}");
  }

  #[test]
  fn r649_without_a_gpu_she_is_drawn_in_every_phase() {
    // From below he sees belly and wings.
    let eye = Vec3::new(9.0, -9.0, 14.0) * DragonFrame::GROWN;
    let calm = drawn(&DragonPose::GLIDE, eye, NEVER);
    let count = calm.triangles().len();
    assert!((8_000..30_088).contains(&count), "{count} triangles");
    let mean = |batch: &FlatBatch| {
      let sum = |of: fn(Rgb) -> u8| -> f64 {
        let all = batch.triangles().iter();
        all.map(|t| f64::from(of(t.colour))).sum()
      };
      let count = batch.triangles().len() as f64;
      [sum(|c| c.r) / count, sum(|c| c.b) / count]
    };
    let [red, blue] = mean(&calm);
    assert!(red > blue, "an animal is warm: {red} and {blue}");
    let mut pose = DragonPose::GLIDE;
    pose.anger = 1.0;
    let [red, blue] = mean(&drawn(&pose, eye, NEVER));
    assert!(blue > red + 10.0, "the night is cold: {red} and {blue}");
    pose.white = 1.0;
    let white = drawn(&pose, eye, NEVER);
    let pale = |t: &FlatTriangle| t.colour.r.min(t.colour.g) > 220;
    assert!(white.triangles().iter().all(pale), "she is white");
  }

  #[test]
  fn r649_far_away_she_is_drawn_nearer_and_looks_the_same() {
    let mut pose = DragonPose::GLIDE;
    pose.heart = Vec3::new(180.0, 60.0, -240.0);
    let eye = Vec3::new(0.0, 1.62, 0.0);
    let by = nearer_by((pose.heart - eye).length(), 163.2);
    let (there, here) = (drawn(&pose, eye, NEVER), drawn(&pose, eye, 163.2));
    assert_eq!(there.triangles().len(), here.triangles().len());
    for (a, b) in there.triangles().iter().zip(here.triangles()) {
      assert_eq!(a.colour, b.colour);
      for (a, b) in a.corners.into_iter().zip(b.corners) {
        let off = (a - eye) * by - (b - eye);
        assert!(off.length() < 1e-9, "{a:?} {b:?}");
        assert!((b - eye).length() < 192.0, "{b:?} lies in the fog");
      }
    }
  }
}
