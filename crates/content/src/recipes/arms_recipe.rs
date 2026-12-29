//! ArmsRecipe: the crafting recipes that hand the arms of a banner on
//! (7.2.4, L2863, L2864; R652).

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

/// A recipe of two things in any two cells of any grid, and nothing else:
/// an item that bears no arms yet, and a banner whose arms it takes.
///
/// For a shield the banner is any banner, plain or with layers, and is used
/// up (L2864). For a banner it is one of the same colour with layers, and
/// the craft gives two of it: the copy, and the one that was put in
/// (L2863). The crafting grid tells the bare ones from the others and keeps
/// every other property of the item.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmsRecipe {
  /// The recipe's id.
  pub id: RecipeId,
  /// The item that takes the arms, which is also the crafted item.
  pub target: ItemId,
  /// How many are crafted: two for a banner, one for a shield.
  pub count: u8,
  /// The slot of the bare item: `target` and nothing else.
  pub base: Ingredient,
  /// The slot of the banner that gives its arms.
  pub banner: Ingredient,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmsRecipe {
  /// Whether the recipe copies a banner, and does not adorn a shield.
  pub fn copies(&self) -> bool {
    self.base == self.banner
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
