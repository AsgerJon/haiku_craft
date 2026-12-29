//! DragonLook: what one frame shows of the dragon beside her mesh: her
//! joints, and how far collar, quills, lips, ribs and night have gone
//! (docs/dragon_design.md, 23.2, 23.4 and 24.1; R649, R700).
//!
//! Both ways of drawing start from it. The GPU gets it as the uniform `Look`
//! of `shaders/dragon.wgsl`, and without one `dragon_draw.rs` reads it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};
use haiku_mobs::{DragonFrame, DragonPose};

use crate::dragon_joints::{DragonJoints, JOINTS};
use crate::dragon_numbers::{soft, unit};
use crate::dragon_point::DragonPoint;
use crate::dragon_slot::{DragonSlot, SLOTS};
use crate::gpu_frame::push_floats;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of the uniform: four rows for each joint, two for the shifts,
/// and four more, each of 16 bytes.
pub(crate) const LOOK_BYTES: usize = (4 * JOINTS + 2 + 4) * 16;

/// The numbers in the two rows of the shifts.
const SHIFT_NUMBERS: usize = 8;

/// The least light on her, of 1. The End is so dark that she would be a
/// black shape in it, so she is never darker than this (APPROX, R649).
const HER_LIGHT: f64 = 0.9;

/// The seconds after which the clock of the lights on her begins anew. All
/// that moves by it is where it began then, so it never jumps (`WAVES` in
/// the shader; own tunable, R649).
const CLOCK: f64 = 650.0;

/// How far behind her heart her tail reached when the share of the render
/// distance beyond which she is drawn nearer was chosen (`SIGHT_NEAR`), in
/// blocks (structural: 182 units of the model).
const TRAILED: f64 = 182.0 * DragonFrame::DRAWN;

/// The part of her anger over which collar and quills rise (APPROX, R649).
const RAGE: (f64, f64) = (0.35, 0.85);

/// Half the width of the slit of her pupils against the ball of the eye:
/// at rest, and how much more when she smiles (docs/dragon_design.md, 23.2).
const SLIT: (f64, f64) = (0.16, 0.26);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// She in one frame. All numbers without a unit go from 0 to 1.
#[derive(Clone, Debug)]
pub(crate) struct DragonLook {
  /// Her joints in the land.
  joints: DragonJoints,
  /// The eye that sees her, in the land.
  eye: Vec3,
  /// How much nearer to the eye she is drawn than she is, 1 for not at all.
  nearer: f64,
  /// How far each kind of shift has gone, by the numbers of `DragonSlot`.
  shifts: [f64; SLOTS],
  /// Her heart in the land.
  pub(crate) heart: Vec3,
  /// How bright it shines.
  pub(crate) shine: f64,
  /// How far the night has come over her.
  pub(crate) anger: f64,
  /// How white she is.
  pub(crate) white: f64,
  /// How bright her wounds light up.
  pub(crate) glow: f64,
  /// How far her breast stands open.
  pub(crate) doors: f64,
  /// The light on her: red, green and blue.
  pub(crate) light: [f64; 3],
  /// Half the width of the slit of her pupils.
  slit: f64,
  /// The clock of the lights on her in seconds.
  clock: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonLook {
  /// She in the pose `pose` as an eye at `eye` sees her, in the coordinates
  /// of the land, in the light `lit` of the frame. `seconds` is a clock that
  /// only goes on. What belongs to her story is drawn in its place up to
  /// `near` blocks. Is she farther away, she is drawn nearer and smaller, so
  /// that the fog never takes her (`nearer_by`).
  ///
  /// # Panics
  ///
  /// When the pose looks nowhere (`DragonFrame::of`).
  pub(crate) fn of(
    pose: &DragonPose,
    eye: Vec3,
    lit: Rgb,
    seconds: f64,
    near: f64,
  ) -> DragonLook {
    let share = |number: f64| number.clamp(0.0, 1.0);
    let face = pose.face;
    let (glow, doors) =
      (share(pose.glow), share(pose.doors / DragonPose::DIVE.doors));
    // The collar opens in anger, and when she cries.
    let rage = soft(RAGE.0, RAGE.1, pose.anger).max(glow);
    let mut shifts = [0.0; SLOTS];
    for (slot, much) in [
      (DragonSlot::Collar, rage),
      (DragonSlot::Quills, rage),
      (DragonSlot::Lips, share(f64::from(face.corners))),
      (DragonSlot::Doors, doors),
      (DragonSlot::Beat, share(pose.beat)),
    ] {
      shifts[slot as usize] = much;
    }
    let far = (pose.heart - eye).length();
    let channel = |c: u8| (f64::from(c) / 255.0).max(HER_LIGHT);
    DragonLook {
      joints: DragonJoints::of(pose),
      eye,
      nearer: nearer_by(far, near),
      shifts,
      heart: pose.heart,
      shine: share(pose.shine),
      anger: share(pose.anger),
      white: share(pose.white),
      glow,
      doors,
      light: [lit.r, lit.g, lit.b].map(channel),
      slit: SLIT.0 + SLIT.1 * share(f64::from(face.lids)),
      clock: seconds.rem_euclid(CLOCK),
    }
  }

  /// Where the point `point` of the mesh is in the land, and which way its
  /// skin looks. What waves and what comes loose lies still.
  pub(crate) fn place(&self, point: &DragonPoint) -> (Vec3, Vec3) {
    let joint = self.joints.between(point.joint, point.share);
    let much = self.shifts[point.slot as usize];
    let normal = point.normal + point.turn * much;
    let way = joint.left * normal.x
      + joint.up * normal.y
      + joint.ahead * normal.z;
    (joint.at(point.place + point.shift * much), unit(way))
  }

  /// Where a place of the land is drawn: on the same line of sight, but
  /// nearer when she is so far away that the fog would take her.
  pub(crate) fn drawn(&self, place: Vec3) -> Vec3 {
    self.eye + (place - self.eye) * self.nearer
  }

  /// The uniform as bytes, in the order of `Look` in the shader.
  pub(crate) fn to_bytes(&self) -> Vec<u8> {
    let mut out = Vec::with_capacity(LOOK_BYTES);
    let mut row = |[a, b, c, d]: [f64; 4]| {
      push_floats(&mut out, &[a as f32, b as f32, c as f32, d as f32]);
    };
    let scaled = |v: Vec3, last: f64| {
      let v = v * self.nearer;
      [v.x, v.y, v.z, last]
    };
    for joint in &self.joints.places {
      row(scaled(joint.origin - self.eye, 0.0));
      row(scaled(joint.left, 0.0));
      row(scaled(joint.up, 0.0));
      row(scaled(joint.ahead, 0.0));
    }
    let mut shifts = [0.0; SHIFT_NUMBERS];
    shifts[..SLOTS].copy_from_slice(&self.shifts);
    let [a, b, c, d, e, f, g, h] = shifts;
    row([a, b, c, d]);
    row([e, f, g, h]);
    row(scaled(self.heart - self.eye, self.shine));
    row([self.anger, self.white, self.glow, self.doors]);
    let [red, green, blue] = self.light;
    row([red, green, blue, self.slit]);
    let block = self.nearer * DragonFrame::GROWN;
    row([self.clock, block, 0.0, 0.0]);
    out
  }
}

/// How much nearer to an eye the dragon is drawn than she is, when her heart
/// is `far` blocks away and what belongs to her story is drawn in its place
/// up to `near` blocks: 1 for not at all. Her tail may lie far behind her
/// heart, and she is so large that it would be gone in the fog while the
/// rest of her is not. So it is the tip of the tail that counts, as if it
/// lay behind her: up to where that of the smaller dragon of R649 lay she is
/// drawn where she is (R700). All that shines on her goes with her
/// (`glow_shapes.rs`).
pub(crate) fn nearer_by(far: f64, near: f64) -> f64 {
  let bound = near + TRAILED;
  (bound / (far + DragonFrame::TRAILS)).min(1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dragon_joints::SKULL;

  /// The number at the byte `at` of a uniform.
  fn number(bytes: &[u8], at: usize) -> f32 {
    let word = bytes[at..at + 4].try_into().expect("four bytes");
    f32::from_le_bytes(word)
  }

  /// She 50 blocks before an eye at the origin, a little of everything on
  /// her.
  fn seen(near: f64) -> DragonLook {
    let mut pose = DragonPose {
      heart: Vec3::new(0.0, 0.0, 50.0),
      ahead: Vec3::new(0.0, 0.0, -1.0),
      doors: DragonPose::DIVE.doors * 0.5,
      beat: 0.25,
      shine: 0.75,
      anger: 1.0,
      white: 0.125,
      glow: 0.375,
      ..DragonPose::GLIDE
    };
    pose.face.corners = 0.5;
    pose.face.lids = 1.0;
    let lit = Rgb::from_hex(0x40_40_FF);
    DragonLook::of(&pose, Vec3::ZERO, lit, 653.5, near)
  }

  #[test]
  fn r649_the_uniform_lies_as_the_shader_reads_it() {
    let bytes = seen(1e9).to_bytes();
    assert_eq!(bytes.len(), LOOK_BYTES);
    assert_eq!(LOOK_BYTES, 8_352);
    assert!(LOOK_BYTES <= 16 * 1024 && LOOK_BYTES % 16 == 0);
    // The offsets of the members of `Look` by the rules of WGSL: each is a
    // row of four numbers or a list of such rows.
    let source = include_str!("shaders/dragon.wgsl");
    let (mut at, mut offsets) = (0, Vec::new());
    for (line, rows) in [
      ("joints: array<vec4<f32>, 516>,", 4 * JOINTS),
      ("shifts: array<vec4<f32>, 2>,", 2),
      ("heart: vec4<f32>,", 1),
      ("night: vec4<f32>,", 1),
      ("light: vec4<f32>,", 1),
      ("time: vec4<f32>,", 1),
    ] {
      let place = source.find(line).expect("the shader has it");
      offsets.push((place, at));
      at += rows * 16;
    }
    assert_eq!(at, LOOK_BYTES);
    assert!(offsets.is_sorted(), "in the order of the shader");
    let [joints, shifts, heart, night, light, time] =
      [0, 1, 2, 3, 4, 5].map(|n: usize| offsets[n].1);
    let four = |at: usize| [0, 4, 8, 12].map(|n| number(&bytes, at + n));
    // The head lies before the heart toward the eye, and up is up there.
    let skull = joints + SKULL * 64;
    assert!((25.0..36.0).contains(&number(&bytes, skull + 8)));
    assert!((four(skull + 32)[1] - 2.5).abs() < 0.03);
    assert_eq!(four(shifts), [0.0, 1.0, 1.0, 0.5]);
    assert_eq!(four(shifts + 16), [0.5, 0.25, 0.0, 0.0]);
    assert_eq!(four(heart), [0.0, 0.0, 50.0, 0.75]);
    assert_eq!(four(night), [1.0, 0.125, 0.375, 0.5]);
    let [red, green, blue, slit] = four(light);
    assert_eq!((red, green, blue), (0.9, 0.9, 1.0), "never darker");
    assert!((slit - 0.42).abs() < 1e-6);
    // A block of the model is 2.5 of the land (R700).
    assert_eq!(four(time), [3.5, 2.5, 0.0, 0.0], "the clock went round");
  }

  #[test]
  fn r649_the_last_joint_of_the_shader_is_the_last_one() {
    let source = include_str!("shaders/dragon.wgsl");
    let line = format!("const LAST_JOINT: u32 = {}u;", JOINTS - 1);
    assert!(source.contains(&line));
  }

  #[test]
  fn r649_she_is_never_drawn_farther_than_the_fog_lets_her_be_seen() {
    let (there, here) = (seen(1e9), seen(6.1));
    let by = (6.1 + 17.0625) / (50.0 + 42.65625);
    assert_eq!(there.nearer, 1.0);
    assert!((here.nearer - by).abs() < 1e-12, "{}", here.nearer);
    let place = Vec3::new(4.0, 8.0, 16.0);
    assert_eq!(there.drawn(place), place);
    assert!((here.drawn(place) - place * by).length() < 1e-9);
    // The same picture: every place is on the same line of sight.
    let (there, here) = (there.to_bytes(), here.to_bytes());
    for at in (0..4 * JOINTS * 16).step_by(4) {
      let (a, b) = (number(&there, at), number(&here, at));
      assert!((a * by as f32 - b).abs() < 1e-4, "{at}: {a} and {b}");
    }
  }

  #[test]
  fn r700_far_away_not_even_her_tail_is_in_the_fog() {
    // At 16 chunks what belongs to her is drawn in its place up to 217.6
    // blocks, and the fog has taken everything at 256.
    let near = 0.85 * 256.0;
    assert_eq!(nearer_by(192.0, near), 1.0);
    for far in [200.0, 230.0, 268.0, 400.0] {
      let nearer = nearer_by(far, near);
      assert!(nearer < 1.0);
      let tail = (far + DragonFrame::TRAILS) * nearer;
      assert!(tail < 0.92 * 256.0, "{far}: her tail is at {tail}");
    }
  }
}
