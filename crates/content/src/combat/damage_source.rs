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
        self.attacker.is_some() && !self.attacker_is_player
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
