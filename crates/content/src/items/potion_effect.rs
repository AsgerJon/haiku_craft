//! PotionEffect: one effect a drunk potion type grants (Spec 10.10,
//! 10.11).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::StatusEffect;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One effect of a potion type (Spec 10.10, 10.11).
///
/// `ticks` is the duration of a timed effect; an instant effect has 0
/// here, and `registered_ticks` gives the 1 tick the potion spec
/// registers it with.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PotionEffect {
  /// The effect.
  pub effect: StatusEffect,
  /// The amplifier, from 0; level is amplifier plus 1 (Spec 10.9.1).
  pub amplifier: u8,
  /// Duration in ticks, or 0 for an instant effect (Spec 10.11).
  pub ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionEffect {
  /// Whether this effect acts once instead of lasting (Instant Health
  /// and Instant Damage, potion spec, Effect application).
  pub fn is_instant(self) -> bool {
    self.effect.is_instant()
  }

  /// The duration the registry gives this effect: its `ticks`, or 1 tick
  /// for an instant effect (potion spec, Potion table: "Instant effects
  /// are registered with a duration of 1 tick and apply once").
  pub fn registered_ticks(self) -> u32 {
    if self.is_instant() {
      1
    } else {
      self.ticks
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
