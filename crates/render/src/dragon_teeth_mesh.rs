//! The teeth and the eyes of the dragon with their lids
//! (docs/dragon_design.md, 23.1; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_mobs::DragonFrame;

use crate::dragon_hang::DragonHang;
use crate::dragon_hues::{AMBER, BONE, INK};
use crate::dragon_joints::{GAZE, JAW, LIDS, SKULL};
use crate::dragon_kind::DragonKind;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{bell, hashed, spread, unit};
use crate::dragon_part::DragonPart;
use crate::dragon_sheet::DragonSheet;
use crate::dragon_skull_mesh::{
  head_far, in_jaw, in_skull, lip, wide, BIG, JAW_REACH, REACH,
};
use crate::dragon_slot::DragonSlot;
use crate::dragon_spine::HEART_LONG;
use crate::dragon_spot::DragonSpot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The teeth of the upper jaw on one side: how many, and the places along
/// the head between which they stand (APPROX, R649).
const UPPER: (usize, f64, f64) = (25, 0.16, 0.985);

/// The same of the lower jaw (APPROX, R649).
const LOWER: (usize, f64, f64) = (23, 0.20, 0.975);

/// The groups of long teeth in the upper jaw: how much longer, where along
/// the head, and over which length (APPROX, R649).
const UPPER_LONG: [(f64, f64, f64); 3] =
  [(0.17, 0.74, 0.06), (0.15, 0.93, 0.04), (0.07, 0.36, 0.08)];

/// The same in the lower jaw (APPROX, R649).
const LOWER_LONG: [(f64, f64, f64); 2] =
  [(0.20, 0.825, 0.025), (0.08, 0.97, 0.03)];

/// The rings of a tooth: how far along it, and how thick it is there
/// against the thickest place. It is slim at the root, as if it came out of
/// the gum (APPROX, R649).
const TOOTH: [(f64, f64); 4] =
  [(0.0, 0.45), (0.16, 0.92), (0.62, 0.56), (1.0, 0.005)];

/// How thick a tooth is against its length (APPROX, R649).
const THICK: f64 = 0.19;

/// How far a tooth bends back against its length (APPROX, R649).
const BENDS: f64 = 0.28;

/// The point of a tooth (APPROX, R649).
const TIP: Vec3 = Vec3::new(0.95, 0.92, 0.82);

/// Half the width of the ball of an eye, in blocks (APPROX, R649).
const BALL: f64 = 0.185 * BIG;

/// How far a net on that ball reaches from its middle, in radians: nearly to
/// its edge (own tunable, R649).
const HALF_BALL: f64 = 1.5;

/// The degrees over which each of the two lids lies on the ball, up from the
/// way of the eye, before its joint turns it (APPROX, R649).
const LID_SPANS: [(f64, f64); 2] = [(0.0, 95.0), (-95.0, 0.0)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How long the tooth number `n` at the place `s` is, before the head is
/// made larger: `least`, more in the groups `long`, and by chance.
fn length_of(
  (n, s): (usize, f64),
  least: f64,
  long: &[(f64, f64, f64)],
  chance: (i32, u32),
) -> f64 {
  let more: f64 =
    long.iter().map(|(by, at, wide)| by * bell(s, *at, *wide)).sum();
  let (row, seed) = chance;
  (least + more) * (0.82 + 0.36 * hashed([n as i32, row, 0], seed))
}

/// Adds the teeth, which are of many lengths and show when the mouth is
/// shut.
pub(crate) fn push_teeth(mesh: &mut DragonMesh) {
  let mark = mesh.mark();
  let (count, first, last) = UPPER;
  for n in 0..count {
    let s = spread(first, last, n, count);
    let long = length_of((n, s), 0.13, &UPPER_LONG, (3, 1));
    let root = |glad: f64| {
      Vec3::new(wide(s) * 0.955, lip(s, glad) + 0.03, s * REACH)
    };
    let way = Vec3::new(0.10, -1.0, 0.06);
    push_tooth(mesh, (SKULL, in_skull), root, way, long);
  }
  let (count, first, last) = LOWER;
  for n in 0..count {
    let s = spread(first, last, n, count);
    let long = length_of((n, s), 0.10, &LOWER_LONG, (8, 2));
    // The longest ones stand out over the notch of the upper jaw.
    let notch = s > 0.79 && s < 0.86;
    let out = wide(s) * if notch { 0.99 } else { 0.93 };
    let root = |glad: f64| {
      Vec3::new(out, lip(s, glad) - 0.04, s * REACH * JAW_REACH)
    };
    let way = Vec3::new(0.16, 1.0, 0.05);
    push_tooth(mesh, (JAW, in_jaw), root, way, long);
  }
  mesh.mirror_since(mark);
}

/// Adds a tooth of the length `long` on the joint of `jaw`, whose second
/// part puts the measures of the head there. `root` gives its root by how
/// much she smiles.
fn push_tooth(
  mesh: &mut DragonMesh,
  jaw: (usize, fn(Vec3) -> Vec3),
  root: impl Fn(f64) -> Vec3,
  way: Vec3,
  long: f64,
) {
  let (joint, put) = jaw;
  let way = unit(way);
  let sheet = DragonSheet::new(DragonPart::Solid, DragonKind::Horn)
    .moved_by(DragonSlot::Lips);
  mesh.rod(&sheet, TOOTH.len(), 5, |row| {
    let (k, thick) = TOOTH[row];
    let back = Vec3::new(0.0, 0.0, -k * k * long * BENDS);
    let at = |glad: f64| put(root(glad) + way * (k * long) + back);
    let rest = at(0.0);
    let rgb = (BONE * 0.8).lerp(TIP, k);
    let hang = DragonHang::Joint(joint);
    let spot = DragonSpot {
      moved: Some(at(1.0)),
      extra: k * 0.35,
      ..DragonSpot::new(rest, hang, head_far(rest), rgb)
    };
    (spot, long * THICK * BIG * thick)
  });
}

/// The point of the ball of an eye `aside` radians to its left and `up`
/// radians up: to the left, up and out of it.
fn on_ball(aside: f64, up: f64) -> Vec3 {
  let out = aside.cos();
  Vec3::new(aside.sin(), out * up.sin(), out * up.cos()) * BALL
}

/// Adds the eyes and their lids. A lid lies on the ball with its edge at the
/// way of the eye, and its joint turns it.
pub(crate) fn push_eyes(mesh: &mut DragonMesh) {
  let mark = mesh.mark();
  let gaze = unit(GAZE);
  let left = unit(Vec3::new(0.0, 1.0, 0.0).cross(gaze));
  let top = gaze.cross(left);
  let far = HEART_LONG + 1.0;
  let sheet = DragonSheet::new(DragonPart::Solid, DragonKind::Eye).turned();
  mesh.sheet(&sheet, (13, 13), |row, column| {
    let aside = spread(-HALF_BALL, HALF_BALL, row, 13);
    let up = spread(-HALF_BALL, HALF_BALL, column, 13);
    let ball = on_ball(aside, up);
    let out = left * ball.x + top * ball.y + gaze * ball.z;
    let rest = DragonFrame::EYE * DragonFrame::DRAWN + out;
    DragonSpot {
      uv: (ball.x / BALL, ball.y / BALL),
      ..DragonSpot::new(rest, DragonHang::Joint(SKULL), far, AMBER)
    }
  });
  let sheet = DragonSheet::new(DragonPart::Solid, DragonKind::Skin).turned();
  for (lid, (from, to)) in LID_SPANS.into_iter().enumerate() {
    mesh.sheet(&sheet, (13, 7), |row, column| {
      let aside = spread(-HALF_BALL, HALF_BALL, row, 13);
      let up = spread(from, to, column, 7).to_radians();
      let over = 1.10 - 0.03 * aside.sin().abs();
      let hang = DragonHang::Joint(LIDS + 2 + lid);
      DragonSpot {
        uv: (aside * 0.2, up * 0.2),
        extra: -1.0,
        ..DragonSpot::new(on_ball(aside, up) * over, hang, far, INK * 0.8)
      }
    });
  }
  mesh.mirror_since(mark);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
