//! DamageTypeDef: the properties of one damage type (Spec 10.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{DamageScaling, DamageType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of catalog/combat/damage_types.rs (Spec 10.1.2, 10.1.3).
///
/// The rows back the `DamageType` methods.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DamageTypeDef {
  /// The type.
  pub kind: DamageType,
  /// Hunger exhaustion added to a hurt player (Spec 9.3.6, R37).
  pub exhaustion: f32,
  /// Difficulty scaling mode (L4571).
  pub scaling: DamageScaling,
  /// The fixed amount per hit, when the type has one (Lava 4).
  pub fixed_amount: Option<f32>,
  /// Skips armour and toughness (L4637).
  pub ignores_armor: bool,
  /// A raised shield does not stop it (L4638).
  pub pierces_shield: bool,
  /// Does not push the victim (L4575).
  pub no_knockback: bool,
  /// Ignores the invulnerability window and Resistance (L4641).
  pub bypasses_invulnerability: bool,
  /// Ignores status effects such as Resistance (L4639).
  pub bypasses_effects: bool,
  /// In the fire category (L4601).
  pub is_fire: bool,
  /// In the explosion category (L4633).
  pub is_explosion: bool,
  /// In the projectile category (L4623).
  pub is_projectile: bool,
  /// In the fall category (L4583).
  pub is_fall: bool,
  /// Strikes helmets (L4645).
  pub hurts_helmet: bool,
  /// Counts as a player attack (L4620).
  pub is_player_attack: bool,
  /// Death message template; "{victim}" names the victim.
  pub death_message: &'static str,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
