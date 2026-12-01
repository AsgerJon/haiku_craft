//! MobDef: the fixed data of one mob kind (Spec 8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  ItemKind, LootEntry, MobAttack, MobKind, SpawnCategory, SpawnRule,
  TameRule, XpReward,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One mob as catalog/mobs/roster.rs writes it (Spec 8.3, 8.6).
///
/// Sizes and eye heights are our own values (R11).
#[derive(Clone, Debug, PartialEq)]
pub struct MobDef {
  /// The mob.
  pub kind: MobKind,
  /// Snake_case name used in commands.
  pub name: &'static str,
  /// English display name.
  pub display_name: &'static str,
  /// Spawn category (Spec 8.1.2).
  pub category: SpawnCategory,
  /// Maximum health in points.
  pub max_health: f32,
  /// Movement speed attribute.
  pub movement_speed: f64,
  /// The attack.
  pub attack: MobAttack,
  /// Target follow range in blocks.
  pub follow_range: f64,
  /// Natural armour points.
  pub armor: f32,
  /// Body width in blocks (R11).
  pub width: f64,
  /// Body height in blocks (R11).
  pub height: f64,
  /// Eye height in blocks (R11).
  pub eye_height: f64,
  /// Takes no fall damage (L4583).
  pub fall_immune: bool,
  /// Undead (healed by harm, hurt by healing).
  pub undead: bool,
  /// Arthropod, the targets of Bane of Arthropods (L4841).
  pub arthropod: bool,
  /// Catches fire in daylight.
  pub burns_in_daylight: bool,
  /// Spawns in Peaceful.
  pub allowed_in_peaceful: bool,
  /// Placement rule for natural spawning.
  pub spawn_rule: SpawnRule,
  /// Experience on death.
  pub xp: XpReward,
  /// Death loot, each entry rolled separately.
  pub loot: &'static [LootEntry],
  /// Items that feed the mob into Love mode, and shorten a baby's
  /// childhood (Spec 8.5.1). Empty for a mob that does not breed.
  pub breed_foods: &'static [ItemKind],
  /// Items that tame the mob, and the chance per use (Spec 8.5.2; R433).
  /// `None` for a mob that items do not tame.
  pub tame: Option<TameRule>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
