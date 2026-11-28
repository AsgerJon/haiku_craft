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

/// An effect that v1 items, mobs, or food produce (Spec 10.9.2).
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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StatusEffect {
  /// Every member in declaration order.
  pub const ALL: [StatusEffect; 7] = [
    StatusEffect::Regeneration,
    StatusEffect::Absorption,
    StatusEffect::Resistance,
    StatusEffect::FireResistance,
    StatusEffect::Poison,
    StatusEffect::Hunger,
    StatusEffect::Nausea,
  ];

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
