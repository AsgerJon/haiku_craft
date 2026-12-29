//! DragonHang: which joint a point of the rest pose of the dragon hangs on
//! (docs/dragon_design.md, 23.4; R649).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::dragon_joints::{LEG, LEGS, SPINE_STEPS, WING, WINGS, WING_REACH};
use crate::dragon_numbers::soft;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The parts of a leg, from the body to its end as 0 to 1, over which it
/// goes from one joint to the next: at hip, knee and foot (APPROX, R649).
const BENDS: [(f64, f64); 3] = [(0.0, 0.3), (0.3, 0.5), (0.5, 0.7)];

/// What rounding may take from a whole number (structural).
const ROUNDING: f64 = 1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a point hangs on. All of it is the left side of a pair: the right
/// one is a mirror image (`DragonPoint::mirrored`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DragonHang {
  /// One joint alone.
  Joint(usize),
  /// The spine at this place, of which the point is a part: it bends with
  /// it (`dragon_spine.rs`).
  Spine(f64),
  /// The spine at this place, on which the point is part of something stiff
  /// that is measured from there.
  Bead(f64),
  /// The left wing, as far out as the point lies to the left.
  Wing,
  /// The left hind leg, at this share of the way from the body to its end.
  Leg(f64),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonHang {
  /// The joint of the point `rest` of the rest pose, its share to the next
  /// one, and its place there.
  pub(crate) fn place(self, rest: Vec3) -> (usize, f64, Vec3) {
    let at = |joint: f64| {
      let whole = (joint + ROUNDING).floor();
      (whole as usize, (joint - whole).max(0.0))
    };
    let spine = |x: f64| at((x - 1.0) * SPINE_STEPS as f64);
    match self {
      DragonHang::Joint(joint) => (joint, 0.0, rest),
      DragonHang::Spine(x) => {
        let (joint, share) = spine(x);
        (joint, share, Vec3::new(rest.x, rest.y, 0.0))
      }
      DragonHang::Bead(x) => {
        let (joint, share) = spine(x);
        (joint, share, rest)
      }
      DragonHang::Wing => {
        let out = (rest.x / WING_REACH).clamp(0.0, (WING - 1) as f64);
        let (joint, share) = at(out);
        let over = rest.x - out * WING_REACH;
        let place = Vec3::new(over, rest.y, rest.z);
        (WINGS + WING + joint, share, place)
      }
      DragonHang::Leg(share) => {
        let bends = BENDS.iter().map(|(from, to)| soft(*from, *to, share));
        let (joint, share) = at(bends.sum());
        (LEGS + LEG + joint, share, rest)
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r649_a_point_hangs_between_two_joints() {
    let rest = Vec3::new(2.0, 0.5, -7.0);
    let (joint, share, place) = DragonHang::Spine(3.5).place(rest);
    assert_eq!((joint, place), (7, Vec3::new(2.0, 0.5, 0.0)));
    assert!((share - 0.5).abs() < 1e-9);
    assert_eq!(DragonHang::Bead(4.0).place(rest), (9, 0.0, rest));
    assert_eq!(DragonHang::Joint(5).place(rest), (5, 0.0, rest));
    // The tip of a wing is on its last joint, and beyond it too.
    let tip = Vec3::new(13.1, 0.0, 0.0);
    let (joint, share, _) = DragonHang::Wing.place(tip);
    assert!(joint as f64 + share > (LEGS - 1) as f64 - 1e-6);
    let (joint, _, place) = DragonHang::Wing.place(tip * 1.1);
    assert_eq!(joint, LEGS - 1);
    assert!((place.x - 1.31).abs() < 1e-9);
    assert_eq!(DragonHang::Leg(0.0).place(rest).0, LEGS + LEG);
    assert_eq!(DragonHang::Leg(1.0).place(rest).0, LEGS + 2 * LEG - 1);
  }
}
