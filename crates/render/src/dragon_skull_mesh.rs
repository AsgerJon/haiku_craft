//! The head of the dragon: the long low skull of a spinosaur with a notch
//! before the tip, its lower jaw, mouth, crest and collar
//! (docs/dragon_design.md, 23.1; R649). Teeth and eyes are in
//! `dragon_teeth_mesh.rs`.
//!
//! Its measures are given along the head from 0 at the back to 1 at the tip,
//! `REACH` long, before the whole is made larger by `BIG`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::{FRAC_PI_2, PI};

use haiku_core::Vec3;

use crate::dragon_hang::DragonHang;
use crate::dragon_hues::{ASH, BONE, GUM, INK, OCHRE, RUST, SLATE};
use crate::dragon_joints::{JAW, SKULL};
use crate::dragon_kind::DragonKind;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{
  bell, between, curve, noise, soft, spread, table, unit,
};
use crate::dragon_part::DragonPart;
use crate::dragon_sheet::DragonSheet;
use crate::dragon_slot::DragonSlot;
use crate::dragon_spine::HEART_LONG;
use crate::dragon_spot::DragonSpot;
use crate::dragon_teeth_mesh::{push_eyes, push_teeth};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How much larger the head is than its measures (APPROX, R649).
pub(crate) const BIG: f64 = 1.12;

/// Where the back of the head is from its joint, in blocks (APPROX, R649).
const BACK: Vec3 = Vec3::new(0.0, -0.12, -0.25);

/// The hinge of the jaw in the measures of the head (APPROX, R649). In
/// blocks from the joint of the head it is where `DragonFrame` has it.
const HINGE: Vec3 = Vec3::new(0.0, 0.02, 0.18);

/// The length of the head in its measures (APPROX, R649).
pub(crate) const REACH: f64 = 3.15;

/// The length of the lower jaw against that of the skull (APPROX, R649).
pub(crate) const JAW_REACH: f64 = 0.985;

/// The places along the head at which the four measures below are given.
const PLACES: [f64; 12] = [
  0.0, 0.10, 0.20, 0.30, 0.40, 0.50, 0.62, 0.74, 0.82, 0.92, 0.975, 1.0,
];

/// Half of its width there (APPROX, R649).
const WIDE: [f64; 12] = [
  0.44, 0.60, 0.63, 0.55, 0.42, 0.335, 0.275, 0.27, 0.225, 0.30, 0.23,
  0.015,
];

/// The height of its ridge (APPROX, R649).
const RIDGE: [f64; 12] = [
  0.52, 0.66, 0.70, 0.66, 0.54, 0.44, 0.35, 0.31, 0.27, 0.30, 0.20, 0.0,
];

/// The height of the line of its mouth (APPROX, R649).
const LIPS: [f64; 12] = [
  0.10, 0.03, -0.07, -0.12, -0.07, -0.03, -0.09, -0.15, -0.04, -0.11,
  -0.08, -0.02,
];

/// How deep the lower jaw is (APPROX, R649).
const DEEP: [f64; 12] = [
  0.40, 0.50, 0.46, 0.36, 0.27, 0.22, 0.19, 0.19, 0.23, 0.20, 0.13, 0.0,
];

/// How the line of the mouth changes when she smiles: how high it rises, or
/// falls, where, and how broad (APPROX, R649).
const SMILE: [(f64, f64, f64); 2] =
  [(0.40, 0.05, 0.17), (-0.07, 0.44, 0.15)];

/// The bumps of the skull, which are the same on both sides: how high in the
/// measures of the head, where along it and how long, and how many degrees
/// up from the lip and how broad. They are the brow, the hollow of the eye,
/// the corner of the jaw, a hollow behind the brow and the nostril (APPROX,
/// R649).
const BUMPS: [(f64, f64, f64, f64, f64); 5] = [
  (0.23, 0.310, 0.060, 50.0, 12.0),
  (-0.19, 0.335, 0.048, 24.0, 13.0),
  (0.07, 0.13, 0.07, 22.0, 22.0),
  (-0.05, 0.20, 0.035, 52.0, 15.0),
  (-0.05, 0.945, 0.016, 58.0, 13.0),
];

/// The cheek that swells when she smiles, given as a bump (APPROX, R649).
const CHEEK: (f64, f64, f64, f64, f64) = (0.10, 0.25, 0.07, 8.0, 12.0);

/// How the mouth of a round section comes out: below 1 it is boxy (APPROX,
/// R649).
const BOXY: (f64, f64) = (0.78, 0.80);

/// The rows and columns of skull and jaw (own tunable, R649).
const SKULL_NET: (usize, usize) = (55, 31);

/// See `SKULL_NET`.
const JAW_NET: (usize, usize) = (40, 19);

/// The root and the edge of the crest from its front to its end: ahead of
/// the back of the head, and up (APPROX, R649).
const CREST: [[(f64, f64); 6]; 2] = [
  [
    (1.95, 0.34),
    (1.35, 0.47),
    (0.75, 0.64),
    (0.10, 0.58),
    (-0.95, 0.93),
    (-2.55, 1.40),
  ],
  [
    (1.95, 0.35),
    (1.30, 0.68),
    (0.55, 1.02),
    (-0.35, 1.26),
    (-1.40, 1.40),
    (-2.55, 1.41),
  ],
];

/// The ribs of the collar, and the degrees from the ridge at which it begins
/// and ends (APPROX, R649).
const RIBS: (usize, f64, f64) = (14, 28.0, 332.0);

/// How far the collar stands off from the neck, in degrees: folded, and open
/// (APPROX, R649).
const SPREADS: (f64, f64) = (8.0, 62.0);

/// How long the collar is in the measures of the head (APPROX, R649).
const COLLAR: f64 = 2.15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A point in the measures of the head, from the joint of the head.
pub(crate) fn in_skull(at: Vec3) -> Vec3 {
  at * BIG + BACK
}

/// A point in the measures of the head, from the hinge of the jaw.
pub(crate) fn in_jaw(at: Vec3) -> Vec3 {
  (at - HINGE) * BIG
}

/// Half of the width of the head at the place `s`.
pub(crate) fn wide(s: f64) -> f64 {
  table(&PLACES, &WIDE, s)
}

/// The height of the line of the mouth at the place `s`, when she smiles by
/// `glad`, 0 to 1.
pub(crate) fn lip(s: f64, glad: f64) -> f64 {
  let rise: f64 =
    SMILE.iter().map(|(by, at, wide)| by * bell(s, *at, *wide)).sum();
  table(&PLACES, &LIPS, s) + glad * rise
}

/// How far a point of the head is from her heart, in blocks.
pub(crate) fn head_far(rest: Vec3) -> f64 {
  HEART_LONG + rest.z.max(0.0)
}

/// The place along the head of row `row` of `rows`, which lie closer toward
/// the tip.
fn place_of(row: usize, rows: usize) -> f64 {
  1.0 - (1.0 - spread(0.0, 1.0, row, rows)).powf(1.35)
}

/// How far up from the lip an angle round the head is, 0 to 90 degrees.
fn fold_of(angle: f64) -> f64 {
  let degrees = angle.to_degrees();
  degrees.min(180.0 - degrees)
}

/// How high a bump is at the place `s` and `fold` degrees from the lip.
fn bump(of: &(f64, f64, f64, f64, f64), s: f64, fold: f64) -> f64 {
  let (high, along, long, around, broad) = *of;
  high * bell(s, along, long) * bell(fold, around, broad)
}

/// How much of the ridge from the brow to the nostril is there, 0 to 1.
fn ridge_at(s: f64, fold: f64) -> f64 {
  bell(fold, 52.0, 9.0) * soft(0.26, 0.32, s) * (1.0 - soft(0.42, 0.80, s))
}

/// The skull without its bumps: at the place `s`, `angle` radians round it
/// from the left lip over the ridge to the right one.
fn smooth_skull(s: f64, angle: f64, glad: f64) -> Vec3 {
  let (sin, cos) = angle.sin_cos();
  let low = lip(s, glad);
  let high = table(&PLACES, &RIDGE, s);
  let left = cos.signum() * cos.abs().powf(BOXY.0) * wide(s);
  let up = low + (high - low) * sin.max(0.0).powf(BOXY.0);
  Vec3::new(left, up, s * REACH)
}

/// The points of the skull in rows from the back to the tip, in the measures
/// of the head, when she smiles by `glad`.
fn skull_points(glad: f64) -> Vec<Vec3> {
  let (rows, columns) = SKULL_NET;
  let at = |row: usize, column: usize| {
    let angle = spread(0.0, PI, column, columns);
    smooth_skull(place_of(row, rows), angle, glad)
  };
  let steps = |k: usize, count: usize| {
    let (from, to) = (k.saturating_sub(1), (k + 1).min(count - 1));
    (from, to, 1.0 / (to - from) as f64)
  };
  (0..rows * columns)
    .map(|n| {
      let (row, column) = (n / columns, n % columns);
      let (from, to, by) = steps(row, rows);
      let along = (at(to, column) - at(from, column)) * by;
      let (from, to, by) = steps(column, columns);
      let across = (at(row, to) - at(row, from)) * by;
      let out = unit(across.cross(along));
      let s = place_of(row, rows);
      let fold = fold_of(spread(0.0, PI, column, columns));
      let ridge = ridge_at(s, fold);
      let scales = 0.025 * (s * 44.0).sin().max(0.0);
      let bumps: f64 = BUMPS.iter().map(|of| bump(of, s, fold)).sum();
      let high =
        bumps + (0.06 + scales) * ridge + glad * bump(&CHEEK, s, fold);
      at(row, column) + out * high
    })
    .collect()
}

/// The colour of the skull at the place `s`, `fold` degrees from the lip.
fn skull_hue(s: f64, fold: f64) -> Vec3 {
  let low = 1.0 - fold / 90.0;
  let uneven = noise(s * 16.0, fold / 14.0, 2) - 0.5;
  let mask = bell(fold, 23.0 + 26.0 * (0.33 - s), 9.0)
    * (1.0 - soft(0.40, 0.56, s));
  let nostril = bell(s, 0.945, 0.012) * bell(fold, 58.0, 9.0);
  let stripe = 0.8
    * bell(fold, 52.0, 7.0)
    * soft(0.33, 0.40, s)
    * (1.0 - soft(0.55, 0.75, s));
  (SLATE * 0.9)
    .lerp(INK, soft(35.0, 70.0, fold + 20.0 * uneven))
    .lerp(ASH, soft(0.60, 0.86, low + 0.2 * uneven))
    .lerp(BONE, soft(0.80, 0.96, low))
    .lerp(INK * 0.6, (mask * 1.1).min(1.0))
    .lerp(INK * 0.25, nostril)
    .lerp(RUST * 1.1, stripe)
}

/// The colour of the lower jaw there.
fn jaw_hue(s: f64, fold: f64) -> Vec3 {
  let dark = soft(0.45, 0.75, noise(s * 20.0, fold / 12.0, 8));
  let throat = 0.8 * soft(50.0, 80.0, fold) * (1.0 - soft(0.3, 0.5, s));
  ASH
    .lerp(BONE, soft(12.0, 40.0, fold))
    .lerp(RUST, throat)
    .lerp(SLATE, dark * 0.5 * (1.0 - soft(20.0, 50.0, fold)))
}

/// Adds the whole head.
pub(crate) fn push_skull(mesh: &mut DragonMesh) {
  let skin = DragonSheet::new(DragonPart::Solid, DragonKind::Skin)
    .moved_by(DragonSlot::Lips);
  let (rows, columns) = SKULL_NET;
  let (calm, glad) = (skull_points(0.0), skull_points(1.0));
  let spot = |row: usize, column: usize| {
    let n = row * columns + column;
    let s = place_of(row, rows);
    let angle = spread(0.0, PI, column, columns);
    let high = table(&PLACES, &RIDGE, s) - lip(s, 0.0);
    let girth = (wide(s) + high) * 0.5 + 0.03;
    let rest = in_skull(calm[n]);
    let rgb = skull_hue(s, fold_of(angle));
    let hang = DragonHang::Joint(SKULL);
    DragonSpot {
      moved: Some(in_skull(glad[n])),
      uv: (s * REACH, (angle - FRAC_PI_2) * girth),
      extra: -1.0,
      ..DragonSpot::new(rest, hang, head_far(rest), rgb)
    }
  };
  mesh.sheet(&skin, SKULL_NET, spot);
  close_back(mesh, &skin.turned(), columns, |column| spot(0, column));

  let (rows, columns) = JAW_NET;
  let spot = |row: usize, column: usize| {
    let s = place_of(row, rows);
    let angle = spread(0.0, PI, column, columns);
    let (sin, cos) = angle.sin_cos();
    let (half, deep) = (wide(s) * 0.93, table(&PLACES, &DEEP, s));
    let at = |glad: f64| {
      let left = cos.signum() * cos.abs().powf(BOXY.1) * half;
      let down = deep * sin.max(0.0).powf(BOXY.1);
      let up = lip(s, glad) - 0.012 - down;
      in_jaw(Vec3::new(left, up, s * REACH * JAW_REACH))
    };
    let rgb = jaw_hue(s, fold_of(angle));
    let round = (angle - FRAC_PI_2) * (half + deep) * 0.5 + 7.0;
    let hang = DragonHang::Joint(JAW);
    DragonSpot {
      moved: Some(at(1.0)),
      uv: (s * REACH, round),
      extra: -1.0,
      ..DragonSpot::new(at(0.0), hang, head_far(at(0.0)), rgb)
    }
  };
  mesh.sheet(&skin.turned(), JAW_NET, spot);
  close_back(mesh, &skin, columns, |column| spot(0, column));

  push_mouth(mesh);
  push_teeth(mesh);
  push_eyes(mesh);
  push_crest(mesh);
  push_collar(mesh);
}

/// Closes the back of a half shell, whose rim `rim` gives, so that nobody
/// sees into it.
fn close_back(
  mesh: &mut DragonMesh,
  sheet: &DragonSheet,
  columns: usize,
  rim: impl Fn(usize) -> DragonSpot,
) {
  let rim: Vec<DragonSpot> = (0..columns).map(rim).collect();
  let middle = |at: fn(&DragonSpot) -> Vec3| {
    let sum = rim.iter().fold(Vec3::ZERO, |sum, spot| sum + at(spot));
    sum * (1.0 / columns as f64) + Vec3::new(0.0, 0.0, -0.16)
  };
  let calm = middle(|spot| spot.rest);
  let glad = middle(|spot| spot.moved.unwrap_or(spot.rest));
  // How much of the rim is left in each row, and how far back it lies.
  let rows = [(1.0, 0.0), (0.72, 0.75), (0.02, 1.0)];
  mesh.sheet(sheet, (rows.len(), columns), |row, column| {
    let (left, back) = rows[row];
    let to = |from: Vec3, middle: Vec3| {
      Vec3::new(
        between(middle.x, from.x, left),
        between(middle.y, from.y, left),
        between(from.z, middle.z, back),
      )
    };
    let spot = rim[column];
    let rest = to(spot.rest, calm);
    DragonSpot {
      rest,
      moved: spot.moved.map(|moved| to(moved, glad)),
      uv: (rest.y, rest.x),
      far: head_far(rest),
      ..spot
    }
  });
}

/// Adds palate and tongue. They end inside of the lips all round, or one
/// would see them from outside at the corner of the mouth and at the tip.
fn push_mouth(mesh: &mut DragonMesh) {
  let (rows, columns) = (34, 7);
  let sheet = DragonSheet::new(DragonPart::Solid, DragonKind::Mouth)
    .moved_by(DragonSlot::Lips);
  let part = |row: usize, column: usize| {
    let s = spread(0.055, 0.955, row, rows);
    let across = spread(-1.0, 1.0, column, columns);
    let half = wide(s) * (0.55 + 0.38 * soft(0.05, 0.22, s));
    (s, across, half * across, 1.0 - across * across)
  };
  mesh.sheet(&sheet.turned(), (rows, columns), |row, column| {
    let (s, across, left, arch) = part(row, column);
    let room = table(&PLACES, &RIDGE, s) - lip(s, 0.0);
    let at = |glad: f64| {
      let up = lip(s, glad) + (0.45 * room).min(0.10) * arch + 0.012;
      in_skull(Vec3::new(left, up, s * REACH))
    };
    let hang = DragonHang::Joint(SKULL);
    DragonSpot {
      moved: Some(at(1.0)),
      uv: (s * REACH, across),
      extra: s,
      ..DragonSpot::new(at(0.0), hang, head_far(at(0.0)), GUM * 0.9)
    }
  });
  mesh.sheet(&sheet, (rows, columns), |row, column| {
    let (s, across, left, arch) = part(row, column);
    let thick = soft(0.1, 0.3, s) * (1.0 - soft(0.7, 0.85, s));
    let at = |glad: f64| {
      let up = lip(s, glad) - 0.02 + 0.07 * arch * thick;
      in_jaw(Vec3::new(left * 0.93, up, s * REACH * JAW_REACH))
    };
    let hang = DragonHang::Joint(JAW);
    DragonSpot {
      moved: Some(at(1.0)),
      uv: (s * REACH, across),
      extra: s,
      ..DragonSpot::new(at(0.0), hang, head_far(at(0.0)), GUM * 1.15)
    }
  });
}

/// Adds the crest: a thin sail of horn, swept back to a point.
fn push_crest(mesh: &mut DragonMesh) {
  let (rows, columns) = (33, 7);
  let mark = mesh.mark();
  let sheet =
    DragonSheet::new(DragonPart::Solid, DragonKind::Horn).turned();
  mesh.sheet(&sheet, (rows, columns), |row, column| {
    let along = spread(0.0, 1.0, row, rows);
    let up = spread(0.0, 1.0, column, columns);
    let [root, edge] = CREST.map(|line| curve(&line, along));
    let body = (PI * (along * 0.92 + 0.06).clamp(0.0, 1.0)).sin();
    let thick = 0.085 * (1.0 - up).sqrt() * body.max(0.0).sqrt();
    let rest = in_skull(Vec3::new(
      thick,
      between(root.1, edge.1, up),
      between(root.0, edge.0, up),
    ));
    let stripe = soft(0.1, 0.5, (along * 30.0 + up * 7.0).sin());
    let rgb = (RUST * 0.75)
      .lerp(INK, stripe * 0.75)
      .lerp(OCHRE, soft(0.75, 1.0, up) * 0.8);
    let hang = DragonHang::Joint(SKULL);
    DragonSpot {
      uv: (along * 3.0, up * 1.2),
      ..DragonSpot::new(rest, hang, head_far(rest), rgb)
    }
  });
  mesh.mirror_since(mark);
}

/// Adds the collar of a frilled lizard, which lies folded to the neck until
/// she rages.
fn push_collar(mesh: &mut DragonMesh) {
  let (ribs, first, last) = RIBS;
  let (rows, columns) = (ribs * 6 + 1, 7);
  for (part, kind) in [
    (DragonPart::Solid, DragonKind::Web),
    (DragonPart::Veils, DragonKind::Veil),
  ] {
    let sheet = DragonSheet::new(part, kind).moved_by(DragonSlot::Collar);
    mesh.sheet(&sheet, (rows, columns), |row, column| {
      let share = spread(0.0, 1.0, row, rows);
      let angle = between(first, last, share).to_radians();
      let up = spread(0.0, 1.0, column, columns);
      let rib = share * ribs as f64;
      // 1 on the middle of the skin between two ribs, 0 on a rib.
      let slack = 1.0 - (rib.rem_euclid(1.0) - 0.5).abs() * 2.0;
      let long = COLLAR
        * (1.0 - 0.13 * slack.powf(1.5))
        * (0.72 + 0.28 * (PI * share).sin());
      let out = Vec3::new(-angle.sin(), angle.cos(), 0.0);
      let ring = Vec3::new(out.x * 0.47, out.y * 0.46 + 0.10, 0.32);
      let at = |degrees: f64, folded: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        let aside = sin * (1.0 + 0.35 * folded * (slack - 0.5));
        let way = out * aside + Vec3::new(0.0, 0.0, -cos);
        let droop = Vec3::new(0.0, 0.0, -0.25 * (1.0 - folded) * up * up);
        in_skull(ring + way * (long * up) + droop)
      };
      let rgb = (SLATE * 0.8)
        .lerp(RUST, soft(0.35, 0.95, up))
        .lerp(INK, 0.8 * soft(0.80, 0.95, 1.0 - slack))
        .lerp(OCHRE * 1.1, soft(0.93, 0.985, up));
      let hang = DragonHang::Joint(SKULL);
      let far = HEART_LONG + up * 2.0;
      let tall = if kind == DragonKind::Web { COLLAR } else { 1.0 };
      DragonSpot {
        moved: Some(at(SPREADS.1, 0.0)),
        uv: (rib, up * tall),
        extra: 2.0,
        ..DragonSpot::new(at(SPREADS.0, 1.0), hang, far, rgb)
      }
    });
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Turn;
  use haiku_mobs::{DragonFrame, DragonPose};

  #[test]
  fn r649_the_head_lies_where_the_frame_has_it() {
    let frame = DragonFrame::of(&DragonPose {
      head: Turn::default(),
      neck: Default::default(),
      ..DragonPose::GLIDE
    });
    let (unit, grown) = (DragonFrame::DRAWN, DragonFrame::GROWN);
    // The tip of the snout, and the hinge of the jaw, in blocks of the
    // model.
    let tip = in_skull(Vec3::new(0.0, lip(1.0, 0.0), REACH));
    let snout = (frame.snout() - frame.skull.origin) * (1.0 / grown);
    assert!((tip - snout).length() < 0.05, "{tip:?} is not {snout:?}");
    let hinge = in_skull(HINGE);
    let jaw = (frame.jaw.origin - frame.skull.origin) * (1.0 / grown);
    assert!((hinge - jaw).length() < 0.02, "{hinge:?} is not {jaw:?}");
    // The eye lies under the brow, and out of the skin.
    let eye = DragonFrame::EYE * unit;
    let s = (eye.z - BACK.z) / BIG / REACH;
    assert!((s - 0.33).abs() < 0.01, "{s}");
    assert!((eye.x / BIG - wide(s)).abs() < 0.1);
  }

  #[test]
  fn r649_the_corner_of_the_mouth_rises_when_she_smiles() {
    assert!(lip(0.05, 1.0) > lip(0.05, 0.0) + 0.35);
    assert!((lip(0.9, 1.0) - lip(0.9, 0.0)).abs() < 0.001);
  }
}
