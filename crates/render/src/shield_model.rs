//! The shield as a body of its own: a plate with a grip of four bars behind
//! it, the pose in which the player holds it before his eyes and on his arm,
//! and the way from the one at rest to the one that is raised (L6103;
//! R650).
//!
//! The model is in units of a 16th of a block. Its middle is that of the bar
//! that the hand holds, x goes to the left of one who stands behind the
//! plate, y up, and z through the plate to its front.
//!
//! The sheet has the plate and the grip as two boxes. The sides of the grip
//! show the hole that the hand goes through as a black square, so the grip
//! is not drawn as that box but as the four bars round the hole.
//!
//! APPROX: L6103 names a model that is made by code and gives no measure,
//! place or turn of it. The measures are read off the picture of the pack,
//! and all the places and turns are our own fit.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::display_pose::DisplayPose;
use crate::flat_batch::FlatBatch;
use crate::pack_image::PackImage;
use crate::skin_faces::{push_part_faces, BoxPart, Net};
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the sheet of the shield, in units. A pack's picture is a
/// whole number of times as wide.
pub(crate) const SHIELD_SHEET: u32 = 64;

/// The rows of the sheet that the nets need, with the clear one under the
/// plate that `holds_shield` looks at, in units.
const SHEET_ROWS: u32 = 24;

/// The net of the plate in the sheet, in units, read off the picture.
const PLATE: Net = ((0, 0), [12, 22, 1]);

/// The net of the grip in the sheet, in units, read off the picture.
const GRIP: Net = ((26, 0), [2, 6, 6]);

/// The low corner of the plate in the model.
const PLATE_LOW: Vec3 = Vec3::new(-6.0, -11.0, 5.5);

/// The low corner of the grip in the model: the hand is round its bar on the
/// far side from the plate.
const GRIP_LOW: Vec3 = Vec3::new(-1.0, -3.0, -0.5);

/// The bars of the grip: the upper and the lower one, the one in the hand,
/// and the one on the plate.
const BARS: [BoxPart; 4] = [
  ([0, 5, 0], [2, 1, 6]),
  ([0, 0, 0], [2, 1, 6]),
  ([0, 1, 0], [2, 4, 1]),
  ([0, 1, 5], [2, 4, 1]),
];

/// The turn, in degrees about x, y and z, and the place in blocks of a held
/// shield at rest, in the frame of the hand (`DisplayPose`): low at the edge
/// of the view, leaning outward (APPROX, R650).
const REST: ([f64; 3], Vec3) =
  ([0.0, 158.0, -14.0], Vec3::new(1.02, -0.80, -0.92));

/// The same of a raised one: before the player on the side of its hand, and
/// beside the crosshair (APPROX, R650). Its nearest edge stays a tenth of
/// the way to the side of the narrowest view away from the crosshair.
const RAISED: ([f64; 3], Vec3) =
  ([-4.0, 186.0, -6.0], Vec3::new(0.56, -0.32, -0.66));

/// How far a hit that it stops turns and moves the shield: the upper edge
/// toward the player, and all of it toward him and down (APPROX, R650).
const JOLT: ([f64; 3], Vec3) =
  ([6.0, 0.0, 2.0], Vec3::new(0.01, -0.03, 0.05));

/// The place of the shield on a hanging left arm, in texels of the skin from
/// the shoulder, and its turn about the vertical in degrees: the plate
/// outside the forearm, and no bar level with the end of the arm (APPROX,
/// R650).
const ON_ARM: (Vec3, f64) = (Vec3::new(-1.6, -9.2, 0.0), 90.0);

/// The same of a raised one: the plate before the body (APPROX, R650).
const BEFORE_BODY: (Vec3, f64) = (Vec3::new(-1.6, -6.2, 5.0), -8.0);

/// How far the plate swings out on the way between the two, in texels, so
/// that the hand does not come through it (APPROX, R650).
const SWING_OUT: f64 = 2.0;

/// The pitch of an arm that holds the shield before the body, in radians:
/// ahead and a little down (APPROX, R650).
const ARM_RAISED: f64 = -0.9;

/// How far a hit that the shield stops throws that arm back, in radians
/// (APPROX, R650).
const ARM_JOLT: f64 = 0.14;

/// The brightness of a face of a held item that looks to the side, up, down,
/// and to the front or the back, as of those of an item's picture (L6014).
const FACE_SHADES: [f64; 4] = [0.6, 1.0, 0.5, 0.8];

/// The colours of the built-in shield: its boards, their joints, and its
/// iron (own art, R650).
const PLAIN: [u32; 3] = [0xFF_8A_66_3A, 0xFF_6B_4D_2A, 0xFF_84_88_92];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the shield. The picture of `SkinKey::Shield` has `fine` texels to
/// a unit, `to_world` places a point of the model, and `light` maps the
/// normal of a face in the world to its brightness. Returns the number of
/// triangles that the faces are on the GPU.
///
/// The plate of a shield with arms is their picture on the page of the
/// composed ones: `arms` has the texels to a unit of it and its place there
/// (R652). The grip stays that of the plain shield.
pub(crate) fn push_shield(
  batch: &mut FlatBatch,
  fine: u32,
  arms: Option<(u32, (u32, u32))>,
  to_world: impl Fn(Vec3) -> Vec3,
  light: impl Fn(Vec3) -> f32,
) -> u32 {
  let skin = (SkinKey::Shield, fine);
  let shown = arms.map_or(skin, |(fine, _)| (SkinKey::Arms, fine));
  let plate = (PLATE_LOW, ([0; 3], PLATE.1));
  let mark = batch.mark();
  let mut count =
    push_part_faces(batch, shown, PLATE, plate, &to_world, &light);
  if let Some((_, origin)) = arms {
    batch.move_texels_since(mark, origin);
  }
  for bar in BARS {
    let part = (GRIP_LOW, bar);
    count += push_part_faces(batch, skin, GRIP, part, &to_world, &light);
  }
  count
}

/// The turn and the place of a held shield in the frame of its hand, for one
/// that is raised by `share` and thrown back by `jolt`, each from 0 to 1. It
/// moves evenly from the rest to the raised place.
pub(crate) fn held_pose(share: f64, jolt: f64) -> DisplayPose {
  let mut rotation = [0.0; 3];
  for (axis, angle) in rotation.iter_mut().enumerate() {
    let way = RAISED.0[axis] - REST.0[axis];
    *angle = REST.0[axis] + way * share + JOLT.0[axis] * jolt;
  }
  DisplayPose {
    rotation,
    translation: REST.1 + (RAISED.1 - REST.1) * share + JOLT.1 * jolt,
    scale: 1.0 / 16.0,
  }
}

/// The brightness of a face of a held shield with the unit normal `n` in the
/// frame of the hand. It is that of the faces of a held item, so that the
/// shield does not change its light as the player turns.
pub(crate) fn held_light(n: Vec3) -> f32 {
  let [side, top, bottom, front] = FACE_SHADES;
  let upright = if n.y > 0.0 { top } else { bottom };
  (n.x * n.x * side + n.y * n.y * upright + n.z * n.z * front) as f32
}

/// The pitch that an arm with the pitch `swing` of the walk has when its
/// shield is raised by `share` and thrown back by `jolt`.
pub(crate) fn arm_pitch(swing: f64, share: f64, jolt: f64) -> f64 {
  swing * (1.0 - share) + ARM_RAISED * share + ARM_JOLT * jolt
}

/// The place of the point `p` of the shield on an arm, in texels of the skin
/// from the shoulder and in the space of the arm, which hangs down at the
/// pitch 0. `share` is how far the shield is raised, and `left` whether it
/// is on the left arm, which lies on the side of the high x.
///
/// The plate stands upright on its whole way, so it is placed beside the
/// body first, and then the raising of the arm is taken back, which the arm
/// makes again with all that hangs on it.
pub(crate) fn arm_point(p: Vec3, share: f64, left: bool) -> Vec3 {
  let mix = |from: f64, to: f64| from + (to - from) * share;
  let yaw = mix(ON_ARM.1, BEFORE_BODY.1).to_radians();
  let (s, c) = yaw.sin_cos();
  let turned = Vec3::new(p.x * c + p.z * s, p.y, p.z * c - p.x * s);
  let out = SWING_OUT * 4.0 * share * (1.0 - share);
  let place = ON_ARM.0 + (BEFORE_BODY.0 - ON_ARM.0) * share;
  let mut q = turned + place + Vec3::new(s, 0.0, c) * out;
  if !left {
    q.x = -q.x;
  }
  let (s, c) = (-ARM_RAISED * share).sin_cos();
  Vec3::new(q.x, q.y * c - q.z * s, q.y * s + q.z * c)
}

/// Whether `picture` is a sheet of the shield: a whole number of times as
/// wide as `SHIELD_SHEET`, high enough for its nets, with a plate, and with
/// nothing right under it, where a sheet of another layout goes on.
pub(crate) fn holds_shield(picture: &PackImage) -> bool {
  let (width, height) = (picture.width(), picture.height());
  let fine = width / SHIELD_SHEET;
  if fine == 0
    || !width.is_multiple_of(SHIELD_SHEET)
    || height < SHEET_ROWS * fine
  {
    return false;
  }
  let solid = |x: u32, y: u32| picture.texel(x, y) >> 24 >= 0x80;
  let [w, h, d] = PLATE.1;
  let under = (h + d) * fine;
  (0..2 * (w + d) * fine).all(|x| !solid(x, under))
    && (d * fine..(d + w) * fine).any(|x| solid(x, under / 2))
}

/// The shield drawn without a resource pack: upright boards in a frame of
/// iron, and an iron grip (own art, R650).
pub(crate) fn plain_shield() -> PackImage {
  let [boards, joints, iron] = PLAIN;
  let [w, h, d] = PLATE.1;
  let ((grip_x, _), [gw, gh, gd]) = GRIP;
  let texels = (0..SHIELD_SHEET * SHEET_ROWS)
    .map(|i| {
      let (x, y) = (i % SHIELD_SHEET, i / SHIELD_SHEET);
      if (grip_x..grip_x + 2 * (gw + gd)).contains(&x) && y < gh + gd {
        return iron;
      }
      if x >= 2 * (w + d) || y >= h + d {
        return 0;
      }
      // The column on the front or on the back, and the row under its top.
      let (column, row) = (x % (w + d), y);
      let framed = column <= d || column == w || row <= d || row == h;
      if framed {
        iron
      } else if (column - d) % 3 == 0 {
        joints
      } else {
        boards
      }
    })
    .collect();
  PackImage::new(SHIELD_SHEET, SHEET_ROWS, texels)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The tangent of half the field that a held item is drawn at, 70 degrees
  /// from top to bottom (spec 5917).
  fn half_field() -> f64 {
    35.0_f64.to_radians().tan()
  }

  /// The corners of the plate and of the grip of a shield held at `share`
  /// and `jolt`, as (x, y) over the depth on the screen, x to the side of
  /// its hand, and their depths.
  fn seen(share: f64, jolt: f64) -> Vec<(f64, f64, f64)> {
    let pose = held_pose(share, jolt);
    let boxes = [(PLATE_LOW, PLATE.1), (GRIP_LOW, GRIP.1)];
    let mut out = Vec::new();
    for (low, size) in boxes {
      for corner in 0..8_u32 {
        let pick = |bit: u32, at: f64, reach: u32| {
          at + f64::from(reach * ((corner >> bit) & 1))
        };
        let p = pose.apply(Vec3::new(
          pick(0, low.x, size[0]),
          pick(1, low.y, size[1]),
          pick(2, low.z, size[2]),
        ));
        out.push((p.x / -p.z, p.y / -p.z, -p.z));
      }
    }
    out
  }

  #[test]
  fn r650_a_raised_shield_never_covers_the_crosshair() {
    // The crosshair is 9 of at least 240 units high and as wide, so it
    // reaches 4.5 units out of the 120 of half the field.
    let cross = half_field() * 4.5 / 120.0;
    for step in 0..=30 {
      let share = f64::from(step) / 30.0;
      for jolt in [0.0, 0.5, 1.0] {
        for (x, _, depth) in seen(share, jolt) {
          assert!(x > cross, "{x} at {share} and {jolt}");
          assert!(depth > 0.05, "before the near plane at {share}");
        }
      }
    }
    // It covers a part of the view: it stands over the middle and reaches
    // under the lower edge.
    let raised = seen(1.0, 0.0);
    assert!(raised.iter().any(|(_, y, _)| *y > 0.3), "over the middle");
    assert!(raised.iter().any(|(_, y, _)| *y < -half_field()));
    let across = raised.iter().map(|(x, _, _)| *x).fold(0.0, f64::max);
    assert!(across > 0.6, "it reaches {across} to the side");
  }

  #[test]
  fn r650_a_shield_at_rest_lies_low_at_the_edge_of_the_view() {
    let rest = seen(0.0, 0.0);
    // In a view of 16 by 9 half the width is 1.24, of 4 by 3 it is 0.93.
    let inner = rest.iter().map(|(x, _, _)| *x).fold(9.0, f64::min);
    assert!((0.3..0.93).contains(&inner), "its edge is at {inner}");
    assert!(rest.iter().all(|(_, y, _)| *y < 0.0), "under the middle");
  }

  #[test]
  fn r650_the_shield_faces_away_from_the_player_who_holds_it() {
    for share in [0.0, 1.0] {
      let pose = held_pose(share, 0.0);
      let front = pose.apply(Vec3::new(0.0, 0.0, 6.5));
      let back = pose.apply(Vec3::new(0.0, 0.0, 5.5));
      assert!(front.z < back.z, "z points to the player");
    }
  }

  #[test]
  fn r650_the_shield_on_the_arm_stays_upright_and_comes_before_the_body() {
    // What the arm turns by its raising is added again here.
    let on_body = |p: Vec3, share: f64, left: bool| {
      let q = arm_point(p, share, left);
      let (s, c) = (ARM_RAISED * share).sin_cos();
      Vec3::new(q.x, q.y * c - q.z * s, q.y * s + q.z * c)
    };
    let middle = Vec3::new(0.0, 0.0, 6.0);
    let top = Vec3::new(0.0, 11.0, 6.0);
    for step in 0..=10 {
      let share = f64::from(step) / 10.0;
      let up = on_body(top, share, true) - on_body(middle, share, true);
      assert!((up - Vec3::new(0.0, 11.0, 0.0)).length() < 1e-9, "{up:?}");
    }
    // At rest the plate is outside the arm, which is 2 texels to each side.
    let rest = on_body(middle, 0.0, true);
    assert!(rest.x > 2.0 && rest.z.abs() < 1e-9, "{rest:?}");
    // Raised it is before the body, whose middle is 6 to the right of the
    // left shoulder, and before the fist.
    let raised = on_body(middle, 1.0, true);
    let fist = 12.0 * -ARM_RAISED.sin();
    assert!(raised.z > fist, "{raised:?} is not before the fist at {fist}");
    assert!(raised.x < 0.0, "it comes toward the middle");
    // The right arm holds the mirror image.
    let right = on_body(middle, 1.0, false);
    assert_eq!(right, Vec3::new(-raised.x, raised.y, raised.z));
  }

  #[test]
  fn r650_the_arm_goes_from_its_swing_to_the_raised_pitch() {
    assert_eq!(arm_pitch(0.3, 0.0, 0.0), 0.3);
    assert_eq!(arm_pitch(0.3, 1.0, 0.0), ARM_RAISED);
    assert!(arm_pitch(0.0, 1.0, 1.0) > ARM_RAISED, "thrown back");
  }

  #[test]
  fn r650_the_shades_are_those_of_the_faces_of_an_item() {
    let shade = |x, y, z| held_light(Vec3::new(x, y, z));
    assert_eq!(shade(0.0, 0.0, 1.0), 0.8);
    assert_eq!(shade(0.0, 0.0, -1.0), 0.8);
    assert_eq!(shade(-1.0, 0.0, 0.0), 0.6);
    assert_eq!(shade(0.0, 1.0, 0.0), 1.0);
    assert_eq!(shade(0.0, -1.0, 0.0), 0.5);
  }

  #[test]
  fn r650_a_shield_is_a_plate_and_four_bars() {
    let mut batch = FlatBatch::new();
    let drawn = push_shield(&mut batch, 2, None, |p| p, |_| 1.0);
    assert_eq!(batch.faces().len(), 5 * 6);
    assert_eq!(drawn, 2 * 5 * 6);
    // The front of the plate, of twice 12 by 22 texels, looks along +z.
    let front = batch.faces()[0];
    assert_eq!(front.rect, (2, 2, 24, 44));
    assert!(front.corners.iter().all(|p| (p.z - 6.5).abs() < 1e-12));
    assert!(batch.faces().iter().all(|f| f.key == SkinKey::Shield));
    // No face shows the hole in the side of the grip, which is 4 by 4 units
    // from (27, 7) and from (35, 7).
    for face in batch.faces() {
      let (u, v, w, h) = face.rect;
      for hole in [27, 35] {
        let across = u < 2 * (hole + 4) && u + w > 2 * hole;
        let down = v < 2 * 11 && v + h > 2 * 7;
        assert!(!(across && down), "{:?}", face.rect);
      }
    }
  }

  #[test]
  fn r652_the_plate_with_arms_is_read_from_the_page_and_the_grip_is_not() {
    let mut batch = FlatBatch::new();
    let arms = Some((3, (100, 200)));
    push_shield(&mut batch, 2, arms, |p| p, |_| 1.0);
    let (plate, grip) = batch.faces().split_at(6);
    // The front of 12 by 22 units with three texels to each.
    assert_eq!(plate[0].rect, (103, 203, 36, 66));
    assert!(plate.iter().all(|f| f.key == SkinKey::Arms));
    assert_eq!(grip.len(), 4 * 6);
    assert!(grip.iter().all(|f| f.key == SkinKey::Shield));
  }

  #[test]
  fn r650_a_sheet_of_another_layout_holds_no_shield() {
    let plain = plain_shield();
    assert!(holds_shield(&plain));
    let of = |w: u32, h: u32, argb: u32| {
      PackImage::new(w, h, vec![argb; (w * h) as usize])
    };
    assert!(!holds_shield(&of(64, 64, 0xFF_80_80_80)), "one big picture");
    assert!(!holds_shield(&of(64, 64, 0)), "nothing at all");
    assert!(!holds_shield(&of(128, 32, 0)), "too low");
    assert!(!holds_shield(&of(16, 16, 0)), "too narrow");
  }
}
