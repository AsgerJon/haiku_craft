//! The wings of the dragon, whose skin one long finger carries as with a
//! pterosaur, and her hind legs with a second pair of wings
//! (docs/dragon_design.md, 23.1; R649).
//!
//! A wing is laid out flat: its plan gives how far out a point is and how
//! far ahead of the line from shoulder to tip. Where the skin goes in phase
//! one, curtains of light hang in phase two, which are longer and have no
//! hem.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use haiku_core::Vec3;

use crate::dragon_hang::DragonHang;
use crate::dragon_hues::{INK, LEATHER, OCHRE, PLAIN, SLATE};
use crate::dragon_kind::DragonKind;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{between, curve, noise, soft, spread, table};
use crate::dragon_part::DragonPart;
use crate::dragon_sheet::DragonSheet;
use crate::dragon_spot::DragonSpot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The leading edge of a wing from the body to the tip (APPROX, R649).
pub(crate) const LEAD: [(f64, f64); 9] = [
  (0.45, 2.35),
  (2.0, 1.70),
  (3.7, 2.05),
  (5.0, 2.75),
  (6.7, 2.62),
  (8.7, 1.75),
  (10.6, 0.30),
  (12.2, -1.75),
  (13.1, -4.3),
];

/// The hem behind (APPROX, R649).
const TRAIL: [(f64, f64); 9] = [
  (0.55, -3.3),
  (2.0, -3.15),
  (3.9, -2.75),
  (5.9, -2.45),
  (7.9, -2.35),
  (9.8, -2.60),
  (11.4, -3.25),
  (12.5, -3.95),
  (13.1, -4.3),
];

/// The arm from the shoulder over the elbow to the wrist (APPROX, R649).
const ARM: [(f64, f64); 5] = [
  (0.75, 0.95),
  (1.8, 0.25),
  (2.75, -0.25),
  (3.7, 0.95),
  (4.95, 2.65),
];

/// How thick the arm is along it, in blocks (APPROX, R649).
const ARM_THICK: [[f64; 7]; 2] = [
  [0.0, 0.25, 0.48, 0.54, 0.72, 0.95, 1.0],
  [0.60, 0.42, 0.22, 0.25, 0.27, 0.17, 0.21],
];

/// How thick the long finger is along it, with its knuckles (APPROX, R649).
const FINGER_THICK: [[f64; 7]; 2] = [
  [0.0, 0.03, 0.30, 0.34, 0.64, 0.68, 1.0],
  [0.20, 0.22, 0.125, 0.155, 0.085, 0.11, 0.02],
];

/// The share of the leading edge at which the long finger begins: at the
/// wrist, the fourth of its nine points (structural).
const WRIST: f64 = 0.375;

/// Where the three small fingers go from the wrist, outward and ahead, in
/// blocks (APPROX, R649).
const CLAWS: [(f64, f64); 3] = [(-0.55, 0.60), (-0.15, 0.85), (0.35, 0.85)];

/// A hind leg from the body over knee and ankle to the end of the long toe,
/// to the left of her heart and ahead of it in blocks, as she glides
/// (APPROX, R649).
pub(crate) const HIND: [(f64, f64); 6] = [
  (0.45, -3.74),
  (1.35, -4.04),
  (2.40, -4.62),
  (3.20, -6.22),
  (4.1, -8.04),
  (4.9, -10.24),
];

/// The hem of its skin (APPROX, R649).
const HIND_TRAIL: [(f64, f64); 6] = [
  (0.18, -8.4),
  (0.9, -8.5),
  (1.9, -8.6),
  (2.9, -9.0),
  (3.9, -9.6),
  (4.9, -10.24),
];

/// How high over her heart the leg lies there, in blocks: the height of the
/// hip in `DragonFrame`.
pub(crate) const LEVEL: f64 = 0.234;

/// How thick the leg is along it, in blocks (APPROX, R649).
const LEG_THICK: [[f64; 8]; 2] = [
  [0.0, 0.2, 0.36, 0.42, 0.56, 0.66, 0.70, 1.0],
  [0.62, 0.44, 0.22, 0.24, 0.19, 0.12, 0.15, 0.015],
];

/// How far aside the three toes with claws go, in blocks (APPROX, R649).
const TOES: [f64; 3] = [-0.35, -0.05, 0.3];

/// The share of the leg at which these toes begin (APPROX, R649).
const ANKLE: f64 = 0.66;

/// The skins of a wing and of a leg in both phases: the part and the kind,
/// how far beyond the hem they reach, as a share of the way to it, and their
/// rows and columns (APPROX, R649).
const WING_SKINS: [(DragonPart, DragonKind, f64, (usize, usize)); 2] = [
  (DragonPart::Solid, DragonKind::Web, 1.0, (49, 11)),
  (DragonPart::Veils, DragonKind::Veil, 1.55, (61, 13)),
];

/// See `WING_SKINS`.
const LEG_SKINS: [(DragonPart, DragonKind, f64, (usize, usize)); 2] = [
  (DragonPart::Solid, DragonKind::Web, 1.0, (25, 9)),
  (DragonPart::Veils, DragonKind::Veil, 1.8, (31, 11)),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The point of the plan `at`, `lift` over it.
pub(crate) fn laid(at: (f64, f64), lift: f64) -> Vec3 {
  Vec3::new(at.0, lift, at.1)
}

/// How far a point of a wing is from her heart, in blocks.
pub(crate) fn wing_far(rest: Vec3) -> f64 {
  0.8 + rest.x.max(0.0)
}

/// How far a point of a leg is from her heart, in blocks.
pub(crate) fn leg_far(rest: Vec3) -> f64 {
  4.0 + rest.x.max(0.0)
}

/// The colour of the skin of a wing at the place `at` of the plan, `out` of
/// the way from the body to the tip and `back` of that to the hem.
fn skin_hue(at: (f64, f64), out: f64, back: f64) -> Vec3 {
  let spots = soft(0.50, 0.72, noise(at.0 * 0.9, at.1 * 0.9, 4));
  (SLATE * 0.55)
    .lerp(LEATHER, soft(0.05, 0.9, back))
    .lerp(INK, spots * 0.75)
    .lerp(OCHRE, soft(0.90, 0.99, back) * 0.55 * (1.0 - 0.6 * spots))
    .lerp(INK, soft(0.72, 0.98, out) * 0.8)
}

/// The same of the skin of a leg.
fn leg_skin_hue(at: (f64, f64), out: f64, back: f64) -> Vec3 {
  let spots = soft(0.50, 0.72, noise(at.0 * 1.1, at.1 * 1.1, 6));
  (SLATE * 0.5)
    .lerp(LEATHER, soft(0.05, 0.9, back))
    .lerp(INK, spots * 0.75)
    .lerp(OCHRE, soft(0.88, 0.99, back) * 0.5)
    .lerp(INK, soft(0.70, 0.98, out) * 0.8)
}

/// Adds the wings.
pub(crate) fn push_wings(mesh: &mut DragonMesh) {
  let mark = mesh.mark();
  for (part, kind, end, (rows, columns)) in WING_SKINS {
    let sheet = DragonSheet::new(part, kind).turned();
    mesh.sheet(&sheet, (rows, columns), |row, column| {
      let out = spread(0.0, 1.0, row, rows);
      let back = spread(0.0, end, column, columns);
      let (lead, trail) = (curve(&LEAD, out), curve(&TRAIL, out));
      let at = (
        between(lead.0, trail.0, back),
        between(lead.1, trail.1, back),
      );
      // The skin swells between bone and hem as a sail does.
      let sail = (PI * back.min(1.0).powf(0.75)).sin().max(0.0);
      let span = (PI * (out * 0.96 + 0.03)).sin().max(0.0).powf(0.7);
      let rest = laid(at, 0.55 * sail * span);
      let chord = (lead.0 - trail.0).hypot(lead.1 - trail.1);
      let (long, rgb) = if kind == DragonKind::Web {
        (chord, skin_hue(at, out, back))
      } else {
        (1.0, PLAIN)
      };
      DragonSpot {
        uv: (out * 26.0, back * long),
        extra: 1.0,
        ..DragonSpot::new(rest, DragonHang::Wing, wing_far(rest), rgb)
      }
    });
  }
  let skin = DragonSheet::new(DragonPart::Solid, DragonKind::Skin);
  let rows = 35;
  // The arm, bare muscle to the wrist.
  mesh.rod(&skin, rows, 10, |row| {
    let k = spread(0.0, 1.0, row, rows);
    let rest = laid(curve(&ARM, k), 0.10);
    let bands = 0.5 + 0.5 * (k * 40.0).sin();
    let rgb = (SLATE * 0.8).lerp(INK, bands);
    let [places, thick] = &ARM_THICK;
    let spot =
      DragonSpot::new(rest, DragonHang::Wing, wing_far(rest), rgb);
    (spot, table(places, thick, k))
  });
  // The one long finger.
  mesh.rod(&skin, rows, 8, |row| {
    let k = spread(0.0, 1.0, row, rows);
    let rest = laid(curve(&LEAD, between(WRIST, 1.0, k)), 0.03);
    let rgb = (SLATE * 0.7).lerp(INK, soft(0.2, 0.8, k));
    let [places, thick] = &FINGER_THICK;
    let spot =
      DragonSpot::new(rest, DragonHang::Wing, wing_far(rest), rgb);
    (spot, table(places, thick, k))
  });
  // Three small ones with claws.
  for (n, (aside, ahead)) in CLAWS.into_iter().enumerate() {
    mesh.rod(&skin, 7, 5, |row| {
      let k = spread(0.0, 1.0, row, 7);
      let at = (4.95 + 0.05 * n as f64 + k * aside, 2.75 + k * ahead);
      let droop = 0.26 * (k * PI * 0.8).sin() - 0.62 * k.powf(2.4);
      let rest = laid(at, 0.05 + droop);
      let spot =
        DragonSpot::new(rest, DragonHang::Wing, wing_far(rest), INK);
      (spot, 0.085 * (1.0 - k).powf(0.55) + 0.004)
    });
  }
  mesh.mirror_since(mark);
}

/// Adds the hind legs and their skins.
pub(crate) fn push_legs(mesh: &mut DragonMesh) {
  let mark = mesh.mark();
  for (part, kind, end, (rows, columns)) in LEG_SKINS {
    let sheet = DragonSheet::new(part, kind).turned();
    mesh.sheet(&sheet, (rows, columns), |row, column| {
      let out = spread(0.0, 1.0, row, rows);
      let back = spread(0.0, end, column, columns);
      let (lead, trail) = (curve(&HIND, out), curve(&HIND_TRAIL, out));
      let at = (
        between(lead.0, trail.0, back),
        between(lead.1, trail.1, back),
      );
      let sail = (PI * back.min(1.0)).sin();
      let rest = laid(at, LEVEL + 0.22 * sail);
      let long = if kind == DragonKind::Web { 4.0 } else { 1.0 };
      let rgb = leg_skin_hue(at, out, back);
      let hang = DragonHang::Leg(out);
      DragonSpot {
        uv: (out * 14.0, back * long),
        extra: 1.0,
        ..DragonSpot::new(rest, hang, leg_far(rest), rgb)
      }
    });
  }
  let skin = DragonSheet::new(DragonPart::Solid, DragonKind::Skin);
  let rows = 31;
  mesh.rod(&skin, rows, 9, |row| {
    let k = spread(0.0, 1.0, row, rows);
    let rest = laid(curve(&HIND, k), LEVEL);
    let bands = 0.5 + 0.5 * (k * 44.0).sin();
    let rgb = (SLATE * 0.8).lerp(INK, bands);
    let [places, thick] = &LEG_THICK;
    let spot =
      DragonSpot::new(rest, DragonHang::Leg(k), leg_far(rest), rgb);
    (spot, table(places, thick, k))
  });
  for aside in TOES {
    mesh.rod(&skin, 6, 5, |row| {
      let k = spread(0.0, 1.0, row, 6);
      let at = (3.33 + k * (aside + 0.1), -6.56 - k * 0.55);
      let droop = 0.2 * (k * 3.0).sin() - 0.55 * k.powf(1.6) - 0.1;
      let rest = laid(at, LEVEL + droop);
      let spot = DragonSpot::new(rest, DragonHang::Leg(ANKLE), 7.5, INK);
      (spot, 0.08 * (1.0 - k).powf(0.55) + 0.004)
    });
  }
  mesh.mirror_since(mark);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
