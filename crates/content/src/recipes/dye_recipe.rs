//! DyeRecipe: the crafting recipe that dyes one item (elytra spec,
//! "Leather armor dyeing (vanilla)", Recipe match; R565).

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

/// The dye recipe of one dyeable item: in any cells of any grid, exactly
/// one item of `target` plus one or more dyes and nothing else (elytra
/// spec: "shapeless, any grid size. It needs at least 2 items").
///
/// One craft gives a single item of `target`, which is the item put in
/// with a new colour. The crafting grid mixes the colour and keeps every
/// other property of the item.
#[derive(Clone, Debug, PartialEq)]
pub struct DyeRecipe {
  /// The recipe's id.
  pub id: RecipeId,
  /// The item that is dyed, which is also the crafted item.
  pub target: ItemId,
  /// The slot of the item itself: `target` and nothing else.
  pub base: Ingredient,
  /// The slot of each dye: any dye item, once or more.
  pub dye: Ingredient,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
