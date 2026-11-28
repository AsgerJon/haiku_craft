//! StatusEffectDef: the fixed data of one status effect (10.9.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{EffectCategory, StatusEffect};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of catalog/combat/status_effects.rs (Spec 10.9.2).
///
/// The rows back the `StatusEffect` methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StatusEffectDef {
  /// The effect.
  pub effect: StatusEffect,
  /// Beneficial, harmful, or neutral.
  pub category: EffectCategory,
  /// Icon and particle colour; the spec lists none, so ours (R21).
  pub color: Rgb,
  /// English display name.
  pub display_name: &'static str,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
