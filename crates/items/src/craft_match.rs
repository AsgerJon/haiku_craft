//! CraftMatch: a recipe matched by a grid.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RecipeId;

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The recipe a crafting grid holds and what one craft yields (Spec
/// 7.2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CraftMatch {
  /// The matched recipe.
  pub recipe: RecipeId,
  /// The output of one craft, with its count and stew effect.
  pub result: ItemStack,
  /// Whether a shaped pattern matched only left-right mirrored.
  pub mirrored: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
