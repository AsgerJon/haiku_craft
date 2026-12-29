//! The fossil of light that shines through the dragon in phase two: her
//! vertebrae, her ribs, and the bones of wings and legs
//! (docs/dragon_design.md, 23.3; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use haiku_core::Vec3;

use crate::dragon_body_mesh::from_heart;
use crate::dragon_hang::DragonHang;
use crate::dragon_hues::PLAIN;
use crate::dragon_kind::DragonKind;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{bell, between, curve, soft, spread};
use crate::dragon_part::DragonPart;
use crate::dragon_sheet::DragonSheet;
use crate::dragon_slot::DragonSlot;
use crate::dragon_spine::{deep_at, high_at, long_at, spine_at, wide_at};
use crate::dragon_spot::DragonSpot;
use crate::dragon_wing_mesh::{
  laid, leg_far, wing_far, HIND, LEAD, LEVEL,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Where the vertebrae begin, in blocks behind the head, and the place of
/// the spine at which they end (APPROX, R649).
const VERTEBRAE: (f64, f64) = (0.35, 21.4);

/// The places of the spine between which the ribs stand (APPROX, R649).
const RIBBED: (f64, f64) = (5.3, 8.9);

/// The places of a rib, and its sides (own tunable, R649).
const RIB_NET: (usize, usize) = (13, 5);

/// The angle from the ridge at which the rib that swings aside is hinged, in
/// radians (APPROX, R649).
const HINGE: f64 = 1.35;

/// How far the lower half of a rib swings aside before the open heart, in
/// radians (APPROX, R649).
const SWINGS: f64 = 1.15;

/// The bones of the arm: the upper one and the two of the forearm (APPROX,
/// R649).
const ARM_BONES: [Bone; 3] = [
  ((0.75, 0.95), (2.72, -0.25), 0.17),
  ((2.75, -0.22), (4.93, 2.62), 0.12),
  ((2.95, -0.35), (5.0, 2.5), 0.07),
];

/// The bones of a leg, and the shares of the leg from which to which each
/// goes (APPROX, R649).
const LEG_BONES: [(Bone, (f64, f64)); 2] = [
  (((0.6, -3.84), (2.35, -4.58), 0.15), (0.12, 0.40)),
  (((2.43, -4.72), (3.18, -6.18), 0.10), (0.42, 0.60)),
];

/// The links of the long finger (APPROX, R649).
const LINKS: usize = 3;

/// How far a bone of a limb lies under the skin at the most (APPROX, R649).
/// See `under_skin`.
const LIMB_SKIN: f64 = 0.5;

/// The places along a bone of a limb (own tunable, R649).
const PLACES: usize = 9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A straight bone between two places of a plan, and how thick it is in
/// blocks.
type Bone = ((f64, f64), (f64, f64), f64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The net of a bone.
const fn bone() -> DragonSheet {
  DragonSheet::new(DragonPart::Inner, DragonKind::Fossil)
}

/// How far a bone at the place `x` of the spine lies under the skin at the
/// most, in blocks. The `extra` of a bone is that: so much nearer than it is
/// it is tested against the depth, and no nearer, or the bones of the neck
/// would shine through the head.
fn under_skin(x: f64) -> f64 {
  1.2 * wide_at(x) + 0.2
}

/// Adds all of the bones.
pub(crate) fn push_bones(mesh: &mut DragonMesh) {
  let (mut long, last) = VERTEBRAE;
  let end = long_at(last);
  while long < end {
    let x = spine_at(long);
    let step = 0.34 + 0.18 * soft(1.6, 6.0, x) - 0.14 * soft(9.4, 21.0, x);
    push_vertebra(mesh, x, step);
    let (first, last) = RIBBED;
    if x > first && x < last {
      let mark = mesh.mark();
      push_rib(mesh, x);
      mesh.mirror_since(mark);
    }
    long += step;
  }
  push_limbs(mesh);
}

/// Adds the vertebra at the place `x`, `step` blocks before the next one:
/// its body, and the thorn on it that leans back.
fn push_vertebra(mesh: &mut DragonMesh, x: f64, step: f64) {
  let high = high_at(x);
  let size = 0.30 * wide_at(x).powf(0.6) + 0.02;
  let at = |up: f64, ahead: f64| {
    let rest = Vec3::new(0.0, high * 0.45 + up, ahead);
    let hang = DragonHang::Bead(x);
    DragonSpot {
      extra: under_skin(x),
      ..DragonSpot::new(rest, hang, from_heart(x), PLAIN)
    }
  };
  mesh.rod(&bone(), 5, 6, |row| {
    let k = spread(-0.5, 0.5, row, 5);
    let thick = 0.42 + 0.30 * (2.0 * k).powi(2);
    (at(0.0, k * step * 0.86), size * thick)
  });
  let tall = high * (0.62 + 0.25 * bell(x, 6.7, 1.3));
  mesh.rod(&bone(), 4, 4, |row| {
    let k = spread(0.0, 1.0, row, 4);
    let thick = size * 0.24 * (1.0 - 0.55 * k);
    (at(k * tall, -k.powf(1.5) * step * 0.7), thick)
  });
}

/// Adds the left rib at the place `x`. Those before the heart swing aside
/// with the breast.
fn push_rib(mesh: &mut DragonMesh, x: f64) {
  let (first, last) = RIBBED;
  let back = ((x - first) / (last - first) - 0.55).max(0.0);
  let end = PI * (0.94 - 0.34 * back);
  let (wide, deep) = (wide_at(x), deep_at(x) * 0.92);
  let swings = SWINGS * (1.0 - soft(7.2, 8.0, x));
  let at = |angle: f64, doors: f64| {
    let (sin, cos) = angle.sin_cos();
    let left = sin * wide * 0.90;
    let up = cos * if cos > 0.0 { 0.9 } else { deep } - 0.10;
    let ahead = -0.45 * (angle * 0.5).sin().powi(2);
    if angle <= HINGE {
      return Vec3::new(left, up, ahead);
    }
    // The lower half turns about a place on the flank.
    let (across, down) = (left - wide * 0.82, up + 0.15);
    let turn = doors * soft(HINGE, HINGE + 0.4, angle);
    let (sin, cos) = turn.sin_cos();
    Vec3::new(
      wide * 0.82 + across * cos - down * sin,
      across * sin + down * cos - 0.15,
      ahead,
    )
  };
  let (rows, around) = RIB_NET;
  let sheet = bone().moved_by(DragonSlot::Doors);
  mesh.rod(&sheet, rows, around, |row| {
    let k = spread(0.0, 1.0, row, rows);
    let angle = between(0.35, end, k);
    let hang = DragonHang::Bead(x);
    let spot = DragonSpot {
      moved: Some(at(angle, swings)),
      extra: under_skin(x),
      ..DragonSpot::new(at(angle, 0.0), hang, from_heart(x), PLAIN)
    };
    (spot, 0.085 * (1.0 - 0.5 * k))
  });
}

/// How thick a bone of the thickness `thick` is at the share `k` along it:
/// it has a knob at each end.
fn knobbed(thick: f64, k: f64) -> f64 {
  thick * (0.62 + 0.60 * (2.0 * k - 1.0).abs().powi(3))
}

/// Adds the bones of wings and legs.
fn push_limbs(mesh: &mut DragonMesh) {
  let mark = mesh.mark();
  let along = |row: usize| spread(0.0, 1.0, row, PLACES);
  let on_wing = |rest: Vec3| DragonSpot {
    extra: LIMB_SKIN,
    ..DragonSpot::new(rest, DragonHang::Wing, wing_far(rest), PLAIN)
  };
  let on_leg = |rest: Vec3, share: f64| DragonSpot {
    extra: LIMB_SKIN,
    ..DragonSpot::new(rest, DragonHang::Leg(share), leg_far(rest), PLAIN)
  };
  let straight = |from: (f64, f64), to: (f64, f64), k: f64| {
    (between(from.0, to.0, k), between(from.1, to.1, k))
  };
  for (from, to, thick) in ARM_BONES {
    mesh.rod(&bone(), PLACES, 7, |row| {
      let k = along(row);
      let rest = laid(straight(from, to, k), 0.12);
      (on_wing(rest), knobbed(thick, k))
    });
  }
  // The finger follows the last six points of the leading edge.
  let finger = &LEAD[3..];
  for link in 0..LINKS {
    mesh.rod(&bone(), PLACES, 6, |row| {
      let k = along(row);
      let share = (link as f64 + 0.02 + 0.96 * k) / LINKS as f64;
      let rest = laid(curve(finger, share), 0.05);
      (on_wing(rest), knobbed(0.085 - 0.022 * link as f64, k))
    });
  }
  for ((from, to, thick), (first, last)) in LEG_BONES {
    mesh.rod(&bone(), PLACES, 6, |row| {
      let k = along(row);
      let rest = laid(straight(from, to, k), LEVEL);
      (on_leg(rest, between(first, last, k)), knobbed(thick, k))
    });
  }
  mesh.rod(&bone(), PLACES, 5, |row| {
    let k = along(row);
    let share = 0.6 + 0.4 * k;
    let rest = laid(curve(&HIND, share), LEVEL);
    (on_leg(rest, share), 0.06 * (1.0 - 0.8 * k))
  });
  mesh.mirror_since(mark);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
