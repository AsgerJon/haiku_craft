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
/// "Common is what a player has in his first hour" is no reward tier: the
/// vaults pay the three below.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RewardTier {
  /// The best gear made from ordinary ore: here diamond tools and armor
  /// with a few enchantments of middling level.
  Good,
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
  pub const ALL: [RewardTier; 3] =
    [RewardTier::Good, RewardTier::Rare, RewardTier::Unique];
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r536_the_tiers_run_from_good_to_unique() {
    assert!(RewardTier::Good < RewardTier::Rare);
    assert!(RewardTier::Rare < RewardTier::Unique);
    assert_eq!(RewardTier::ALL.len(), 3);
  }
}
