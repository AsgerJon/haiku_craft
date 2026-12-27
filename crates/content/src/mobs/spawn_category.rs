//! SpawnCategory: the v1 spawn categories (Spec 8.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Monster cap for the whole dimension (L3300).
const MONSTER_CAP: u32 = 70;

/// Creature cap for the whole dimension (L3301).
const CREATURE_CAP: u32 = 10;

/// Ambient cap for the whole dimension. APPROX: from the user's cap table,
/// not from the spec's category list.
const AMBIENT_CAP: u32 = 15;

/// Water creature cap for the whole dimension. APPROX: from the user's cap
/// table.
const WATER_CREATURE_CAP: u32 = 5;

/// Water ambient cap for the whole dimension. APPROX: from the user's cap
/// table.
const WATER_AMBIENT_CAP: u32 = 20;

/// Underground water creature cap for the whole dimension. APPROX: from the
/// user's cap table.
const UNDERGROUND_WATER_CAP: u32 = 5;

/// Axolotl cap for the whole dimension. APPROX: from the user's cap table.
const AXOLOTL_CAP: u32 = 5;

/// Removal distance of every category, in blocks (L3300-L3301).
const DESPAWN_DISTANCE: f64 = 128.0;

/// Monsters are attempted every tick (L3323).
const MONSTER_INTERVAL: u64 = 1;

/// Creatures are attempted once every 400 ticks (L3323).
const CREATURE_INTERVAL: u64 = 400;

/// The five new categories are attempted once every 400 ticks, as
/// creatures are. APPROX: the spec gives no interval for them.
const OTHER_INTERVAL: u64 = 400;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The spawn category of a v1 mob (L3298-L3301).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpawnCategory {
  /// Hostile monsters.
  Monster,
  /// Land animals.
  Creature,
  // The roster has no bat, squid, dolphin, fish, glow squid or axolotl
  // mob yet, so none of the five categories below has a member. Each
  // keeps its cap and interval so that a mob added later is counted.
  /// Ambient mobs, such as bats.
  Ambient,
  /// Water creatures, such as squid and dolphins.
  WaterCreature,
  /// Water ambient mobs, such as fish.
  WaterAmbient,
  /// Underground water creatures, such as glow squid.
  UndergroundWaterCreature,
  /// Axolotls.
  Axolotl,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SpawnCategory {
  /// Every category, in the order the spawner attempts them.
  pub const ALL: [SpawnCategory; 7] = [
    SpawnCategory::Monster,
    SpawnCategory::Creature,
    SpawnCategory::Ambient,
    SpawnCategory::WaterCreature,
    SpawnCategory::WaterAmbient,
    SpawnCategory::UndergroundWaterCreature,
    SpawnCategory::Axolotl,
  ];

  /// Population cap for the whole dimension, over all loaded mobs.
  ///
  /// `category_cap` in natural_spawner.rs uses this value as it is, with no
  /// scaling by the spawn area (owner, 2026-12-03). The monsters of the
  /// Nether are the exception: `monster_cap` in nether_pass.rs takes this
  /// value times the spawnable chunks over 289 (R555).
  pub fn cap(self) -> u32 {
    match self {
      SpawnCategory::Monster => MONSTER_CAP,
      SpawnCategory::Creature => CREATURE_CAP,
      SpawnCategory::Ambient => AMBIENT_CAP,
      SpawnCategory::WaterCreature => WATER_CREATURE_CAP,
      SpawnCategory::WaterAmbient => WATER_AMBIENT_CAP,
      SpawnCategory::UndergroundWaterCreature => UNDERGROUND_WATER_CAP,
      SpawnCategory::Axolotl => AXOLOTL_CAP,
    }
  }

  /// Whether the category is friendly (L3298).
  ///
  /// APPROX: every category except `Monster` is friendly, by the user's
  /// rule for the five new categories.
  pub fn is_friendly(self) -> bool {
    self != SpawnCategory::Monster
  }

  /// Whether members never despawn (L3298).
  ///
  /// APPROX: only `Creature` is persistent, as before. The five new
  /// categories are not persistent.
  pub fn is_persistent(self) -> bool {
    self == SpawnCategory::Creature
  }

  /// Distance beyond which members are removed, in blocks.
  pub fn despawn_distance(self) -> f64 {
    DESPAWN_DISTANCE
  }

  /// Ticks between spawn attempts (L3323).
  pub fn spawn_interval(self) -> u64 {
    match self {
      SpawnCategory::Monster => MONSTER_INTERVAL,
      SpawnCategory::Creature => CREATURE_INTERVAL,
      SpawnCategory::Ambient
      | SpawnCategory::WaterCreature
      | SpawnCategory::WaterAmbient
      | SpawnCategory::UndergroundWaterCreature
      | SpawnCategory::Axolotl => OTHER_INTERVAL,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_8_1_2_caps_are_70_and_10() {
    assert_eq!(SpawnCategory::Monster.cap(), 70);
    assert_eq!(SpawnCategory::Creature.cap(), 10);
    assert_eq!(SpawnCategory::Creature.spawn_interval(), 400);
  }

  #[test]
  fn issue_category_caps_match_the_user_table() {
    assert_eq!(SpawnCategory::Monster.cap(), 70);
    assert_eq!(SpawnCategory::Creature.cap(), 10);
    assert_eq!(SpawnCategory::Ambient.cap(), 15);
    assert_eq!(SpawnCategory::WaterCreature.cap(), 5);
    assert_eq!(SpawnCategory::WaterAmbient.cap(), 20);
    assert_eq!(SpawnCategory::UndergroundWaterCreature.cap(), 5);
    assert_eq!(SpawnCategory::Axolotl.cap(), 5);
  }

  #[test]
  fn issue_category_friendly_and_persistent_flags() {
    for category in SpawnCategory::ALL {
      let friendly = category != SpawnCategory::Monster;
      let persistent = category == SpawnCategory::Creature;
      assert_eq!(category.is_friendly(), friendly, "{category:?}");
      assert_eq!(category.is_persistent(), persistent, "{category:?}");
    }
  }

  #[test]
  fn issue_category_intervals_are_1_then_400() {
    assert_eq!(SpawnCategory::Monster.spawn_interval(), 1);
    for category in SpawnCategory::ALL.iter().skip(1) {
      assert_eq!(category.spawn_interval(), 400, "{category:?}");
    }
  }
}
