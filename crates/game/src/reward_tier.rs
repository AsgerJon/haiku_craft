//! RewardTier: how good a reward of a stronghold vault is (design 12,
//! R536).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The tiers of the vault rewards, relative to this game (design 12).
///
/// "Common is what a player has in his first hour" is no reward tier, and
/// "good", the enchanted diamond gear of the upper levels, went with the
/// rewards of those levels (R669).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RewardTier {
  /// The best the game offers before the End: here netherite tools, and
  /// diamond armor that carries Mending, at the top levels.
  Rare,
  /// Obtainable nowhere else: here the Totem of Undying, which no recipe,
  /// loot table, trade or creature gives (R536).
  Unique,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RewardTier {
  /// Every tier, lowest first.
  pub const ALL: [RewardTier; 2] = [RewardTier::Rare, RewardTier::Unique];

  /// The number of the tier in the seed of its draw. 0 was that of the
  /// tier "good"; these two keep theirs, so that a world still pays what it
  /// would have paid (R669).
  pub(crate) fn code(self) -> u8 {
    match self {
      RewardTier::Rare => 1,
      RewardTier::Unique => 2,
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
  fn r669_the_tiers_keep_the_numbers_of_their_draws() {
    assert_eq!(RewardTier::ALL.map(RewardTier::code), [1, 2]);
    assert!(RewardTier::Rare < RewardTier::Unique);
  }
}
