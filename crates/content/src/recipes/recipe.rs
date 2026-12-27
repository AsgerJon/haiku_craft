//! Recipe: a shaped, shapeless or dye crafting recipe.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemId, RecipeId, ShapedRecipe, ShapelessRecipe};
use crate::DyeRecipe;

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
  /// One dyeable item plus one or more dyes, in any layout (R565).
  Dye(DyeRecipe),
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
      Recipe::Dye(r) => r.id,
    }
  }

  /// The crafted item and count.
  pub fn result(&self) -> (ItemId, u8) {
    match self {
      Recipe::Shaped(r) => (r.result, r.count),
      Recipe::Shapeless(r) => (r.result, r.count),
      // A dye recipe gives back the one item put in (R565).
      Recipe::Dye(r) => (r.target, 1),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
