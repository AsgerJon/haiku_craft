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

/// One of the eight MUST creatures of the v1 scope (Spec 8.3).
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
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobKind {
  /// Every member in declaration order.
  pub const ALL: [MobKind; 8] = [
    MobKind::Pig,
    MobKind::Cow,
    MobKind::Sheep,
    MobKind::Chicken,
    MobKind::Zombie,
    MobKind::Skeleton,
    MobKind::Creeper,
    MobKind::Spider,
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
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
