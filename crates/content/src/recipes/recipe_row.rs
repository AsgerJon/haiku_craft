//! RecipeRow: a crafting recipe as a catalog row writes it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One crafting recipe of catalog/recipes (Spec 7.2).
///
/// A shaped pattern is a list of rows, top first, trimmed to its
/// bounding box; a space is an empty cell and every other character
/// is a key letter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum RecipeRow {
  /// A fixed layout (L2807).
  Shaped {
    /// Rows of key letters, 1 to 3 rows of equal width 1 to 3.
    pattern: &'static [&'static str],
    /// What each letter stands for.
    key: &'static [(char, IngredientRow)],
    /// The crafted item.
    result: ItemKind,
    /// How many are crafted.
    count: u8,
  },
  /// Any layout (L2808).
  Shapeless {
    /// One entry per consumed item, 1 to 9.
    ingredients: &'static [IngredientRow],
    /// The crafted item.
    result: ItemKind,
    /// How many are crafted.
    count: u8,
  },
  /// One item plus one or more dyes, in any layout (elytra spec, Recipe
  /// match; R565). One craft gives the item back, dyed.
  Dye {
    /// The item that is dyed.
    target: ItemKind,
    /// What counts as a dye.
    dye: IngredientRow,
  },
  /// A bare item and a banner whose arms it takes, in any two cells
  /// (L2863, L2864; R652).
  Arms {
    /// The item that takes the arms.
    target: ItemKind,
    /// How many are crafted.
    count: u8,
    /// The banners that give theirs.
    banner: IngredientRow,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
