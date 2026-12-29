//! Signs (Spec 4.4.5 (L1667); R374): the placement states of the standing
//! and hanging signs. A sign's text is kept in its block entity and edited
//! on the sign screen (R424), and glow ink makes it glow (R668). Its dye and
//! its wax stay gaps (R374).
//!
//! - Rotation: a standing sign takes one of 16 steps from the placer's yaw
//!   (APPROX, R374: L1667 gives the range, not the rule).
//! - Attached: a ceiling hanging sign is attached when a solid face of a
//!   horizontal neighbour touches it (APPROX, R374). Its chains are not
//!   drawn (gap, R374), so this changes the state only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_updates::solid_face;
use crate::World;
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Steps of a standing sign's rotation in a full turn (L1520, L1667).
const STEPS: f64 = 16.0;

/// Degrees of one rotation step (L1520): a full turn over 16 steps.
const STEP_DEGREES: f64 = 360.0 / STEPS;

/// The horizontal sides a ceiling hanging sign may attach to (R374).
const SIDES: [Direction; 4] = [
  Direction::North,
  Direction::East,
  Direction::South,
  Direction::West,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The rotation step of a standing sign placed by a player at `yaw_deg`.
///
/// The step is 22.5 degrees, rounded to the nearest, and yaw 180, which
/// faces north, is step 0 (APPROX, R374). The steps wrap, so yaw -180 and
/// 540 give step 0 too.
///
/// # Panics
///
/// When `yaw_deg` is not finite.
pub(crate) fn rotation_for_yaw(yaw_deg: f32) -> u8 {
  assert!(yaw_deg.is_finite(), "yaw {yaw_deg} is not finite");
  let steps = (f64::from(yaw_deg) + 180.0) / STEP_DEGREES + 0.5;
  steps.floor().rem_euclid(STEPS) as u8
}

/// Whether a ceiling hanging sign at `pos` is attached: a solid face of a
/// horizontal neighbour faces its cell (APPROX, R374).
pub(crate) fn hanging_attached(w: &World, pos: BlockPos) -> bool {
  SIDES
    .iter()
    .any(|&d| solid_face(w, pos.offset(d), d.opposite()))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use haiku_content::{BlockKind, RockKind};

  #[test]
  fn r374_the_yaw_gives_one_of_sixteen_steps() {
    assert_eq!(rotation_for_yaw(0.0), 8, "south is step 8 (APPROX)");
    assert_eq!(rotation_for_yaw(180.0), 0, "north is step 0 (APPROX)");
    assert_eq!(rotation_for_yaw(90.0), 12, "west is step 12 (APPROX)");
    assert_eq!(rotation_for_yaw(-180.0), 0, "a wrapped yaw is the same");
    assert_eq!(rotation_for_yaw(540.0), 0, "a yaw past a turn wraps");
  }

  #[test]
  fn r374_a_hanging_sign_is_attached_beside_a_solid_face() {
    let mut w = flat_world();
    let p = BlockPos::new(2, SURFACE + 3, 2);
    assert!(!hanging_attached(&w, p), "no neighbour is solid");
    let east = p.offset(Direction::East);
    put_kind(&mut w, east, BlockKind::Rock(RockKind::Stone));
    assert!(hanging_attached(&w, p), "a solid east face touches it");
  }
}
