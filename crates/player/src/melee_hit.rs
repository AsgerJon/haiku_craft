//! MeleeHit: one player swing that connected (Spec 10.3.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{DamageSource, Enchantment};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One connected melee swing by the player (Spec 10.3).
///
/// The melee rules of Spec 10.3 fill it. Mobs take it by reference, and
/// `PlayerEvent::Attacked` carries it by value. It is not `Copy`,
/// because it holds a `DamageSource`, which exceeds 32 bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct MeleeHit {
  /// The damage type: Player Attack, Spear, or Mace Smash (10.3.2).
  pub source: DamageSource,
  /// The damage of the swing before the victim's reductions.
  pub damage: f32,
  /// The knockback strength of the swing (Spec 10.4).
  pub knockback: f32,
  /// Whether the swing was a critical hit (Spec 10.3.2 step 5).
  pub critical: bool,
  /// Whether the sprinting knockback bonus applied (Spec 10.3.3).
  pub sprint_hit: bool,
  /// Whether the weapon disables a raised shield (Spec 10.3.4).
  pub disables_shield: bool,
  /// The strength scale of the swing, from 0 to 1 (Spec 10.3.1).
  pub strength: f32,
  /// The Smite level of the weapon, 0 for none (Spec 10.8.3, R335).
  pub smite: u8,
  /// The Bane of Arthropods level of the weapon, 0 for none (R335).
  pub bane: u8,
  /// The Looting level of the weapon, 0 for none. A kill by this swing
  /// raises the drops of the victim by it (four-creatures spec 3.6,
  /// 8.5; R530).
  pub looting: u8,
  /// The damage that the sweep of a sword does to each creature beside the
  /// victim, before its reductions, or None when the blow sweeps nothing
  /// (the playtest of 28 December 2026, 19; R671).
  pub sweep: Option<f32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeleeHit {
  /// The extra damage of Smite and Bane of Arthropods against a victim
  /// that is undead, or an arthropod (L4840, L4841, R335).
  ///
  /// The points of each enchantment the victim matches are multiplied by
  /// the strength scale, as the enchantment bonus is (L4703). `damage`
  /// holds the rest of the swing, which the mob side adds to this.
  ///
  /// # Panics
  ///
  /// When a level is outside the range of its enchantment (L4840, L4841).
  pub fn victim_bonus(&self, undead: bool, arthropod: bool) -> f32 {
    let mut points = 0.0_f32;
    if undead {
      points += Enchantment::smite_points(self.smite);
    }
    if arthropod {
      points += Enchantment::bane_points(self.bane);
    }
    points * self.strength
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::DamageType;
  use haiku_core::EntityId;

  fn hit(smite: u8, bane: u8, strength: f32) -> MeleeHit {
    MeleeHit {
      source: DamageSource::new(DamageType::PlayerAttack)
        .by(EntityId::PLAYER, true),
      damage: 4.0,
      knockback: 0.0,
      critical: false,
      sprint_hit: false,
      disables_shield: false,
      strength,
      smite,
      bane,
      looting: 0,
      sweep: None,
    }
  }

  #[test]
  fn r335_smite_counts_only_against_undead() {
    // [L4840]: Smite V adds 2.5 per level, 12.5 at full strength.
    let swing = hit(5, 0, 1.0);
    assert_eq!(swing.victim_bonus(true, false), 12.5);
    assert_eq!(swing.victim_bonus(false, true), 0.0);
    assert_eq!(swing.victim_bonus(false, false), 0.0);
  }

  #[test]
  fn r335_bane_counts_only_against_arthropods_and_scales_by_strength() {
    // [L4841]: Bane II adds 5 per swing at full strength, half of it at
    // half strength (L4703).
    let swing = hit(0, 2, 1.0);
    assert_eq!(swing.victim_bonus(false, true), 5.0);
    assert_eq!(hit(0, 2, 0.5).victim_bonus(false, true), 2.5);
    assert_eq!(swing.victim_bonus(true, false), 0.0);
  }
}
