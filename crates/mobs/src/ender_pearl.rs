//! EnderPearl: a thrown ender pearl that teleports the thrower to the point
//! where it lands (Spec 8.x, L3843). Its flight follows the arrow's ray
//! step: a block on the way stops it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_player::{Body, BodyParams};
use haiku_world::{FluidMode, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The downward pull per tick of a thrown pearl (L3843).
pub const GRAVITY: f64 = 0.03;

/// The air drag per tick of a thrown pearl (APPROX: the spec gives the drag
/// of the snowball row, L3844, and no drag for the pearl itself).
const AIR_DRAG: f64 = 0.99;

/// The most ticks a pearl flies before it is removed (APPROX, own).
pub const MAX_FLIGHT: u32 = 600;

/// The side of a pearl's box in blocks (APPROX, own).
const PEARL_SIZE: f64 = 0.25;

/// The fall damage on arrival (L3843).
pub const ARRIVAL_DAMAGE: f32 = 5.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A thrown ender pearl in flight.
#[derive(Clone, Debug, PartialEq)]
pub struct EnderPearl {
  /// The ticks flown so far.
  pub flight: u32,
}

/// What one tick of a pearl's flight did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PearlStep {
  /// The pearl is still in the air.
  Flying,
  /// The pearl stopped against a block, at this point.
  Landed(Vec3),
  /// The pearl ran out of flight without landing.
  Expired,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EnderPearl {
  /// A pearl that has just been thrown.
  pub fn thrown() -> EnderPearl {
    EnderPearl { flight: 0 }
  }

  /// A pearl that has flown `flight` ticks, as a saved one comes back.
  pub fn resumed(flight: u32) -> EnderPearl {
    EnderPearl { flight }
  }

  /// The body of a pearl: a small box that falls under its gravity.
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: PEARL_SIZE,
      height: PEARL_SIZE,
      eye_height: 0.0,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: false,
    }
  }

  /// Flies the pearl by one tick. A block on the way stops it at the hit
  /// point. Otherwise it moves, drags, and falls.
  pub fn tick(&mut self, body: &mut Body, w: &World) -> PearlStep {
    if self.flight >= MAX_FLIGHT {
      return PearlStep::Expired;
    }
    self.flight += 1;
    let from = body.aabb().center();
    let velocity = body.velocity;
    let to = from + velocity;
    if let Some(hit) = w.raycast(from, to, FluidMode::Ignore) {
      body.pos = body.pos + (hit.point - from);
      body.velocity = Vec3::ZERO;
      return PearlStep::Landed(hit.point);
    }
    body.prev_pos = body.pos;
    body.pos = body.pos + velocity;
    let v = velocity * AIR_DRAG;
    body.velocity = Vec3::new(v.x, v.y - GRAVITY, v.z);
    PearlStep::Flying
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_resumed_pearl_keeps_its_flight() {
    assert_eq!(EnderPearl::resumed(7).flight, 7);
    assert_eq!(EnderPearl::thrown().flight, 0);
  }

  #[test]
  fn the_pearl_gravity_is_the_spec_value() {
    assert_eq!(EnderPearl::body_params().gravity, 0.03);
  }
}
