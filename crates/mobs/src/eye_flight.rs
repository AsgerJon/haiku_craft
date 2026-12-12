//! EyeFlight: the flight of a thrown eye of ender (design 6.5, R536).
//!
//! The eye rises, drifts toward the door of the nearest Gatehouse for a
//! short flight, then ends: the store turns it into a dropped item that
//! falls and lies where it lands. It never breaks. The design gives only
//! "rises and drifts toward the nearest Gatehouse, then falls and can be
//! picked up again"; every figure of the flight is APPROX.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Vec3};
use haiku_player::Body;
use haiku_world::{FluidMode, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks of the flight before the eye falls (APPROX: the design says
/// "a short flight"). Three seconds.
pub const FLIGHT_TICKS: u32 = 60;

/// The ticks during which the eye rises (APPROX).
pub const RISE_TICKS: u32 = 25;

/// The rise per tick in blocks (APPROX): about three blocks in all.
pub const RISE_SPEED: f64 = 0.12;

/// The drift toward the door per tick in blocks (APPROX): at most about
/// eighteen blocks in all, a rough bearing and no more.
pub const DRIFT_SPEED: f64 = 0.3;

/// How far short of a block the eye stops when it meets one, in blocks
/// (APPROX), so the item that it becomes starts in the open.
const BACK_OFF: f64 = 0.3;

/// The distance to the target below which the eye hovers instead of
/// drifting, in blocks (APPROX).
const ARRIVED: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of one thrown eye in flight: where it drifts to and how long
/// it has flown. Saved with the eye (R536).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EyeFlight {
  /// The x of the door it drifts toward, the middle of the door cell.
  pub target_x: f64,
  /// The z of the door it drifts toward, the middle of the door cell.
  pub target_z: f64,
  /// The ticks flown so far.
  pub ticks: u32,
}

/// What one tick of an eye's flight did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyeStep {
  /// The eye is still in the air.
  Flying,
  /// The flight is over, at the body's place: the store drops the eye as
  /// an item there.
  Landed,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EyeFlight {
  /// The flight of an eye that has just been thrown toward `door`, the
  /// door cell of a Gatehouse (design 6.5).
  pub fn toward(door: BlockPos) -> EyeFlight {
    EyeFlight {
      target_x: f64::from(door.x) + 0.5,
      target_z: f64::from(door.z) + 0.5,
      ticks: 0,
    }
  }

  /// Flies the eye by one tick (design 6.5). It moves up for the first
  /// `RISE_TICKS` and along the line to the door at `DRIFT_SPEED` all the
  /// while, and ends after `FLIGHT_TICKS`, or at once when a block is on
  /// its way, in which case it stops short of the block.
  pub fn tick(&mut self, body: &mut Body, w: &World) -> EyeStep {
    if self.ticks >= FLIGHT_TICKS {
      body.velocity = Vec3::ZERO;
      return EyeStep::Landed;
    }
    self.ticks += 1;
    let dx = self.target_x - body.pos.x;
    let dz = self.target_z - body.pos.z;
    let away = (dx * dx + dz * dz).sqrt();
    let (mx, mz) = if away > ARRIVED {
      let step = DRIFT_SPEED.min(away);
      (dx / away * step, dz / away * step)
    } else {
      (0.0, 0.0)
    };
    let my = if self.ticks <= RISE_TICKS { RISE_SPEED } else { 0.0 };
    let step = Vec3::new(mx, my, mz);
    let from = body.aabb().center();
    if let Some(hit) = w.raycast(from, from + step, FluidMode::Ignore) {
      let back = (hit.point - from).length().min(BACK_OFF);
      let along = if step.length() > 0.0 {
        step * (1.0 / step.length())
      } else {
        Vec3::ZERO
      };
      body.pos = body.pos + (hit.point - from) - along * back;
      body.velocity = Vec3::ZERO;
      return EyeStep::Landed;
    }
    body.prev_pos = body.pos;
    body.pos = body.pos + step;
    body.velocity = step;
    EyeStep::Flying
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r536_the_flight_aims_at_the_middle_of_the_door_cell() {
    let flight = EyeFlight::toward(BlockPos::new(10, 70, -4));
    assert_eq!((flight.target_x, flight.target_z), (10.5, -3.5));
    assert_eq!(flight.ticks, 0);
  }

  #[test]
  fn r536_the_flight_never_reaches_more_than_it_may() {
    // Even a flight with nothing in its way covers a rough bearing only.
    let most = DRIFT_SPEED * f64::from(FLIGHT_TICKS);
    assert!(most < 25.0, "a rough bearing, not a delivery: {most}");
    let high = RISE_SPEED * f64::from(RISE_TICKS);
    assert!(high < 5.0, "it rises a few blocks: {high}");
  }
}
