//! SpawnCategory: the v1 spawn categories (Spec 8.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Monster cap per area unit (L3300).
const MONSTER_CAP: u32 = 70;

/// Creature cap per area unit (L3301).
const CREATURE_CAP: u32 = 10;

/// Removal distance of both categories, in blocks (L3300-L3301).
const DESPAWN_DISTANCE: f64 = 128.0;

/// Monsters are attempted every tick (L3323).
const MONSTER_INTERVAL: u64 = 1;

/// Creatures are attempted once every 400 ticks (L3323).
const CREATURE_INTERVAL: u64 = 400;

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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SpawnCategory {
  /// Population cap per area unit, scaled by spawnable chunks / 289.
  pub fn cap(self) -> u32 {
    match self {
      SpawnCategory::Monster => MONSTER_CAP,
      SpawnCategory::Creature => CREATURE_CAP,
    }
  }

  /// Whether the category is friendly (L3298).
  pub fn is_friendly(self) -> bool {
    self == SpawnCategory::Creature
  }

  /// Whether members never despawn (L3298).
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
}
