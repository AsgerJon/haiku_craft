//! Recipe: a shaped or shapeless crafting recipe.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemId, RecipeId, ShapedRecipe, ShapelessRecipe};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One crafting-grid recipe (Spec 7.2.1).
#[derive(Clone, Debug, PartialEq)]
pub enum Recipe {
  /// A fixed layout.
  Shaped(ShapedRecipe),
  /// Any layout.
  Shapeless(ShapelessRecipe),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Recipe {
  /// The recipe's id.
  pub fn id(&self) -> RecipeId {
    match self {
      Recipe::Shaped(r) => r.id,
      Recipe::Shapeless(r) => r.id,
    }
  }

  /// The crafted item and count.
  pub fn result(&self) -> (ItemId, u8) {
    match self {
      Recipe::Shaped(r) => (r.result, r.count),
      Recipe::Shapeless(r) => (r.result, r.count),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
