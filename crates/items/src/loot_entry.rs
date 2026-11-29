//! LootEntry: one weighted pick of a loot table, with its count range.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One item a loot table can pick: its weight and its count range (R191).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootEntry {
  /// The item picked.
  pub item: ItemKind,
  /// The weight of the pick. Its chance is the weight over the table's
  /// total weight.
  pub weight: u32,
  /// The fewest items in one pick, included.
  pub min: u8,
  /// The most items in one pick, included.
  pub max: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
