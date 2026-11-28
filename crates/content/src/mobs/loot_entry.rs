//! LootEntry: one roll of a mob's death loot (Spec 8.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{LootCondition, LootItem};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// `min..=max` of `item` with probability `chance` (Spec 8.6.2).
///
/// A negative `min` widens the chance of dropping none; counts below
/// 1 drop nothing (R73).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootEntry {
  /// The item.
  pub item: LootItem,
  /// Smallest count, may be negative.
  pub min: i8,
  /// Largest count.
  pub max: i8,
  /// Probability the entry rolls at all.
  pub chance: f32,
  /// Only when a player made the kill.
  pub player_kill_only: bool,
  /// Extra condition.
  pub condition: LootCondition,
  /// Drops the cooked item when the mob was burning (Spec 8.6.1).
  pub cooks_when_burning: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
