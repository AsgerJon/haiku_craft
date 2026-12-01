//! Enchantments: the 43 enchantments of Spec 7.7 and 10.8, and the
//! enchantability of items (Spec 6.1.4, 7.9.2).
//!
//! Catalog rows live in catalog/enchantments.rs. The values the game
//! applies are in effect_values (R335); the systems that apply them are
//! in the player and mob crates.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

pub(crate) mod cost_range;
pub(crate) mod effect_values;
pub(crate) mod enchant_target;
pub(crate) mod enchantability;
pub(crate) mod enchantment;
pub(crate) mod enchantment_def;
pub(crate) mod exclusivity_group;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
