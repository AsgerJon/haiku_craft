//! ArcherPose: how the arms of a creature hold its bow while it aims (bow
//! document, 11; R691).
//!
//! The arm with the bow points along the line of the shot, and the other
//! hand is at the string, which it draws back in the stages of the bow. All
//! angles of that hand are our own fit to the pictures of a drawn bow
//! (APPROX): with them it is within a tenth of a block of the end of the
//! arrow.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::Vec3;
use haiku_mobs::{BowStage, Mob};

use crate::entity_model::{place, BIPED_LEFT_ARM, BIPED_RIGHT_ARM};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of the tilt of the bow by which the hand at the string goes
/// along with it: that hand is nearer to the shoulder.
const STRING_TILT: f64 = 0.4;

/// The pitch of an arm that points straight ahead, in radians (R511).
const AHEAD: f64 = -std::f64::consts::FRAC_PI_2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The feet, the yaw and the roll with which a part of a model is drawn, as
/// `place` takes them.
pub(crate) type Stance = (Vec3, f64, f64);

/// The pose of the two arms of a creature that aims with a bow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ArcherPose {
  /// The box of the arm that holds the bow.
  pub(crate) bow_arm: usize,
  /// The box of the arm at the string.
  pub(crate) string_arm: usize,
  /// How far that arm is turned across the chest, in radians of yaw.
  pub(crate) turn: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArcherPose {
  /// The pose of `mob`, or `None` when it does not aim: its arms hang then.
  pub(crate) fn of(mob: &Mob, content: &Content) -> Option<ArcherPose> {
    let turn: f64 = match mob.bow_stage(content)? {
      BowStage::Rest => 50.0,
      BowStage::Slight => 60.0,
      BowStage::Half => 65.0,
      BowStage::Full => 73.0,
    };
    let turn = turn.to_radians();
    Some(if mob.equipment().left_handed() {
      ArcherPose {
        bow_arm: BIPED_LEFT_ARM,
        string_arm: BIPED_RIGHT_ARM,
        turn: -turn,
      }
    } else {
      ArcherPose {
        bow_arm: BIPED_RIGHT_ARM,
        string_arm: BIPED_LEFT_ARM,
        turn,
      }
    })
  }

  /// The pitches of the arm with the bow and of the arm at the string, for a
  /// shot that is tilted by `tilt` radians, below 0 for one that goes up.
  pub(crate) fn pitches(tilt: f64) -> (f64, f64) {
    (AHEAD + tilt, AHEAD + STRING_TILT * tilt)
  }

  /// The stance of the box `part`, which turns about `pivot`, in a model
  /// that stands as `stance` has it: the arm at the string is turned about
  /// the upright line through its shoulder, and every other box stands as
  /// the model does.
  pub(crate) fn stance_of(
    pose: Option<ArcherPose>,
    stance: Stance,
    part: usize,
    pivot: Vec3,
  ) -> Stance {
    let Some(pose) = pose.filter(|pose| pose.string_arm == part) else {
      return stance;
    };
    let (feet, yaw, roll) = stance;
    let turned = yaw + pose.turn;
    let shoulder =
      |yaw: f64| place(Vec3::ZERO, yaw, roll, pivot, pivot, 0.0);
    (feet + shoulder(yaw) - shoulder(turned), turned, roll)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r691_only_the_arm_at_the_string_is_turned_and_keeps_its_shoulder() {
    let pose = ArcherPose {
      bow_arm: BIPED_RIGHT_ARM,
      string_arm: BIPED_LEFT_ARM,
      turn: 1.1,
    };
    let stance = (Vec3::new(3.0, 64.0, -2.0), 0.7, 0.0);
    let pivot = Vec3::new(0.3, 1.4, 0.0);
    let of = |part| ArcherPose::stance_of(Some(pose), stance, part, pivot);
    assert_eq!(of(BIPED_RIGHT_ARM), stance);
    let none = ArcherPose::stance_of(None, stance, BIPED_LEFT_ARM, pivot);
    assert_eq!(none, stance);
    let (feet, yaw, roll) = of(BIPED_LEFT_ARM);
    assert!((yaw - 1.8).abs() < 1e-12);
    let before = place(stance.0, stance.1, stance.2, pivot, pivot, 0.0);
    let after = place(feet, yaw, roll, pivot, pivot, 0.0);
    assert!((before - after).length() < 1e-12, "{before:?} {after:?}");
  }
}
