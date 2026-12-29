//! DragonPoint: one point of the mesh of the dragon (docs/dragon_design.md,
//! 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::dragon_joints::{BREAST, LEG, LEGS, LIDS, SKULL, WING, WINGS};
use crate::dragon_kind::DragonKind;
use crate::dragon_slot::DragonSlot;
use crate::gpu_frame::push_floats;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one point as `PointIn` in `shaders/dragon.wgsl` reads it:
/// 20 numbers of 4 bytes, the colour, and the three marks.
pub(crate) const POINT_BYTES: u64 = 88;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A point of the rest pose. Every length is in blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DragonPoint {
  /// Where it is: to the left of its joint, up from it and ahead of it.
  pub(crate) place: Vec3,
  /// How far it is from her heart by the way through her body.
  pub(crate) far: f64,
  /// The way out of the skin there, in the axes of the joint, 1 long.
  pub(crate) normal: Vec3,
  /// The joint that it hangs on (`DragonJoints`).
  pub(crate) joint: usize,
  /// How far it is on the way from that joint to the next one, 0 to 1.
  pub(crate) share: f64,
  /// The way along the body, in the axes of the joint. For a loose scale it
  /// is where the point is from the middle of the scale.
  pub(crate) way: Vec3,
  /// One number more, which its kind gives a meaning (`dragon.wgsl`).
  pub(crate) extra: f64,
  /// The two measures of its skin.
  pub(crate) uv: (f64, f64),
  /// Where `slot` moves it when it is all the way there.
  pub(crate) shift: Vec3,
  /// How the normal changes with that.
  pub(crate) turn: Vec3,
  /// Its colour, each channel from 0 to 1: red, green and blue in this
  /// order.
  pub(crate) rgb: Vec3,
  /// What it belongs to.
  pub(crate) kind: DragonKind,
  /// What moves it beside its joints.
  pub(crate) slot: DragonSlot,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonPoint {
  /// Its mirror image on the right side of her. A joint of a left wing, a
  /// left leg or a left lid has a mirror image of its own, on which the
  /// point lies at the same place.
  pub(crate) fn mirrored(self) -> DragonPoint {
    let back = match self.joint {
      WINGS..LEGS => WING,
      LEGS..SKULL => LEG,
      LIDS..BREAST => 2,
      _ => 0,
    };
    if back > 0 {
      return DragonPoint {
        joint: self.joint - back,
        ..self
      };
    }
    let flip = |v: Vec3| Vec3::new(-v.x, v.y, v.z);
    DragonPoint {
      place: flip(self.place),
      normal: flip(self.normal),
      way: flip(self.way),
      shift: flip(self.shift),
      turn: flip(self.turn),
      ..self
    }
  }

  /// Appends its bytes to `out`, in the order of `PointIn` in the shader.
  pub(crate) fn push_bytes(&self, out: &mut Vec<u8>) {
    let row = |v: Vec3, last: f64| {
      [v.x as f32, v.y as f32, v.z as f32, last as f32]
    };
    push_floats(out, &row(self.place, self.far));
    push_floats(out, &row(self.normal, self.share));
    push_floats(out, &row(self.way, self.extra));
    push_floats(out, &[self.uv.0 as f32, self.uv.1 as f32]);
    let bare = |v: Vec3| [v.x as f32, v.y as f32, v.z as f32];
    push_floats(out, &bare(self.shift));
    push_floats(out, &bare(self.turn));
    let byte = |channel: f64| (channel.clamp(0.0, 1.0) * 255.0).round();
    let rgb = [self.rgb.x, self.rgb.y, self.rgb.z];
    out.extend(rgb.map(|channel| byte(channel) as u8));
    out.push(u8::MAX);
    let joint = u8::try_from(self.joint).expect("a joint fits in a byte");
    out.extend([joint, self.kind as u8, self.slot as u8, 0]);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A point on the joint `joint` with something in every field.
  fn point(joint: usize) -> DragonPoint {
    DragonPoint {
      place: Vec3::new(1.0, 2.0, 3.0),
      far: 4.0,
      normal: Vec3::new(1.0, 0.0, 0.0),
      joint,
      share: 0.5,
      way: Vec3::new(0.0, 0.0, -1.0),
      extra: 0.25,
      uv: (7.0, 8.0),
      shift: Vec3::new(9.0, 10.0, 11.0),
      turn: Vec3::new(12.0, 13.0, 14.0),
      rgb: Vec3::new(1.0, 0.5, 0.0),
      kind: DragonKind::Heart,
      slot: DragonSlot::Lips,
    }
  }

  #[test]
  fn r649_the_bytes_of_a_point_lie_as_the_shader_reads_them() {
    let mut out = Vec::new();
    point(3).push_bytes(&mut out);
    assert_eq!(out.len() as u64, POINT_BYTES);
    let (words, _) = out[..80].as_chunks::<4>();
    let numbers: Vec<f32> =
      words.iter().map(|word| f32::from_le_bytes(*word)).collect();
    let want = [
      1.0, 2.0, 3.0, 4.0, 1.0, 0.0, 0.0, 0.5, 0.0, 0.0, -1.0, 0.25, 7.0,
      8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0,
    ];
    assert_eq!(numbers, want);
    assert_eq!(out[80..], [255, 128, 0, 255, 3, 6, 3, 0]);
  }

  #[test]
  fn r649_a_mirror_image_lies_on_the_joint_of_the_other_side() {
    let middle = point(SKULL).mirrored();
    assert_eq!(middle.joint, SKULL);
    assert_eq!(middle.place, Vec3::new(-1.0, 2.0, 3.0));
    assert_eq!(middle.normal.x, -1.0);
    assert_eq!(point(BREAST).mirrored().joint, BREAST);
    for (left, right) in
      [(WINGS + WING, WINGS), (SKULL - 1, LEGS + 3), (LIDS + 3, LIDS + 1)]
    {
      let other = point(left).mirrored();
      assert_eq!(other, point(right));
    }
  }
}
