//! ShapedRecipe: a crafting recipe with a fixed layout (Spec 7.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Ingredient, ItemId, RecipeId};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A pattern trimmed to its bounding box, at most 3 by 3 (L2807).
///
/// The crafting grid also accepts it mirrored left to right.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapedRecipe {
  /// The recipe's id.
  pub id: RecipeId,
  /// Pattern width, 1 to 3.
  pub width: u8,
  /// Pattern height, 1 to 3.
  pub height: u8,
  /// Row-major cells; `None` must stay empty.
  pub cells: Vec<Option<Ingredient>>,
  /// The crafted item.
  pub result: ItemId,
  /// How many are crafted.
  pub count: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
