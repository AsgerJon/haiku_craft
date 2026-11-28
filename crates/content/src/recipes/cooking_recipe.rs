//! CookingRecipe: one furnace-style recipe (Spec 7.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{CookingKind, Ingredient, ItemId};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An input that a station of `kind` turns into `result` (L2897).
#[derive(Clone, Debug, PartialEq)]
pub struct CookingRecipe {
  /// The station kind.
  pub kind: CookingKind,
  /// Accepted inputs.
  pub input: Ingredient,
  /// The cooked item.
  pub result: ItemId,
  /// Experience credited per item.
  pub xp: f32,
  /// Base cooking time in ticks, 200 for every v1 recipe (L2930).
  pub ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
