//! The wings on the back of the player, and the body that lies flat in the
//! air or in water (the elytra spec, "Item"; Spec 9.1.2; R558).
//!
//! The picture of the wings holds one wing, seen from behind, with its
//! root at the top beside the spine. It is drawn once as it is and once
//! mirrored.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, Rgb, Vec3};

use crate::pack_image::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the wings' sheet, in units of a 16th of a block. A pack's
/// picture is a whole number of times as wide.
pub(crate) const WING_SHEET: u32 = 64;

/// The height of the wings' sheet, in units.
const WING_SHEET_HEIGHT: u32 = 32;

/// The top-left corner of the wing's net in the sheet, in units, read off
/// the picture.
pub(crate) const WING_NET: (u32, u32) = (22, 0);

/// The width, height and depth of a wing, in units, read off the picture.
pub(crate) const WING_SIZE: [u32; 3] = [10, 20, 2];

/// The root of the wings: at the top of the back, in units from the feet.
/// All places and turns here are our own fit (APPROX).
const ROOT: Vec3 = Vec3::new(0.0, 24.0, -2.0);

/// The turn of a folded wing about the axes from back to front and from
/// side to side, in radians: its inner edge hangs straight down, and its
/// tip stands off the legs.
const FOLDED: (f64, f64) = (0.21, 0.26);

/// The same turns of an open wing, which reaches out to the side.
const OPEN: (f64, f64) = (-1.2, 0.08);

/// The height of the point of a standing body that stays in the middle of
/// the low box of a lying one, in blocks.
const CHEST: f64 = 1.0;

/// The height of that middle above the feet point, in blocks: half of the
/// box of 0.6 (L3934).
pub(crate) const LYING_MIDDLE: f64 = 0.3;

/// The pitch that `lie_down` turns onto the back, in degrees: a quarter turn
/// backward from standing.
const UPWARD: f64 = -180.0;

/// How far the top of a sleeper's head lies from the middle of the head half
/// of its bed, in blocks, so that a grown one just fits a bed (APPROX).
const PILLOW: f64 = 0.45;

/// The colour of built-in wings (own art).
const PLAIN_WING: u32 = 0xFF_6C_74_80;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One box of a model, as the entity models hold it: its extent, colour,
/// pivot, and the pitch about that pivot.
type Part = (Aabb, Rgb, Vec3, f64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Turns `v` about the axis from side to side by `a` radians.
fn pitched(v: Vec3, a: f64) -> Vec3 {
  let (s, c) = a.sin_cos();
  Vec3::new(v.x, v.y * c - v.z * s, v.y * s + v.z * c)
}

/// The low and the high corner of the right wing before its turn, in units
/// from the feet.
pub(crate) fn wing_box() -> (Vec3, Vec3) {
  let [w, h, d] = WING_SIZE.map(f64::from);
  let low = ROOT + Vec3::new(-w, -h, -d);
  (low, ROOT)
}

/// The place of the point `p` of `wing_box` on a body, in units, for wings
/// open by `spread` from 0 to 1. The left wing is the mirror image.
pub(crate) fn wing_point(p: Vec3, spread: f64, left: bool) -> Vec3 {
  let mix = |(a, b): (f64, f64)| a + (b - a) * spread;
  let roll = mix((FOLDED.0, OPEN.0));
  let lift = mix((FOLDED.1, OPEN.1));
  let v = p - ROOT;
  let (s, c) = roll.sin_cos();
  let rolled = Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z);
  let mut out = pitched(rolled, lift) + ROOT;
  if left {
    out.x = -out.x;
  }
  out
}

/// Lays the standing body `parts` flat: by `share` from 0 to 1 of the way,
/// with the head toward a look of `pitch` degrees, positive downward. The
/// chest comes to the middle of the low box the body then has.
pub(crate) fn lie_down(parts: &mut [Part], share: f64, pitch: f64) {
  let turn = lying_turn(share, pitch).to_radians();
  let chest = Vec3::new(0.0, CHEST, 0.0);
  let middle = CHEST + (LYING_MIDDLE - CHEST) * share;
  for (aabb, _, pivot, angle) in parts.iter_mut() {
    let to = pitched(*pivot - chest, turn) + Vec3::new(0.0, middle, 0.0);
    *aabb = aabb.offset(to - *pivot);
    *pivot = to;
    *angle += turn;
  }
}

/// The degrees that `lie_down` turns a body forward.
pub(crate) fn lying_turn(share: f64, pitch: f64) -> f64 {
  (90.0 + pitch) * share
}

/// Lays the standing body `parts` of a sleeper, `height` blocks high, on its
/// back with its head away from its look `yaw`, in degrees. Returns the
/// feet point to draw it at, for one that stands at `feet` in the middle of
/// the head half of its bed and looks to the foot half (R574).
pub(crate) fn lie_in_bed(
  parts: &mut [Part],
  feet: Vec3,
  yaw: f32,
  height: f64,
) -> Vec3 {
  lie_down(parts, 1.0, UPWARD);
  let crown = height - CHEST;
  feet + Vec3::from_angles(yaw, 0.0) * (crown - PILLOW)
}

/// The sheet `picture` of a pack with the bottom edge of its wing turned
/// over: the pictures draw that edge with the wing's back at the top, and
/// the boxes of the models read it from the front.
pub(crate) fn fitted(picture: &PackImage) -> PackImage {
  let fine = picture.width() / WING_SHEET;
  let [w, _, d] = WING_SIZE.map(|s| s * fine);
  let (left, top) = (WING_NET.0 * fine + d + w, WING_NET.1 * fine);
  let texels = (0..picture.width() * picture.height())
    .map(|i| {
      let (x, y) = (i % picture.width(), i / picture.width());
      let edge =
        (left..left + w).contains(&x) && (top..top + d).contains(&y);
      let row = if edge { 2 * top + d - 1 - y } else { y };
      picture.texel(x, row)
    })
    .collect();
  PackImage::new(picture.width(), picture.height(), texels)
}

/// The wings drawn without a resource pack: a plain wing that narrows to
/// its tip (own art).
pub(crate) fn plain_wings() -> PackImage {
  let [w, h, d] = WING_SIZE;
  let (u, v) = (WING_NET.0 + 2 * d + w, WING_NET.1 + d);
  let texels = (0..WING_SHEET * WING_SHEET_HEIGHT)
    .map(|i| {
      let (x, y) = (i % WING_SHEET, i / WING_SHEET);
      let inside = (u..u + w).contains(&x) && (v..v + h).contains(&y);
      // The inner edge leaves the spine by a texel for each four rows.
      let shown = inside && (x - u) * 4 >= y - v;
      if shown {
        PLAIN_WING
      } else {
        0
      }
    })
    .collect();
  PackImage::new(WING_SHEET, WING_SHEET_HEIGHT, texels)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r558_folded_wings_hang_behind_the_body() {
    let (low, high) = wing_box();
    for x in [low.x, high.x] {
      let tip = wing_point(Vec3::new(x, low.y, high.z), 0.0, false);
      assert!(tip.y > 0.0 && tip.y < 10.0, "hangs to {tip:?}");
      assert!(tip.z < ROOT.z - 2.0, "lies on the legs at {tip:?}");
    }
  }

  #[test]
  fn r558_open_wings_reach_to_both_sides() {
    let (low, high) = wing_box();
    let tip = Vec3::new(low.x, low.y, high.z);
    let right = wing_point(tip, 1.0, false);
    let left = wing_point(tip, 1.0, true);
    assert!(right.x < -15.0, "reaches to {right:?}");
    assert_eq!(left, Vec3::new(-right.x, right.y, right.z));
  }

  #[test]
  fn r558_a_lying_body_fits_around_its_low_box() {
    // A trunk and a head on it, looking level.
    let part = |low: f64, high: f64| {
      let aabb = Aabb::new(
        Vec3::new(-0.25, low, -0.125),
        Vec3::new(0.25, high, 0.125),
      );
      (aabb, Rgb::from_hex(0), Vec3::ZERO, 0.0)
    };
    let mut parts = [part(0.0, 1.4), part(1.4, 1.8)];
    lie_down(&mut parts, 1.0, 0.0);
    for ((aabb, _, pivot, angle), far) in parts.iter().zip([-1.0, 0.8]) {
      let end = if far < 0.0 { aabb.min.y } else { aabb.max.y };
      let z = 0.5 * (aabb.min.z + aabb.max.z);
      let at = pitched(Vec3::new(0.0, end, z) - *pivot, *angle) + *pivot;
      assert!((at.y - LYING_MIDDLE).abs() < 1e-9, "at height {}", at.y);
      assert!((at.z - far).abs() < 1e-9, "reaches {} forward", at.z);
    }
  }

  #[test]
  fn r574_a_sleeper_fits_its_bed_with_its_head_on_the_head_half() {
    // The bed reaches from half a block behind the feet point to one and a
    // half before it, along the look to the foot half, which is east here.
    let feet = Vec3::new(3.5, 64.5625, 12.5);
    for (height, end) in [(1.95, 1.5), (0.975, 0.525)] {
      let aabb = Aabb::new(
        Vec3::new(-0.25, 0.0, -0.125),
        Vec3::new(0.25, height, 0.125),
      );
      let mut parts = [(aabb, Rgb::from_hex(0), Vec3::ZERO, 0.0)];
      let at = lie_in_bed(&mut parts, feet, -90.0, height);
      assert!((at.z - 12.5).abs() < 1e-6 && at.y == feet.y);
      let (aabb, _, pivot, angle) = parts[0];
      let place = |y: f64| {
        let z = 0.5 * (aabb.min.z + aabb.max.z);
        pitched(Vec3::new(0.0, y, z) - pivot, angle) + pivot
      };
      let (soles, crown) = (place(aabb.min.y), place(aabb.max.y));
      let along = |p: Vec3| at.x - feet.x + p.z;
      assert!((along(crown) + PILLOW).abs() < 1e-6, "{}", along(crown));
      assert!((along(soles) - end).abs() < 1e-6, "{}", along(soles));
      assert!((soles.y - LYING_MIDDLE).abs() < 1e-9);
    }
  }

  #[test]
  fn r558_a_share_of_nothing_leaves_the_body_standing() {
    let aabb = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
    let before = (aabb, Rgb::from_hex(0), Vec3::new(0.0, 0.5, 0.0), 0.3);
    let mut parts = [before];
    lie_down(&mut parts, 0.0, 40.0);
    assert_eq!(parts[0], before);
  }

  #[test]
  fn r558_only_the_bottom_edge_of_a_wing_is_turned_over() {
    let numbered = PackImage::new(64, 32, (0..64 * 32).collect());
    let turned = fitted(&numbered);
    assert_eq!(turned.texel(34, 0), numbered.texel(34, 1));
    assert_eq!(turned.texel(43, 1), numbered.texel(43, 0));
    for (x, y) in [(33, 0), (44, 0), (34, 2), (24, 1), (40, 10)] {
      assert_eq!(turned.texel(x, y), numbered.texel(x, y), "{x}, {y}");
    }
  }

  #[test]
  fn r558_the_plain_wing_is_inside_its_net() {
    let wings = plain_wings();
    let shown = (0..WING_SHEET * WING_SHEET_HEIGHT)
      .filter(|i| wings.texel(i % WING_SHEET, i / WING_SHEET) != 0)
      .count();
    assert!((100..200).contains(&shown), "{shown} texels");
  }
}
