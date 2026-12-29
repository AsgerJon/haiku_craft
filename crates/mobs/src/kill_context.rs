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
/// burning at its death. `looting` is the Looting level of the weapon of
/// the killing blow, and `charged_blast` holds when a charged creeper's
/// explosion killed the mob (four-creatures spec 3.6, 7.5, 8.5; R530).
/// Internal: the store builds it at each death.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KillContext {
  /// Whether a player gets the credit for the death.
  pub(crate) by_player: bool,
  /// Whether the mob was burning when it died.
  pub(crate) on_fire: bool,
  /// The Looting level of the killer's weapon, 0 for none (R530).
  pub(crate) looting: u8,
  /// Whether a charged creeper's explosion made the kill. The head rule
  /// of such a blast settles every head of the blast, so the chance of
  /// a wither skeleton skull is not rolled again (spec 7.5; R530).
  pub(crate) charged_blast: bool,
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
    KillContext {
      by_player,
      on_fire,
      looting: 0,
      charged_blast: false,
    }
  }

  /// This context with the Looting level of the killer's weapon (spec
  /// 3.6; R530).
  pub(crate) fn with_looting(self, looting: u8) -> KillContext {
    KillContext { looting, ..self }
  }

  /// This context as if the player had made the kill, for what a sculk
  /// catalyst gets of it: "It doesn't matter what killed it" (the second
  /// playtest report of 28 December 2026, issue 5; R679).
  pub(crate) fn whoever_did_it(self) -> KillContext {
    KillContext {
      by_player: true,
      ..self
    }
  }

  /// This context marked as the kill of a charged creeper's blast (spec
  /// 7.5; R530).
  pub(crate) fn with_charged_blast(self) -> KillContext {
    KillContext {
      charged_blast: true,
      ..self
    }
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

  #[test]
  fn r679_a_catalyst_does_not_ask_who_did_it() {
    let src = DamageSource::new(DamageType::Starve);
    let kill = KillContext::of(&zombie(), &src, true).with_looting(2);
    assert!(!kill.by_player);
    let any = kill.whoever_did_it();
    assert!(any.by_player && any.on_fire, "the other fields stay");
    assert_eq!(any.looting, 2);
  }

  #[test]
  fn r530_looting_and_the_charged_blast_are_set_apart() {
    let src = DamageSource::new(DamageType::Explosion);
    let plain = KillContext::of(&zombie(), &src, false);
    assert_eq!(plain.looting, 0);
    assert!(!plain.charged_blast);
    let kill = plain.with_looting(3).with_charged_blast();
    assert_eq!(kill.looting, 3);
    assert!(kill.charged_blast);
    assert!(!kill.by_player, "the other fields stay");
  }
}
