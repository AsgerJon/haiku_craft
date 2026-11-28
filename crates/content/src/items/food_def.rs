//! FoodDef: what eating an item does (Spec 6.8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{FoodEffect, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The food values of one edible item (Spec 6.8.3, 6.8.4).
#[derive(Clone, Debug, PartialEq)]
pub struct FoodDef {
  /// Hunger points restored.
  pub nutrition: u8,
  /// Saturation modifier.
  pub saturation_modifier: f32,
  /// Edible with a full hunger bar.
  pub always_edible: bool,
  /// Eating time in ticks.
  pub eat_ticks: u32,
  /// Effects rolled on eating.
  pub effects: &'static [FoodEffect],
  /// Eating clears Poison (Honey Bottle).
  pub clears_poison: bool,
  /// What is left in the hand (Bowl, Glass Bottle) (L2390).
  pub remainder: Option<ItemKind>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
