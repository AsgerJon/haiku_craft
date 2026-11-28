//! KillContext: how a mob died, for the loot and experience rules.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DamageSource;

use crate::mob::Mob;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a mob died (Spec 8.6.1, 8.6.3).
///
/// `by_player` holds when a player made the killing blow or hurt the
/// mob within the credit window. `on_fire` holds when the mob was
/// burning at its death. Internal: the store builds it at each death.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KillContext {
  /// Whether a player gets the credit for the death.
  pub(crate) by_player: bool,
  /// Whether the mob was burning when it died.
  pub(crate) on_fire: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl KillContext {
  /// The context of the killing blow `src` on `mob`.
  ///
  /// Call it after `Mob::hurt` has recorded the blow, so the player's
  /// credit window already includes it. `on_fire` is the burning state
  /// of the mob's body at its death.
  pub(crate) fn of(
    mob: &Mob,
    src: &DamageSource,
    on_fire: bool,
  ) -> KillContext {
    let by_player = src.attacker_is_player || mob.last_player_hit > 0;
    KillContext { by_player, on_fire }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, DamageType};
  use haiku_core::{EntityId, Rng};

  fn zombie() -> Mob {
    let mut rng = Rng::new(1);
    Mob::new(haiku_content::MobKind::Zombie, Content::get(), &mut rng)
  }

  #[test]
  fn environment_death_is_not_credited_to_a_player() {
    let src = DamageSource::new(DamageType::Starve);
    let mut mob = zombie();
    assert!(!KillContext::of(&mob, &src, false).by_player);
    mob.last_player_hit = 1;
    assert!(KillContext::of(&mob, &src, false).by_player);
  }

  #[test]
  fn a_player_blow_credits_the_player() {
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let kill = KillContext::of(&zombie(), &src, true);
    assert!(kill.by_player);
    assert!(kill.on_fire);
  }
}
