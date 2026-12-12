//! HeadKind: the heads of the four hostile creatures (R530).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::MobKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The head of one hostile creature, an item a player wears in the head
/// slot (four-creatures spec 3.2, 6.5, 7.2, 7.5, 7.6, 8.5; R530).
///
/// A head gives no armour points. A player who wears the head of a
/// creature's own kind halves that creature's detection range (spec 3.2).
/// A charged creeper's explosion makes the creatures it kills drop one
/// (spec 7.5), and the wither skeleton also drops its skull by chance
/// (spec 8.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeadKind {
  /// The head of a zombie (spec 5, 7.5).
  Zombie,
  /// The skull of a skeleton (spec 6.5).
  Skeleton,
  /// The head of a creeper (spec 7.6).
  Creeper,
  /// The skull of a wither skeleton (spec 8.5).
  WitherSkeleton,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HeadKind {
  /// Every head, in declaration order.
  pub const ALL: [HeadKind; 4] = [
    HeadKind::Zombie,
    HeadKind::Skeleton,
    HeadKind::Creeper,
    HeadKind::WitherSkeleton,
  ];

  /// The creature this head belongs to.
  pub fn mob(self) -> MobKind {
    match self {
      HeadKind::Zombie => MobKind::Zombie,
      HeadKind::Skeleton => MobKind::Skeleton,
      HeadKind::Creeper => MobKind::Creeper,
      HeadKind::WitherSkeleton => MobKind::WitherSkeleton,
    }
  }

  /// The head a creature of `kind` drops, or None for a creature that
  /// has no head item.
  pub fn of_mob(kind: MobKind) -> Option<HeadKind> {
    HeadKind::ALL.into_iter().find(|head| head.mob() == kind)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r530_each_head_belongs_to_its_creature_and_back() {
    for head in HeadKind::ALL {
      assert_eq!(HeadKind::of_mob(head.mob()), Some(head));
    }
    assert_eq!(HeadKind::of_mob(MobKind::Pig), None);
  }
}
