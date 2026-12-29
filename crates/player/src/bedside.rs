//! Bedside: how a player looked at his bed when he lay down (R685).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, Vec3};
use haiku_world::World;

use crate::bed_view::over_the_pillow;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The places on the way to the bed that are looked at for a wall.
const STEPS: u32 = 16;

/// Half the side of the small box that stands for the eye there, in blocks:
/// a little more than the near plane of the camera, 0.05, so that no wall is
/// looked into from inside.
const EYE_HALF: f64 = 0.08;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the eye of a player was, and which way he looked, in the moment in
/// which he lay down. The view goes on from there to his pillow
/// (`BedView`). The rules read none of it, and it is not saved: one whose
/// world was opened while he lay in bed lies there already.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bedside {
  /// The eye, in world blocks.
  pub(crate) eye: Vec3,
  /// The yaw and the pitch of the look, in degrees.
  pub(crate) look: (f32, f32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Bedside {
  /// The view that came from the eye `eye` with the look `look`, of one who
  /// now lies at `lies` on his mattress with his feet along the yaw
  /// `along`.
  ///
  /// Where a wall stands between the two, as when he reached the bed round a
  /// corner, the way begins behind the last of it, or it would lead through
  /// the stone.
  pub(crate) fn new(
    eye: Vec3,
    look: (f32, f32),
    (lies, along): (Vec3, f32),
    w: &World,
  ) -> Bedside {
    let over = over_the_pillow(lies, along);
    let half = Vec3::new(EYE_HALF, EYE_HALF, EYE_HALF);
    // The parts of the way back from the pillow that are free, one after
    // the other.
    let free = (1..=STEPS)
      .map(|step| f64::from(step) / f64::from(STEPS))
      .take_while(|&part| {
        let at = over.lerp(eye, part);
        !w.is_in_wall(Aabb::new(at - half, at + half))
      })
      .last()
      .unwrap_or(0.0);
    Bedside {
      eye: over.lerp(eye, free),
      look,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
