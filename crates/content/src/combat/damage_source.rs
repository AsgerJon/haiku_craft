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
  /// Whether a creature caused it that nobody knows any more: its arrow was
  /// saved, and the ids of creatures are not (R690).
  pub nameless_creature: bool,
  /// Whether the enchantments of worn armour do nothing against it, for the
  /// blast of a crystal of the dragon (R703).
  pub past_enchantments: bool,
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
      nameless_creature: false,
      past_enchantments: false,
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

  /// The source as that of a creature that is not known any more. The
  /// difficulty counts for it as for one that is (R690).
  pub fn of_nameless_creature(self) -> DamageSource {
    DamageSource {
      nameless_creature: true,
      ..self
    }
  }

  /// The source against which Protection and its kin do nothing either, so
  /// that of all he has only Resistance helps him, if its type goes past
  /// armour (the owner on the blast of a crystal; R703).
  pub fn past_enchantments(self) -> DamageSource {
    DamageSource {
      past_enchantments: true,
      ..self
    }
  }

  /// Whether a player victim's damage scales with difficulty
  /// (Spec 9.2.3, 10.1.1).
  ///
  /// # Panics
  ///
  /// When the damage type table has no row for the kind.
  pub fn scales_with_difficulty(&self) -> bool {
    match self.kind.scaling() {
      DamageScaling::Never => false,
      DamageScaling::Always => true,
      DamageScaling::WhenCausedByLivingNonPlayer => {
        self.nameless_creature
          || (self.attacker.is_some() && !self.attacker_is_player)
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
  fn r690_a_mob_arrow_scales_with_difficulty_also_without_its_archer() {
    // [L4623]: an arrow scales when a living non-player caused it.
    let arrow = DamageSource::new(DamageType::Arrow);
    let known = arrow.by(EntityId(3), false);
    assert!(known.scales_with_difficulty());
    // Its archer is not known any more after a save (bow document, 8).
    let loaded = arrow.of_nameless_creature();
    assert!(loaded.scales_with_difficulty());
    assert_eq!(loaded.attacker, None);
    assert!(!arrow.by(EntityId::PLAYER, true).scales_with_difficulty());
  }

  #[test]
  fn a_source_without_attacker_does_not_scale() {
    let arrow = DamageSource::new(DamageType::Arrow);
    assert!(!arrow.scales_with_difficulty());
    assert!(!arrow.past_enchantments);
  }

  #[test]
  fn r703_magic_that_nobody_cast_knows_no_difficulty() {
    let blast = DamageSource::new(DamageType::Magic).past_enchantments();
    assert!(blast.past_enchantments && blast.kind.ignores_armor());
    assert!(!blast.scales_with_difficulty());
    assert!(!blast.kind.bypasses_effects(), "Resistance helps");
  }
}
