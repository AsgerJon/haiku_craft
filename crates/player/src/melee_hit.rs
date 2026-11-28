//! MeleeHit: one player swing that connected (Spec 10.3.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DamageSource;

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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
