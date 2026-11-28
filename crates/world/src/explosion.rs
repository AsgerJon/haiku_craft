//! Explosion: a blast to plan and apply (Spec 5.6.1, 5.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ExplosionInteraction;
use haiku_content::DamageSource;
use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A blast: centre, power, fire, block mode, and damage source.
#[derive(Clone, Debug, PartialEq)]
pub struct Explosion {
  /// The centre point.
  pub center: Vec3,
  /// The power R (TNT 4, creeper 3; Spec 5.6.1).
  pub radius: f32,
  /// Whether destroyed cells may catch fire (Spec 5.6.2 step 5).
  pub fire: bool,
  /// What happens to blocks.
  pub interaction: ExplosionInteraction,
  /// `Explosion` or `PlayerExplosion`, with the attacker for the
  /// difficulty scaling of Spec 10.1.1.
  pub source: DamageSource,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::DamageType;

  #[test]
  fn explosions_compare_by_value() {
    let e = Explosion {
      center: Vec3::new(0.5, 64.0625, 0.5),
      radius: 4.0,
      fire: false,
      interaction: ExplosionInteraction::Destroy,
      source: DamageSource::new(DamageType::Explosion),
    };
    assert_eq!(e.clone(), e);
  }
}
