//! PrimedTnt: lit TNT that counts down and explodes (Spec 8.10.3,
//! 5.6.2, 5.6.4).
//!
//! `primed` makes the entity with its fuse, and `launch_velocity` gives
//! the starting motion. `tick` returns the explosion when the fuse ends;
//! the store removes the entity and runs the blast. The blast formulas
//! of Spec 5.6.2 step 3 are associated functions here, so the store
//! applies them to every entity in range. TNT carries no owner, so its
//! explosion keeps the plain damage type (absent, R95).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{DamageSource, DamageType};
use haiku_core::{Rng, Vec3};
use haiku_player::{Body, BodyParams};
use haiku_world::{Explosion, ExplosionInteraction, World};

use crate::item_entity::step_fall;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Fuse of a lit TNT, in ticks (L3824).
pub const FUSE_TICKS: i32 = 80;

/// Explosion power of TNT, which is also its radius (L3824).
pub const POWER: f32 = 4.0;

/// Gravity per tick, in blocks per tick squared (L2114).
const GRAVITY: f64 = 0.04;

/// Air drag per tick (L2114).
const AIR_DRAG: f64 = 0.98;

/// Velocity multiplier on the ground, per axis, bouncing the y axis
/// (L2114).
const GROUND_SCALE: Vec3 = Vec3::new(0.7, -0.5, 0.7);

/// Upward launch speed when lit, in blocks per tick (L2114).
const LAUNCH_UP: f64 = 0.2;

/// Largest random sideways launch speed per axis (L2114).
const LAUNCH_SIDE: f64 = 0.02;

/// Height above the base where the blast is centred (L2115).
const CENTRE_RISE: f64 = 0.0625;

/// Width and height of the TNT box, in blocks (R97).
const TNT_SIZE: f64 = 0.98;

/// Eye height of the TNT, in blocks (R97).
const TNT_EYE: f64 = 0.49;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A lit TNT entity with `fuse` ticks left and blast `power`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrimedTnt {
  /// Ticks until the explosion (L3824).
  pub fuse: i32,
  /// Explosion power, also the blast radius (L3824).
  pub power: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PrimedTnt {
  /// A lit TNT with `fuse` ticks left and the TNT power.
  pub fn new(fuse: i32) -> PrimedTnt {
    PrimedTnt { fuse, power: POWER }
  }

  /// A newly lit TNT: the default fuse, or a chain fuse when `chained`
  /// (L2116, L3824).
  pub fn primed(chained: bool, rng: &mut Rng) -> PrimedTnt {
    let fuse = if chained {
      PrimedTnt::chain_fuse(rng)
    } else {
      FUSE_TICKS
    };
    PrimedTnt::new(fuse)
  }

  /// The body parameters of a primed TNT (R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: TNT_SIZE,
      height: TNT_SIZE,
      eye_height: TNT_EYE,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: false,
      fire_immune: false,
    }
  }

  /// A random fuse for a TNT set off by a blast (L2116).
  ///
  /// It is `FUSE_TICKS / 8` plus a uniform value below `FUSE_TICKS / 4`,
  /// so a default-fuse chain gives 10 to 29 ticks.
  pub fn chain_fuse(rng: &mut Rng) -> i32 {
    let spread = (FUSE_TICKS / 4) as u32;
    rng.below(spread) as i32 + FUSE_TICKS / 8
  }

  /// The starting velocity of a lit TNT (L2114).
  ///
  /// It rises by `LAUNCH_UP` and moves sideways by up to `LAUNCH_SIDE`
  /// on each horizontal axis, uniformly (the spread is ours, R97).
  pub fn launch_velocity(rng: &mut Rng) -> Vec3 {
    let x = (2.0 * rng.next_f64() - 1.0) * LAUNCH_SIDE;
    let z = (2.0 * rng.next_f64() - 1.0) * LAUNCH_SIDE;
    Vec3::new(x, LAUNCH_UP, z)
  }

  /// The distance ratio of an entity in a blast (L2094).
  ///
  /// It is `distance / (2 * radius)`, so 1 is the edge of the 2R reach.
  pub fn blast_ratio(distance: f64, radius: f64) -> f64 {
    distance / (2.0 * radius)
  }

  /// The damage an entity takes from a blast (L2095).
  ///
  /// With `impact = (1 - ratio) * exposure`, the damage is
  /// `floor((impact^2 + impact) / 2 * 7 * (2 * radius) + 1)`.
  pub fn blast_damage(ratio: f64, exposure: f64, radius: f64) -> f32 {
    let impact = (1.0 - ratio) * exposure;
    let raw = (impact * impact + impact) / 2.0 * 7.0 * 2.0 * radius + 1.0;
    raw.floor() as f32
  }

  /// The knockback an entity takes from a blast (L2096).
  ///
  /// It is `(1 - ratio) * exposure * (1 - resistance)`; the damage
  /// calculator multiplier is 1 by default.
  pub fn blast_knockback(ratio: f64, exposure: f64, resistance: f64) -> f64 {
    (1.0 - ratio) * exposure * (1.0 - resistance)
  }

  /// Takes one tick of the TNT and returns the explosion when the fuse
  /// ends.
  ///
  /// The body falls with gravity and bounces on the ground (L2114). The
  /// blast is centred `CENTRE_RISE` above the base (L2115). The store
  /// removes the entity whenever this returns `Some`.
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    w: &World,
  ) -> Option<Explosion> {
    step_fall(body, w, GRAVITY, AIR_DRAG, GROUND_SCALE);
    self.fuse -= 1;
    if self.fuse > 0 {
      return None;
    }
    let base = body.pos;
    let center = Vec3::new(base.x, base.y + CENTRE_RISE, base.z);
    let interaction = if w.rules.tnt_explosion_decay {
      ExplosionInteraction::DestroyWithDecay
    } else {
      ExplosionInteraction::Destroy
    };
    Some(Explosion {
      center,
      radius: self.power,
      fire: false,
      interaction,
      source: DamageSource::new(DamageType::Explosion),
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Rng;

  use super::PrimedTnt;

  #[test]
  fn blast_damage_at_the_centre_matches_the_formula() {
    assert_eq!(PrimedTnt::blast_damage(0.0, 1.0, 4.0), 57.0);
  }

  #[test]
  fn blast_damage_is_one_without_exposure() {
    assert_eq!(PrimedTnt::blast_damage(0.5, 0.0, 4.0), 1.0);
  }

  #[test]
  fn blast_knockback_scales_with_distance() {
    let k = PrimedTnt::blast_knockback(0.5, 1.0, 0.0);
    assert!((k - 0.5).abs() < 1e-12);
  }

  #[test]
  fn chain_fuse_stays_between_ten_and_twenty_nine() {
    let mut rng = Rng::new(7);
    for _ in 0..500 {
      let fuse = PrimedTnt::chain_fuse(&mut rng);
      assert!((10..=29).contains(&fuse));
    }
  }
}
