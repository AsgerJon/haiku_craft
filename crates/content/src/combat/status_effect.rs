//! StatusEffect: the v1 status effects (Spec 10.9.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::catalog::combat::status_effects::STATUS_EFFECTS;
use crate::{EffectCategory, StatusEffectDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect that v1 items, mobs, food, or potions produce (Spec
/// 10.9.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusEffect {
  /// Regeneration (golden apples, Oxeye Daisy stew).
  Regeneration,
  /// Absorption (golden apples).
  Absorption,
  /// Resistance (Enchanted Golden Apple).
  Resistance,
  /// Fire Resistance (Enchanted Golden Apple, Allium stew).
  FireResistance,
  /// Poison (Spider Eye, Poisonous Potato, Pufferfish).
  Poison,
  /// Hunger (Rotten Flesh, Raw Chicken, Pufferfish).
  Hunger,
  /// Nausea (Pufferfish).
  Nausea,
  /// Speed, movement speed up (Spec 10.9.2; the Swiftness potion).
  Speed,
  /// Slowness, movement speed down (Spec 10.9.2; the Slowness potion).
  Slowness,
  /// Strength, attack damage up (Spec 10.9.2; the Strength potion).
  Strength,
  /// Weakness, attack damage down (Spec 10.9.2; the Weakness potion).
  Weakness,
  /// Jump Boost, higher jumps (Spec 10.9.2; the Leaping potion).
  JumpBoost,
  /// Night Vision, seeing in the dark (Spec 10.9.2; the Night Vision
  /// potion).
  NightVision,
  /// Invisibility, hidden from sight (Spec 10.9.2; the Invisibility
  /// potion).
  Invisibility,
  /// Instant Health, heals at once (Spec 10.9.2; the Healing potion).
  InstantHealth,
  /// Instant Damage, magic damage at once (Spec 10.9.2; the Harming
  /// potion).
  InstantDamage,
  /// Water Breathing (potion spec, Potion table; R547). Carried, shown
  /// and timed only: it has no behaviour of its own yet.
  WaterBreathing,
  /// Slow Falling (potion spec, Potion table; R547). Carried, shown and
  /// timed only.
  SlowFalling,
  /// Luck (potion spec, Potion table; R547). Carried, shown and timed
  /// only.
  Luck,
  /// Wind Charged (potion spec, Potion table; R547). Carried, shown and
  /// timed only.
  WindCharged,
  /// Weaving (potion spec, Potion table; R547). Carried, shown and timed
  /// only.
  Weaving,
  /// Oozing (potion spec, Potion table; R547). Carried, shown and timed
  /// only.
  Oozing,
  /// Infested (potion spec, Potion table; R547). Carried, shown and
  /// timed only.
  Infested,
  /// Hero of the Village (villager document, 9.4 and 10.3; R575): the
  /// villagers sell cheaper to the player who has it and give him things.
  /// Raids do not exist, so only a command gives it.
  HeroOfTheVillage,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StatusEffect {
  /// Every member in declaration order. The save format keys effects by
  /// their index here, so new members are appended and never inserted.
  pub const ALL: [StatusEffect; 24] = [
    StatusEffect::Regeneration,
    StatusEffect::Absorption,
    StatusEffect::Resistance,
    StatusEffect::FireResistance,
    StatusEffect::Poison,
    StatusEffect::Hunger,
    StatusEffect::Nausea,
    StatusEffect::Speed,
    StatusEffect::Slowness,
    StatusEffect::Strength,
    StatusEffect::Weakness,
    StatusEffect::JumpBoost,
    StatusEffect::NightVision,
    StatusEffect::Invisibility,
    StatusEffect::InstantHealth,
    StatusEffect::InstantDamage,
    StatusEffect::WaterBreathing,
    StatusEffect::SlowFalling,
    StatusEffect::Luck,
    StatusEffect::WindCharged,
    StatusEffect::Weaving,
    StatusEffect::Oozing,
    StatusEffect::Infested,
    StatusEffect::HeroOfTheVillage,
  ];

  /// Whether the effect acts once when applied and is never kept as an
  /// active effect (Spec 10.9.1, 10.9.2).
  pub fn is_instant(self) -> bool {
    matches!(
      self,
      StatusEffect::InstantHealth | StatusEffect::InstantDamage
    )
  }

  /// The effect's row of catalog/combat/status_effects.rs.
  ///
  /// # Panics
  ///
  /// When the table has no row for the effect.
  pub fn def(self) -> &'static StatusEffectDef {
    STATUS_EFFECTS
      .iter()
      .find(|d| d.effect == self)
      .unwrap_or_else(|| panic!("no status effect row for {self:?}"))
  }

  /// Beneficial, harmful, or neutral.
  ///
  /// # Panics
  ///
  /// When the table has no row for the effect.
  pub fn category(self) -> EffectCategory {
    self.def().category
  }

  /// Icon colour.
  ///
  /// # Panics
  ///
  /// When the table has no row for the effect.
  pub fn color(self) -> Rgb {
    self.def().color
  }

  /// English display name.
  ///
  /// # Panics
  ///
  /// When the table has no row for the effect.
  pub fn display_name(self) -> &'static str {
    self.def().display_name
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_10_9_2_approved_effects_have_their_table_category() {
    let beneficial = [
      StatusEffect::Speed,
      StatusEffect::Strength,
      StatusEffect::JumpBoost,
      StatusEffect::NightVision,
      StatusEffect::Invisibility,
      StatusEffect::InstantHealth,
      StatusEffect::HeroOfTheVillage,
    ];
    for e in beneficial {
      assert_eq!(e.category(), EffectCategory::Beneficial, "{e:?}");
    }
    let harmful = [
      StatusEffect::Slowness,
      StatusEffect::Weakness,
      StatusEffect::InstantDamage,
    ];
    for e in harmful {
      assert_eq!(e.category(), EffectCategory::Harmful, "{e:?}");
    }
  }

  #[test]
  fn spec_10_9_1_only_the_two_instant_effects_are_instant() {
    let instant: Vec<StatusEffect> = StatusEffect::ALL
      .iter()
      .copied()
      .filter(|e| e.is_instant())
      .collect();
    assert_eq!(
      instant,
      vec![StatusEffect::InstantHealth, StatusEffect::InstantDamage]
    );
  }
}
