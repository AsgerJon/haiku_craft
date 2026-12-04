//! DamageSource: one instance of harm (Spec 10.1, 10.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};

use crate::{DamageScaling, DamageType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A damage type with the entities and place that caused it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DamageSource {
  /// The damage type.
  pub kind: DamageType,
  /// The entity credited with the harm.
  pub attacker: Option<EntityId>,
  /// Whether the attacker is the player.
  pub attacker_is_player: bool,
  /// The entity that touched the victim (an arrow).
  pub direct: Option<EntityId>,
  /// Where the harm came from.
  pub position: Option<Vec3>,
  /// Whether the difficulty is already applied to the amount, so the
  /// difficulty rule must not scale it again (Spec 6.3).
  pub difficulty_applied: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DamageSource {
  /// A source of `kind` without attacker or position.
  pub fn new(kind: DamageType) -> DamageSource {
    DamageSource {
      kind,
      attacker: None,
      attacker_is_player: false,
      direct: None,
      position: None,
      difficulty_applied: false,
    }
  }

  /// The source credited to `attacker`.
  pub fn by(self, attacker: EntityId, is_player: bool) -> DamageSource {
    DamageSource {
      attacker: Some(attacker),
      attacker_is_player: is_player,
      ..self
    }
  }

  /// The source delivered through `direct` (a projectile).
  pub fn through(self, direct: EntityId) -> DamageSource {
    DamageSource {
      direct: Some(direct),
      ..self
    }
  }

  /// The source located at `p`.
  pub fn at(self, p: Vec3) -> DamageSource {
    DamageSource {
      position: Some(p),
      ..self
    }
  }

  /// The source whose amount already has the difficulty applied, so the
  /// difficulty rule does not scale it again. A skeleton rolls its arrow
  /// damage for each difficulty (Spec 6.3).
  pub fn difficulty_applied(self) -> DamageSource {
    DamageSource {
      difficulty_applied: true,
      ..self
    }
  }

  /// Whether a player victim's damage scales with difficulty
  /// (Spec 9.2.3, 10.1.1). An amount that already has the difficulty
  /// applied is never scaled again (Spec 6.3).
  ///
  /// # Panics
  ///
  /// When the damage type table has no row for the kind.
  pub fn scales_with_difficulty(&self) -> bool {
    if self.difficulty_applied {
      return false;
    }
    match self.kind.scaling() {
      DamageScaling::Never => false,
      DamageScaling::Always => true,
      DamageScaling::WhenCausedByLivingNonPlayer => {
        self.attacker.is_some() && !self.attacker_is_player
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
  fn a_mob_arrow_scales_with_difficulty_unless_it_is_applied() {
    // [L4623]: an arrow scales when a living non-player caused it.
    let arrow = DamageSource::new(DamageType::Arrow).by(EntityId(3), false);
    assert!(arrow.scales_with_difficulty());
    // Spec 6.3: a rolled arrow damage is final, so it is not scaled.
    let rolled = arrow.difficulty_applied();
    assert!(!rolled.scales_with_difficulty());
    assert!(rolled.difficulty_applied);
  }

  #[test]
  fn a_source_without_attacker_does_not_scale() {
    let arrow = DamageSource::new(DamageType::Arrow);
    assert!(!arrow.scales_with_difficulty());
    assert!(!arrow.difficulty_applied);
  }
}
