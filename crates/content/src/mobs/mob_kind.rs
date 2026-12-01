//! MobKind: the v1 creatures (Spec 8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One of the twelve creatures of the v1 scope (Spec 8.3). The first
/// eight are the MUST creatures; Villager was added by R430 (Spec 8.3,
/// 8.7), and Wolf, Cat, and Horse by R433 (Spec 8.5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobKind {
  /// Pig, a passive animal (Spec 8.3.1).
  Pig,
  /// Cow, a passive animal (Spec 8.3.1).
  Cow,
  /// Sheep, a passive animal (Spec 8.3.1).
  Sheep,
  /// Chicken, a passive animal (Spec 8.3.1).
  Chicken,
  /// Zombie, a hostile monster (Spec 8.3.3).
  Zombie,
  /// Skeleton, a hostile monster (Spec 8.3.3).
  Skeleton,
  /// Creeper, a hostile monster (Spec 8.3.3).
  Creeper,
  /// Spider, a hostile monster (Spec 8.3.3).
  Spider,
  /// Villager, a land creature that trades (Spec 8.3, 8.7; R430).
  Villager,
  /// Wolf, a pack animal that tames to a bone (Spec 8.3.1; R433).
  Wolf,
  /// Cat, a land animal that tames to raw fish (Spec 8.3.1; R433).
  Cat,
  /// Horse, a rideable animal that tames by riding (Spec 8.3.1; R433).
  Horse,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobKind {
  /// Every member in declaration order. Saves index this table, so new
  /// members go at the end.
  pub const ALL: [MobKind; 12] = [
    MobKind::Pig,
    MobKind::Cow,
    MobKind::Sheep,
    MobKind::Chicken,
    MobKind::Zombie,
    MobKind::Skeleton,
    MobKind::Creeper,
    MobKind::Spider,
    MobKind::Villager,
    MobKind::Wolf,
    MobKind::Cat,
    MobKind::Horse,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      MobKind::Pig => "pig",
      MobKind::Cow => "cow",
      MobKind::Sheep => "sheep",
      MobKind::Chicken => "chicken",
      MobKind::Zombie => "zombie",
      MobKind::Skeleton => "skeleton",
      MobKind::Creeper => "creeper",
      MobKind::Spider => "spider",
      MobKind::Villager => "villager",
      MobKind::Wolf => "wolf",
      MobKind::Cat => "cat",
      MobKind::Horse => "horse",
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
  fn r430_villager_is_index_eight_and_named_villager() {
    assert_eq!(MobKind::ALL[8], MobKind::Villager);
    assert_eq!(MobKind::Villager.name(), "villager");
  }

  #[test]
  fn r433_wolf_cat_and_horse_follow_the_villager_in_the_save_table() {
    // Saves index `ALL`, so the new kinds go at the end (R430).
    assert_eq!(MobKind::ALL.len(), 12, "the twelve kinds of v1 so far");
    assert_eq!(MobKind::ALL[9], MobKind::Wolf);
    assert_eq!(MobKind::ALL[10], MobKind::Cat);
    assert_eq!(MobKind::ALL[11], MobKind::Horse);
    assert_eq!(MobKind::Wolf.name(), "wolf");
    assert_eq!(MobKind::Cat.name(), "cat");
    assert_eq!(MobKind::Horse.name(), "horse");
  }
}
