//! Knockback: how a hit pushes a creature's body (spec 10.4, R546).
//!
//! The rule is the one `Player::knockback` runs for the player, with the
//! direction turned around: the push here points away from the source,
//! where the player's points toward it. The resistance of the victim
//! cuts the strength, the old horizontal motion is halved, the push is
//! added, and a body on the ground rises by the strength up to a cap.
//! The motion is left in `Body::velocity`, which `Body::travel` keeps from
//! tick to tick, so the creature's own walking does not erase it: in the
//! air a creature steers by the air acceleration only, and on the ground
//! the ground friction takes the push down over several ticks.
//!
//! APPROX: the spec gives the hurt's 0.4 away from the source (L4740)
//! and a weapon's strength along the attacker's facing (L4741), but not
//! whether they add or the weapon part replaces the 0.4. A player's
//! melee blow adds them into one push (see `EntityStore::melee`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::Rng;
use haiku_player::Body;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The default strength of a hurt: any hit that is not in the
/// no-knockback group pushes with 0.4, away from the source (L4740).
pub(crate) const HURT_KNOCKBACK: f64 = 0.4;

/// The strength with which a creature is thrown back from the shield that
/// stopped its blow: half of a hurt's (APPROX, R650).
pub(crate) const SHIELD_KNOCKBACK: f64 = 0.5 * HURT_KNOCKBACK;

/// What each level of Punch adds to an arrow's strength: 1 to the
/// knockback value, halved in effect (L4742).
pub(crate) const PUNCH_PER_LEVEL: f64 = 0.5;

/// Share of the horizontal velocity kept after a hit (L4736).
const HALVING: f64 = 0.5;

/// Highest vertical velocity a hit gives on the ground (L4736).
const LIFT_CAP: f64 = 0.4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The horizontal push of `strength` blocks per tick along (`dx`, `dz`).
///
/// A zero direction picks a random one from `rng`, as the description
/// says (L4736). A strength of 0 or less is no push, and draws nothing.
pub(crate) fn along(
  dx: f64,
  dz: f64,
  strength: f64,
  rng: &mut Rng,
) -> (f64, f64) {
  if strength <= 0.0 {
    return (0.0, 0.0);
  }
  let len = dx.hypot(dz);
  if len > 0.0 {
    return (dx / len * strength, dz / len * strength);
  }
  let angle = rng.next_f64() * TAU;
  (angle.cos() * strength, angle.sin() * strength)
}

/// Pushes `body` by `push` (blocks per tick, already pointing away from
/// the source) and lifts it by `lift` when it stands on the ground.
///
/// `resistance` is the victim's knockback resistance, 0 to 1: the push
/// and the lift are multiplied by one minus it, and a resistance of 1 or
/// more refuses the hit altogether (L4736). The horizontal velocity is
/// halved first. On the ground the vertical velocity becomes the smaller
/// of 0.4 and half its value plus the lift; in the air it is kept.
pub(crate) fn knock(
  body: &mut Body,
  push: (f64, f64),
  lift: f64,
  resistance: f64,
) {
  let factor = 1.0 - resistance;
  if factor <= 0.0 {
    return;
  }
  if push.0 == 0.0 && push.1 == 0.0 && lift <= 0.0 {
    return;
  }
  let on_ground = body.on_ground;
  let v = &mut body.velocity;
  v.x = v.x * HALVING + push.0 * factor;
  v.z = v.z * HALVING + push.1 * factor;
  if on_ground {
    v.y = (v.y * HALVING + lift * factor).min(LIFT_CAP);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Vec3;
  use haiku_player::BodyParams;

  fn body(on_ground: bool) -> Body {
    let params = BodyParams {
      width: 0.6,
      height: 1.95,
      eye_height: 1.74,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: false,
      fire_immune: false,
    };
    let mut b = Body::new(Vec3::new(0.0, 64.0, 0.0), params);
    b.on_ground = on_ground;
    b
  }

  #[test]
  fn r546_the_push_halves_the_old_motion_and_adds_the_new() {
    let mut b = body(true);
    b.velocity = Vec3::new(0.2, -0.0784, -0.4);
    knock(&mut b, (0.4, 0.0), 0.4, 0.0);
    assert!((b.velocity.x - 0.5).abs() < 1e-12, "{:?}", b.velocity);
    assert!((b.velocity.z + 0.2).abs() < 1e-12, "{:?}", b.velocity);
    // On the ground: min(0.4, -0.0392 + 0.4) = 0.3608.
    assert!((b.velocity.y - 0.3608).abs() < 1e-12, "{:?}", b.velocity);
  }

  #[test]
  fn r546_the_lift_is_capped_and_only_on_the_ground() {
    let mut ground = body(true);
    knock(&mut ground, (1.0, 0.0), 1.0, 0.0);
    assert_eq!(ground.velocity.y, 0.4, "the cap");
    let mut air = body(false);
    air.velocity.y = -0.3;
    knock(&mut air, (1.0, 0.0), 1.0, 0.0);
    assert_eq!(air.velocity.y, -0.3, "kept in the air");
    assert_eq!(air.velocity.x, 1.0);
  }

  #[test]
  fn r546_resistance_cuts_the_push_and_one_refuses_it() {
    let mut half = body(true);
    knock(&mut half, (0.4, 0.0), 0.4, 0.5);
    assert!((half.velocity.x - 0.2).abs() < 1e-12);
    assert!((half.velocity.y - 0.2).abs() < 1e-12);
    let mut immune = body(true);
    knock(&mut immune, (0.4, 0.0), 0.4, 1.0);
    assert_eq!(immune.velocity, Vec3::ZERO);
  }

  #[test]
  fn r546_a_zero_direction_picks_a_random_one_of_full_strength() {
    let mut rng = Rng::new(5);
    let (x, z) = along(0.0, 0.0, 0.4, &mut rng);
    assert!((x.hypot(z) - 0.4).abs() < 1e-12);
    let (x, z) = along(3.0, 4.0, 1.0, &mut rng);
    assert!((x - 0.6).abs() < 1e-12 && (z - 0.8).abs() < 1e-12);
    assert_eq!(along(1.0, 0.0, 0.0, &mut rng), (0.0, 0.0));
  }
}
