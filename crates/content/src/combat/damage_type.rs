//! DamageType: the v1 damage types (Spec 10.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::combat::damage_types::DAMAGE_TYPES;
use crate::{DamageScaling, DamageTypeDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A damage type of a v1 source (Spec 10.1.2 (L4577-L4633)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DamageType {
  /// Unspecified harm (L4579).
  Generic,
  /// The kill command (L4580).
  GenericKill,
  /// Below the world floor (L4581).
  OutOfWorld,
  /// Falling (L4583).
  Fall,
  /// Suffocating in a block (L4587).
  InWall,
  /// Entity cramming (L4588) (R8).
  Cramming,
  /// Drowning (L4589).
  Drown,
  /// Starving (L4590).
  Starve,
  /// Powder snow (L4591).
  Freeze,
  /// Poison and similar (L4594).
  Magic,
  /// Standing in fire (L4603).
  InFire,
  /// Burning (L4604).
  OnFire,
  /// Lava (L4605).
  Lava,
  /// Magma Block (L4606).
  HotFloor,
  /// Lightning (L4610).
  LightningBolt,
  /// Cactus (L4614).
  Cactus,
  /// Moving inside a Sweet Berry Bush (Spec 10.1.2 (L4615)).
  SweetBerryBush,
  /// A falling block (L4616).
  FallingBlock,
  /// A player's melee hit (L4620).
  PlayerAttack,
  /// A mob's melee hit (L4621).
  MobAttack,
  /// An arrow (L4623).
  Arrow,
  /// A thrown object, such as a snowball or an egg (L4625; R367).
  Thrown,
  /// A blast (L4633).
  Explosion,
  /// A blast a player caused (L4633).
  PlayerExplosion,
  /// Crashing while gliding (L4586; R558).
  FlyIntoWall,
  /// Standing in the way of the dragon, whose heart comes first (R640;
  /// APPROX, a type of our own).
  Rammed,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DamageType {
  /// Every member in declaration order.
  pub const ALL: [DamageType; 26] = [
    DamageType::Generic,
    DamageType::GenericKill,
    DamageType::OutOfWorld,
    DamageType::Fall,
    DamageType::InWall,
    DamageType::Cramming,
    DamageType::Drown,
    DamageType::Starve,
    DamageType::Freeze,
    DamageType::Magic,
    DamageType::InFire,
    DamageType::OnFire,
    DamageType::Lava,
    DamageType::HotFloor,
    DamageType::LightningBolt,
    DamageType::Cactus,
    DamageType::SweetBerryBush,
    DamageType::FallingBlock,
    DamageType::PlayerAttack,
    DamageType::MobAttack,
    DamageType::Arrow,
    DamageType::Thrown,
    DamageType::Explosion,
    DamageType::PlayerExplosion,
    DamageType::FlyIntoWall,
    DamageType::Rammed,
  ];

  /// The type's row of catalog/combat/damage_types.rs.
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn def(self) -> &'static DamageTypeDef {
    DAMAGE_TYPES
      .iter()
      .find(|d| d.kind == self)
      .unwrap_or_else(|| panic!("no damage type row for {self:?}"))
  }

  /// Hunger exhaustion added to a hurt player (Spec 9.3.6).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn exhaustion(self) -> f32 {
    self.def().exhaustion
  }

  /// The difficulty scaling mode (Spec 10.1.1).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn scaling(self) -> DamageScaling {
    self.def().scaling
  }

  /// The fixed amount per hit, when the type has one.
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn fixed_amount(self) -> Option<f32> {
    self.def().fixed_amount
  }

  /// Whether armour is skipped (Spec 10.1.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn ignores_armor(self) -> bool {
    self.def().ignores_armor
  }

  /// Whether a raised shield cannot stop it (Spec 10.1.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn pierces_shield(self) -> bool {
    self.def().pierces_shield
  }

  /// Whether the victim is not pushed (Spec 10.1.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn no_knockback(self) -> bool {
    self.def().no_knockback
  }

  /// Whether the invulnerability window is ignored (Spec 10.1.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn bypasses_invulnerability(self) -> bool {
    self.def().bypasses_invulnerability
  }

  /// Whether status effects are ignored (Spec 10.1.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn bypasses_effects(self) -> bool {
    self.def().bypasses_effects
  }

  /// Whether the type is in the fire category (Spec 10.1.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn is_fire(self) -> bool {
    self.def().is_fire
  }

  /// Whether the type is in the explosion category (Spec 10.1.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn is_explosion(self) -> bool {
    self.def().is_explosion
  }

  /// Whether the type is in the projectile category (Spec 10.1.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn is_projectile(self) -> bool {
    self.def().is_projectile
  }

  /// Whether the type is in the fall category (Spec 10.1.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn is_fall(self) -> bool {
    self.def().is_fall
  }

  /// Whether the type strikes helmets (Spec 10.1.3).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn hurts_helmet(self) -> bool {
    self.def().hurts_helmet
  }

  /// Whether the type counts as a player attack (Spec 10.1.2).
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn is_player_attack(self) -> bool {
    self.def().is_player_attack
  }

  /// The death message template; "{victim}" names the victim.
  ///
  /// # Panics
  ///
  /// When the table has no row for the type.
  pub fn death_message(self) -> &'static str {
    self.def().death_message
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
