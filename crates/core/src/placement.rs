//! Placement: where a piece of a model is and how it is turned
//! (docs/dragon_design.md, 14.1 and 20; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Turn, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The least level part of a direction of length 1 by which its left side is
/// found (structural). One that is steeper has its left side in the east.
const LEVEL: f64 = 1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A piece of a model in the land: its origin in blocks, and its three axes,
/// which are as long as one unit of the model. Left, up and ahead are those
/// of the piece itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
  /// The point of the land where the origin of the piece is.
  pub origin: Vec3,
  /// One unit toward its left.
  pub left: Vec3,
  /// One unit up.
  pub up: Vec3,
  /// One unit ahead.
  pub ahead: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Placement {
  /// A piece at `origin` that looks along `ahead`, of any length, with its
  /// left side raised by `roll` radians, whose unit is `unit` blocks long.
  /// One that looks straight up or down has its left side in the east.
  ///
  /// # Panics
  ///
  /// When `ahead` has no length.
  pub fn facing(
    origin: Vec3,
    ahead: Vec3,
    roll: f64,
    unit: f64,
  ) -> Placement {
    let ahead = ahead.normalized();
    let level = Vec3::new(ahead.z, 0.0, -ahead.x);
    let left = if level.length() > LEVEL {
      level.normalized()
    } else {
      Vec3::new(1.0, 0.0, 0.0)
    };
    let (left, up) = rolled(left, ahead.cross(left), roll);
    Placement {
      origin,
      left: left * unit,
      up: up * unit,
      ahead: ahead * unit,
    }
  }

  /// The point of the land that is `p` units to the left of the origin, up
  /// from it and ahead of it.
  pub fn at(&self, p: Vec3) -> Vec3 {
    self.origin + self.left * p.x + self.up * p.y + self.ahead * p.z
  }

  /// The piece that is joined to this one at the point `offset` of it, and
  /// is turned there by `turn`.
  pub fn turned(&self, offset: Vec3, turn: Turn) -> Placement {
    let (sin, cos) = turn.yaw.sin_cos();
    let left = self.left * cos - self.ahead * sin;
    let ahead = self.left * sin + self.ahead * cos;
    let (sin, cos) = turn.pitch.sin_cos();
    let up = self.up * cos + ahead * sin;
    let ahead = ahead * cos - self.up * sin;
    let (left, up) = rolled(left, up, turn.roll);
    Placement {
      origin: self.at(offset),
      left,
      up,
      ahead,
    }
  }
}

/// The axes `left` and `up`, turned about the third one so that the left
/// side rises by `roll` radians.
fn rolled(left: Vec3, up: Vec3, roll: f64) -> (Vec3, Vec3) {
  let (sin, cos) = roll.sin_cos();
  (left * cos + up * sin, up * cos - left * sin)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

  /// Checks that two points are the same but for rounding.
  fn same(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-12, "{a:?} is not {b:?}");
  }

  #[test]
  fn r640_a_piece_stands_as_it_looks() {
    let origin = Vec3::new(5.0, 70.0, -3.0);
    // South: its left side is in the east.
    let south = Vec3::new(0.0, 0.0, 3.0);
    let piece = Placement::facing(origin, south, 0.0, 0.5);
    same(piece.at(Vec3::new(2.0, 4.0, 6.0)), Vec3::new(6.0, 72.0, 0.0));
    // West: its left side is in the south.
    let west = Vec3::new(-1.0, 0.0, 0.0);
    let piece = Placement::facing(origin, west, 0.0, 1.0);
    same(piece.left, Vec3::new(0.0, 0.0, 1.0));
    same(piece.up, Vec3::new(0.0, 1.0, 0.0));
    // With the left side straight up it has its back in the north.
    let piece = Placement::facing(origin, west, FRAC_PI_2, 1.0);
    same(piece.left, Vec3::new(0.0, 1.0, 0.0));
    same(piece.up, Vec3::new(0.0, 0.0, -1.0));
  }

  #[test]
  fn r640_a_piece_that_looks_straight_up_or_down_has_its_axes() {
    for y in [1.0, -1.0] {
      let ahead = Vec3::new(0.0, y, 0.0);
      let piece = Placement::facing(Vec3::ZERO, ahead, 0.0, 1.0);
      same(piece.left, Vec3::new(1.0, 0.0, 0.0));
      same(piece.up, Vec3::new(0.0, 0.0, -y));
      same(piece.left.cross(piece.up), piece.ahead);
    }
  }

  #[test]
  fn r640_each_angle_turns_the_way_that_it_says() {
    let south = Vec3::new(0.0, 0.0, 1.0);
    let body = Placement::facing(Vec3::ZERO, south, 0.0, 1.0);
    let ahead = |turn: Turn| body.turned(Vec3::ZERO, turn).ahead;
    let left = |turn: Turn| body.turned(Vec3::ZERO, turn).left;
    let half = FRAC_PI_4.sin();
    let yaw = Turn {
      yaw: FRAC_PI_4,
      ..Turn::default()
    };
    same(ahead(yaw), Vec3::new(half, 0.0, half));
    same(ahead(Turn::nod(FRAC_PI_4)), Vec3::new(0.0, -half, half));
    let roll = Turn {
      roll: FRAC_PI_4,
      ..Turn::default()
    };
    same(ahead(roll), south);
    same(left(roll), Vec3::new(half, half, 0.0));
  }

  #[test]
  fn r640_a_joint_goes_along_with_what_it_hangs_on() {
    let south = Vec3::new(0.0, 0.0, 1.0);
    let body = Placement::facing(Vec3::ZERO, south, 0.0, 2.0);
    let aside = Turn {
      yaw: FRAC_PI_2,
      ..Turn::default()
    };
    let arm = body.turned(Vec3::new(0.0, 1.0, 0.0), aside);
    let hand = arm.turned(Vec3::new(0.0, 0.0, 3.0), Turn::nod(FRAC_PI_2));
    same(arm.at(Vec3::new(0.0, 0.0, 3.0)), Vec3::new(6.0, 2.0, 0.0));
    same(hand.at(Vec3::new(0.0, 0.0, 1.0)), Vec3::new(6.0, 0.0, 0.0));
  }
}
