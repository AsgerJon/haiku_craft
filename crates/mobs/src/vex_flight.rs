//! VexFlight: how a vex moves, through any block (R540).
//!
//! A vex does not collide with blocks, so `Body::travel` is not used for
//! it. Its move is a plain step of the feet by the wanted velocity, held
//! to two limits: the world's height, and the loaded chunks. The vex
//! never ends below the lowest layer, nor so high that its box leaves
//! the top of the dimension, and it never steps into a column whose chunk
//! is not loaded (it stays where it was in that direction instead).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Vec3};
use haiku_player::Body;
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of a knock that is left after each tick (APPROX: the
/// description gives no knockback for flyers; the figure is the usual
/// drag of a body in the air).
const KNOCK_DRAG: f64 = 0.6;

/// A knock below this speed, in blocks per tick, is dropped (APPROX).
const KNOCK_FLOOR: f64 = 0.003;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The movement rules of the vex, as pure functions of a body and the
/// world (R540). It has no state: the vex's goal lives in its `Mob`.
#[derive(Clone, Copy, Debug)]
pub struct VexFlight;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VexFlight {
  /// Moves `body` one tick by `wish`, the velocity the vex wants in
  /// blocks per tick, plus whatever knock the body still carries.
  ///
  /// The move ignores every block. It is then held inside the world: the
  /// feet stay at or above the lowest layer, the top of the box stays at
  /// or below the top of the dimension, and a step into a column whose
  /// chunk is not loaded is not taken (the horizontal part of the step is
  /// dropped, the vertical part stays).
  ///
  /// # Panics
  ///
  /// When `wish` or the body's position is not finite.
  pub fn step(body: &mut Body, world: &World, wish: Vec3) {
    assert!(
      wish.x.is_finite() && wish.y.is_finite() && wish.z.is_finite(),
      "vex wish {wish:?} is not finite"
    );
    assert!(
      body.pos.x.is_finite()
        && body.pos.y.is_finite()
        && body.pos.z.is_finite(),
      "vex position {:?} is not finite",
      body.pos
    );
    body.prev_pos = body.pos;
    let target = body.pos + wish + body.velocity;
    body.velocity = body.velocity * KNOCK_DRAG;
    if body.velocity.length() < KNOCK_FLOOR {
      body.velocity = Vec3::ZERO;
    }
    body.pos = Self::keep(world, body.pos, target, body.params.height);
    body.on_ground = false;
    body.horizontal_collision = false;
    body.fall_distance = 0.0;
  }

  /// The place a vex of `height` blocks may take when it wants to go
  /// from `from` to `to`: the height of `to` held to the dimension, and
  /// its column only when that column's chunk is loaded.
  ///
  /// # Panics
  ///
  /// When `height` is not positive.
  pub fn keep(world: &World, from: Vec3, to: Vec3, height: f64) -> Vec3 {
    assert!(height > 0.0, "a vex box needs a positive height");
    let heights = world.dimension.heights;
    let low = f64::from(heights.min_y);
    let high = f64::from(heights.max_y() + 1) - height;
    let y = to.y.clamp(low, high);
    let column = BlockPos::containing(Vec3::new(to.x, y, to.z));
    if world.chunk(column.chunk()).is_some() {
      Vec3::new(to.x, y, to.z)
    } else {
      Vec3::new(from.x, y, from.z)
    }
  }

  /// The velocity that carries a vex from `from` toward `to` at `speed`
  /// blocks per tick, without overshooting: it is the whole gap when the
  /// gap is shorter than one step, and zero when the two are one point.
  pub fn toward(from: Vec3, to: Vec3, speed: f64) -> Vec3 {
    let gap = to - from;
    let length = gap.length();
    if length <= f64::EPSILON {
      Vec3::ZERO
    } else if length <= speed {
      gap
    } else {
      gap * (speed / length)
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
  fn r540_toward_does_not_overshoot() {
    let from = Vec3::new(0.0, 0.0, 0.0);
    let to = Vec3::new(0.1, 0.0, 0.0);
    assert_eq!(VexFlight::toward(from, to, 0.3), to - from);
    let far = Vec3::new(3.0, 4.0, 0.0);
    let step = VexFlight::toward(from, far, 0.5);
    assert!((step.length() - 0.5).abs() < 1e-12);
    assert_eq!(VexFlight::toward(from, from, 0.5), Vec3::ZERO);
  }
}
