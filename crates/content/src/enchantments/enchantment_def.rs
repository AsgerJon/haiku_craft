//! EnchantmentDef: one row of the enchantment table (Spec 7.7, 10.8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{CostRange, EnchantTarget, Enchantment, ExclusivityGroup};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The numbers and rules of one enchantment (L2999-L3043, L4817-L4881).
///
/// Rows live in catalog/enchantments.rs and back the `Enchantment`
/// methods.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnchantmentDef {
  /// The enchantment.
  pub enchantment: Enchantment,
  /// English display name.
  pub display_name: &'static str,
  /// Anvil cost: 1, 2, 4, or 8 (L3001-L3043).
  pub anvil_cost: u8,
  /// Draw weight at the enchanting table and in loot (L3001-L3043,
  /// L4817-L4881).
  pub weight: u8,
  /// Highest level.
  pub max_level: u8,
  /// Lowest enchanting-table power of a level (L3001-L3043).
  pub min_cost: CostRange,
  /// Highest enchanting-table power of a level (L3001-L3043).
  pub max_cost: CostRange,
  /// The item groups the enchantment applies to (L4817-L4881).
  pub targets: &'static [EnchantTarget],
  /// The exclusivity group, if any (L4803-L4809).
  pub group: Option<ExclusivityGroup>,
  /// Treasure enchantments are never in the enchanting table (L4799,
  /// L3091).
  pub treasure: bool,
  /// Whether the enchantment is a curse (L4799).
  pub curse: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
