//! The heart of the dragon and the hollow in which it hangs, and the scales
//! that come loose from her in phase two (docs/dragon_design.md, 23.2 and
//! 23.3; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::{PI, TAU};

use haiku_core::Vec3;

use crate::dragon_body_mesh::{from_heart, single};
use crate::dragon_hang::DragonHang;
use crate::dragon_hues::{FLESH, PLAIN};
use crate::dragon_joints::BREAST;
use crate::dragon_kind::DragonKind;
use crate::dragon_mesh::DragonMesh;
use crate::dragon_numbers::{hashed, soft, spread, unit};
use crate::dragon_part::DragonPart;
use crate::dragon_point::DragonPoint;
use crate::dragon_sheet::DragonSheet;
use crate::dragon_slot::DragonSlot;
use crate::dragon_spine::skin_at;
use crate::dragon_spot::DragonSpot;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the width, the height and the depth of the heart, in blocks
/// (APPROX, R649).
const HEART: Vec3 = Vec3::new(0.62, 0.72, 0.48);

/// How high the two lobes stand over the notch between them, in blocks
/// (APPROX, R649).
const LOBES: f64 = 0.30;

/// How far the middle of it lies under the place that `DragonPose::heart`
/// gives, in blocks (APPROX, R649).
const SUNK: f64 = 0.08;

/// How much larger it is at the top of a beat (docs/dragon_design.md, 6.1).
const BEATS: f64 = 1.14;

/// Half the width, the height and the depth of the hollow round it
/// (APPROX, R649).
const HOLLOW: Vec3 = Vec3::new(1.0, 0.98, 0.95);

/// The way in which the wall of the hollow is deepest, and how far round
/// from there it reaches, in radians. It is open the other way, toward the
/// breast (APPROX, R649).
const DEEPEST: (Vec3, f64) = (Vec3::new(0.0, 0.45, -1.0), 1.95);

/// The loose scales (own tunable, R649).
const FLAKES: usize = 150;

/// The places of the spine from which they come (APPROX, R649).
const FLAKED: (f64, f64) = (5.6, 19.6);

/// How far behind her a loose scale has fallen when it goes out, in blocks
/// (APPROX, R649).
const LEFT_BEHIND: f64 = 2.4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds the heart twice, as what is solid in the open breast and as the
/// light that shines through her, and the walls of the hollow behind it.
pub(crate) fn push_heart(mesh: &mut DragonMesh) {
  let (rows, columns) = (13, 21);
  let hang = DragonHang::Joint(BREAST);
  for part in [DragonPart::Solid, DragonPart::Inner] {
    let sheet = DragonSheet::new(part, DragonKind::Heart)
      .moved_by(DragonSlot::Beat)
      .round()
      .turned();
    mesh.sheet(&sheet, (rows, columns), |row, column| {
      let down = spread(0.0, PI, row, rows);
      let around = spread(0.0, TAU, column, columns);
      let ((sin, cos), (left, ahead)) = (down.sin_cos(), around.sin_cos());
      let lobes = (sin * left).abs() * soft(-0.55, -0.15, cos);
      let rest = Vec3::new(
        HEART.x * sin * left * (1.0 + 0.12 * cos),
        HEART.y * cos + LOBES * lobes - SUNK,
        HEART.z * sin * ahead,
      );
      DragonSpot {
        moved: Some(rest * BEATS),
        uv: (down, around),
        ..DragonSpot::new(rest, hang, 0.0, PLAIN)
      }
    });
  }
  let (rows, columns) = (11, 21);
  let (deepest, reach) = DEEPEST;
  let back = unit(deepest);
  let side = Vec3::new(1.0, 0.0, 0.0);
  let up = side.cross(back);
  let sheet =
    DragonSheet::new(DragonPart::Solid, DragonKind::Wall).round().turned();
  mesh.sheet(&sheet, (rows, columns), |row, column| {
    let from = spread(0.02, reach, row, rows);
    let around = spread(0.0, TAU, column, columns);
    let across = up * around.cos() + side * around.sin();
    let way = back * from.cos() + across * from.sin();
    let rest = Vec3::new(
      way.x * HOLLOW.x,
      way.y * HOLLOW.y - 0.05,
      way.z * HOLLOW.z,
    );
    DragonSpot {
      uv: (from * 2.0, around * 2.0),
      ..DragonSpot::new(rest, hang, 0.0, FLESH)
    }
  });
}

/// Adds the loose scales: each a low cone of six sides, whose points all lie
/// in its middle at first, where it comes off her. How far each goes from
/// there is its `way`, by which the shader makes it grow and go out, and its
/// `extra` says when.
pub(crate) fn push_flakes(mesh: &mut DragonMesh) {
  for n in 0..FLAKES {
    let chance = |k: i32| hashed([n as i32, k, 0], 21);
    let (first, last) = FLAKED;
    let x = first + (last - first) * chance(0);
    let angle = (chance(1) - 0.5) * 3.4;
    let out = Vec3::new(angle.sin(), angle.cos(), 0.0);
    let skin = skin_at(x, angle);
    let root = Vec3::new(skin.x, skin.y, 0.0) + out * 0.06;
    let size = 0.05 + 0.09 * chance(3);
    let lies =
      Vec3::new(chance(4) - 0.5, chance(5) - 0.5, chance(6) - 0.5);
    let long = unit(lies);
    let broad = unit(long.cross(Vec3::new(0.3, 1.0, 0.2)));
    let up = long.cross(broad);
    let edge = |k: usize| {
      let (sin, cos) = (TAU * k as f64 / 6.0).sin_cos();
      (long * cos + broad * (sin * 1.3)) * size
    };
    let away = out * (0.25 + 1.3 * chance(2).powi(2));
    let shift = away - Vec3::new(0.0, 0.0, LEFT_BEHIND);
    let corner = |way: Vec3, normal: Vec3| {
      let hang = DragonHang::Bead(x);
      let spot = DragonSpot {
        extra: chance(7),
        ..DragonSpot::new(root, hang, from_heart(x), PLAIN * 0.5)
      };
      DragonPoint {
        way,
        shift,
        ..single(spot, normal, DragonKind::Flake)
      }
    };
    for k in 0..6 {
      let (a, b) = (edge(k), edge((k + 1) % 6));
      let leans = |to: Vec3| unit(unit(to) * 0.6 + up * 0.8);
      let corners = [
        corner(up * (size * 0.35), up),
        corner(a, leans(a)),
        corner(b, leans(b)),
      ];
      mesh.push_triangle(DragonPart::Flakes, corners);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
