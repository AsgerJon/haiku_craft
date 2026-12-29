//! The body of the dragon from the nape to the tip of the tail, with the
//! keels of a crocodile on its back, the quills of the nape and the leaf at
//! the end of the tail (docs/dragon_design.md, 23.1; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::{PI, TAU};

use haiku_core::Vec3;

use crate::dragon_hang::DragonHang;
use crate::dragon_hues::{ASH, BONE, INK, OCHRE, RUST, SLATE};
use crate::dragon_kind::DragonKind;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{hashed, noise, soft, spread, unit};
use crate::dragon_part::DragonPart;
use crate::dragon_point::DragonPoint;
use crate::dragon_sheet::DragonSheet;
use crate::dragon_slot::DragonSlot;
use crate::dragon_spine::{
  long_at, skin_at, spine_at, wide_at, HEART_LONG, TAIL_TIP,
};
use crate::dragon_spot::DragonSpot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The places of the spine between which the rings of the body are evenly
/// spread, and how many lie between two of them: more where she is thick,
/// and where the tail is thin and bends (own tunable, R649).
const RINGS: [(f64, usize); 4] =
  [(1.0, 24), (5.4, 35), (10.0, 54), (TAIL_TIP, 0)];

/// The sides of a ring (own tunable, R649).
const AROUND: usize = 32;

/// The measure round the body for each radian. The seams of the shader count
/// on it (`TURN` in `dragon.wgsl`; own tunable, R649).
pub(crate) const ROUND: f64 = 0.75;

/// The blocks from one dark band on her back to the next (APPROX, R649).
const BANDS: f64 = 1.15;

/// The rows on neck and back (APPROX, R649).
const BACK_KEELS: [Keels; 3] =
  [(13.0, 5.0, 0.17), (31.0, 5.0, 0.11), (49.0, 4.5, 0.06)];

/// The one row that is the blade of the tail (APPROX, R649).
const TAIL_KEELS: [Keels; 1] = [(0.0, 9.0, 0.40)];

/// The quills on each side of the nape (own tunable, R649).
const QUILLS: usize = 70;

/// The places on the spine between which they stand (APPROX, R649).
const NAPE: (f64, f64) = (1.25, 5.80);

/// How far they stand up from the neck, in degrees: at rest, and in anger
/// (APPROX, R649).
const RISE: (f64, f64) = (9.0, 48.0);

/// Where the leaf of the tail begins, and half of its width in blocks
/// (APPROX, R649).
const LEAF: (f64, f64) = (20.0, 0.62);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A row of keels: how many degrees from the ridge it lies, how broad half a
/// keel is in degrees, and how high it is in blocks.
type Keels = (f64, f64, f64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far from her heart the place `x` of the spine is, in blocks.
pub(crate) fn from_heart(x: f64) -> f64 {
  (long_at(x) - HEART_LONG).abs()
}

/// How much of a tail the place `x` is, 0 to 1: there the bands become rings
/// and the two rows of keels one blade.
fn tail_share(x: f64) -> f64 {
  soft(9.6, 13.0, x)
}

/// The colour of the skin at the place `x` of the spine, `angle` radians
/// from the ridge, and how much of the belly is there, 0 to 1.
fn hide(x: f64, angle: f64) -> (Vec3, f64) {
  let long = long_at(x);
  let degrees = angle.to_degrees().abs();
  let down = degrees / 180.0;
  let uneven = noise(long * 0.8, degrees / 40.0 + 9.0, 3) - 0.5;
  let belly = soft(0.52, 0.80, down + 0.12 * uneven);
  let flank = soft(0.10, 0.50, down + 0.16 * uneven);
  let wander = 2.2 * noise(long * 0.5, down * 3.0, 7) + 1.2 * down;
  let wave = (long * TAU / BANDS + wander).sin();
  let tail = tail_share(x);
  let on_back = (1.0 - tail) * (1.0 - soft(0.38, 0.62, down)) * 0.85;
  let band = soft(-0.05, 0.45, wave) * (on_back + tail * 0.9);
  let pale = soft(0.1, 0.5, -wave) * tail;
  let throat = (1.0 - soft(2.0, 5.0, x)) * soft(0.55, 0.85, down);
  let colour = INK
    .lerp(SLATE, flank)
    .lerp(ASH, soft(0.42, 0.62, down) * 0.8)
    .lerp(BONE, belly)
    .lerp(INK * 0.8, band)
    .lerp(BONE * 0.92, pale * 0.8)
    .lerp(RUST, throat * 0.75);
  (colour, belly)
}

/// Adds the skin of neck, trunk and tail, and the keels on it.
pub(crate) fn push_body(mesh: &mut DragonMesh) {
  let mut rings = Vec::new();
  for pair in RINGS.windows(2) {
    let ((from, count), (to, _)) = (pair[0], pair[1]);
    rings.extend((0..count).map(|k| spread(from, to, k, count + 1)));
  }
  rings.push(TAIL_TIP);
  let sheet = DragonSheet::new(DragonPart::Solid, DragonKind::Body).round();
  mesh.sheet(&sheet, (rings.len(), AROUND + 1), |row, column| {
    let x = rings[row];
    let angle = spread(-PI, PI, column, AROUND + 1);
    let (rgb, belly) = hide(x, angle);
    DragonSpot {
      uv: (long_at(x), angle * ROUND),
      extra: belly,
      ..DragonSpot::new(
        skin_at(x, angle),
        DragonHang::Spine(x),
        from_heart(x),
        rgb,
      )
    }
  });
  push_keels(mesh, (1.6, 11.0), &BACK_KEELS);
  push_keels(mesh, (10.6, 21.2), &TAIL_KEELS);
}

/// Adds rows of keels between two places of the spine.
fn push_keels(mesh: &mut DragonMesh, places: (f64, f64), rows: &[Keels]) {
  let (first, last) = places;
  let (mut long, end) = (long_at(first), long_at(last));
  while long < end {
    let x = spine_at(long);
    let step = 0.30 + 0.16 * soft(2.2, 6.0, x) - 0.16 * soft(9.4, 20.0, x);
    let grown = soft(first, first + 0.8, x);
    let left = 1.0 - 0.9 * soft(last - 5.0, last, x);
    for (angle, half, high) in rows {
      let mark = mesh.mark();
      let beside = *angle > 0.0;
      // On a thin neck they are smaller.
      let size = if beside {
        (1.6 * wide_at(x)).min(1.0)
      } else {
        1.0
      };
      let at = (angle.to_radians(), half.to_radians());
      push_keel(mesh, (long, step), at, high * grown * left * size);
      if beside {
        mesh.mirror_since(mark);
      }
    }
    long += step;
  }
}

/// Adds a keel: a low thorn of four sides that leans back. It reaches from
/// `along.0` behind the head to `along.1` farther, and `across.1` radians to
/// each side of the angle `across.0`, and is `high` blocks high.
fn push_keel(
  mesh: &mut DragonMesh,
  along: (f64, f64),
  across: (f64, f64),
  high: f64,
) {
  let ((long, step), (angle, half)) = (along, across);
  let middle = spine_at(long + 0.6 * step);
  let ahead = Vec3::new(0.0, 0.0, long_at(middle));
  let spot = |share: f64, aside: f64| {
    skin_at(spine_at(long + share * step), angle + aside) + ahead
  };
  let (front, back) = (spot(0.02, 0.0), spot(1.0, 0.0));
  let (right, left) = (spot(0.62, -half), spot(0.62, half));
  let root = spot(0.86, 0.0);
  let out = unit(Vec3::new(root.x, root.y, 0.0));
  let tip = root + out * high;
  let within = root - out * 0.2;
  let (skin, _) = hide(middle, angle);
  let colours = [skin * 0.8, skin * 0.8, skin * 0.5 + ASH * 0.35];
  let faces = [[front, right], [right, back], [back, left], [left, front]];
  for [a, b] in faces {
    let across = unit((b - a).cross(tip - a));
    let from = (a + b + tip) * (1.0 / 3.0) - within;
    let normal = if across.dot(from) < 0.0 {
      -across
    } else {
      across
    };
    let mut corner = [a, b, tip].into_iter().zip(colours);
    let corners = std::array::from_fn(|_| {
      let (place, rgb) = corner.next().expect("it has three corners");
      let spot = DragonSpot::new(
        place,
        DragonHang::Bead(middle),
        from_heart(middle),
        rgb,
      );
      single(spot, normal, DragonKind::Horn)
    });
    mesh.push_triangle(DragonPart::Solid, corners);
  }
}

/// The corner of a triangle that is part of no net: the point of `spot` with
/// the normal `normal`.
pub(crate) fn single(
  spot: DragonSpot,
  normal: Vec3,
  kind: DragonKind,
) -> DragonPoint {
  let (joint, share, place) = spot.hang.place(spot.rest);
  DragonPoint {
    place,
    far: spot.far,
    normal,
    joint,
    share,
    way: Vec3::ZERO,
    extra: spot.extra,
    uv: spot.uv,
    shift: Vec3::ZERO,
    turn: Vec3::ZERO,
    rgb: spot.rgb,
    kind,
    slot: DragonSlot::Still,
  }
}

/// Adds the quills of the nape, which lie flat until she rages.
pub(crate) fn push_quills(mesh: &mut DragonMesh) {
  let sheet = DragonSheet::new(DragonPart::Solid, DragonKind::Horn)
    .moved_by(DragonSlot::Quills);
  let along = [0.0, 0.4, 0.75, 1.0];
  for n in 0..QUILLS {
    let mark = mesh.mark();
    let chance = |k: i32| hashed([n as i32, k, 0], 5);
    let (first, last) = NAPE;
    let share = (n as f64 + 0.5) / QUILLS as f64;
    let x = first + (last - first) * share;
    let angle = 0.04 + 0.50 * chance(1);
    let place = ((x - 1.0) / 4.55 * 0.85 + 0.15).min(1.0);
    let grown = 0.55 + 0.45 * (PI * place).sin();
    let size = (0.55 + 0.55 * chance(2)) * grown;
    let lean = (chance(4) - 0.5) * 0.18;
    let skin = skin_at(x, angle);
    let root = Vec3::new(skin.x, skin.y, 0.0) * 0.97;
    let out = Vec3::new(angle.sin(), angle.cos(), 0.0);
    let at = |rise: f64, k: f64| {
      let (sin, cos) = rise.to_radians().sin_cos();
      let way = Vec3::new(0.0, 0.0, -cos) + out * sin;
      root + way * (k * size) - out * (0.10 * sin * k * k * size)
        + Vec3::new(lean * k, 0.0, 0.0)
    };
    mesh.rod(&sheet, along.len(), 3, |row| {
      let k = along[row];
      let rgb = (INK * 0.8).lerp(OCHRE, soft(0.5, 0.95, k));
      let hang = DragonHang::Bead(x);
      let spot = DragonSpot {
        moved: Some(at(RISE.1, k)),
        extra: k,
        ..DragonSpot::new(at(RISE.0, k), hang, from_heart(x), rgb)
      };
      (spot, 0.022 * (1.0 - k).powf(0.6) + 0.002)
    });
    mesh.mirror_since(mark);
  }
}

/// Adds the leaf at the end of the tail, whose halves are raised a little so
/// that it is seen from every side.
pub(crate) fn push_leaf(mesh: &mut DragonMesh) {
  let (rows, columns) = (18, 9);
  for (part, kind) in [
    (DragonPart::Solid, DragonKind::Web),
    (DragonPart::Veils, DragonKind::Veil),
  ] {
    let sheet = DragonSheet::new(part, kind);
    mesh.sheet(&sheet, (rows, columns), |row, column| {
      let (first, half) = LEAF;
      let t = spread(0.0, 1.0, row, rows);
      let across = spread(-1.0, 1.0, column, columns);
      let x = first + (TAIL_TIP - first) * t;
      let wide = half * (PI * t.powf(0.72)).sin().max(0.0).powf(0.9);
      let rest = Vec3::new(
        wide * across * 0.85,
        wide * across.abs() * 0.50,
        -long_at(x),
      );
      let rgb = INK
        .lerp(RUST, 1.0 - across.abs())
        .lerp(BONE, soft(0.80, 1.0, across.abs()));
      let aside = if kind == DragonKind::Web {
        across * wide
      } else {
        across.abs() * 0.9
      };
      DragonSpot {
        uv: (t * 14.0, aside),
        extra: 1.0,
        ..DragonSpot::new(rest, DragonHang::Spine(x), from_heart(x), rgb)
      }
    });
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
