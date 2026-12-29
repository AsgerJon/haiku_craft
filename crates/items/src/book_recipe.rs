//! BookRecipe: one recipe the recipe book can list (Spec 7.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, Ingredient, ItemId, Recipe, RecipeId};

use crate::RecipeStation;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A crafting recipe or a cooking recipe, by its place in the catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BookRecipe {
  /// A crafting-grid recipe, by its id in `RecipeBook` (L2805).
  Crafting(RecipeId),
  /// A cooking recipe, by its index in `CookingBook::all` (L2895).
  Cooking(usize),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BookRecipe {
  /// The station tab that lists this recipe (L3095).
  pub fn station(self, c: &Content) -> RecipeStation {
    match self {
      BookRecipe::Crafting(_) => RecipeStation::Crafting,
      BookRecipe::Cooking(j) => {
        RecipeStation::of_kind(c.cooking.all()[j].kind)
      }
    }
  }

  /// The item one craft or cook yields.
  pub fn result(self, c: &Content) -> ItemId {
    match self {
      BookRecipe::Crafting(id) => c.recipes.get(id).result().0,
      BookRecipe::Cooking(j) => c.cooking.all()[j].result,
    }
  }

  /// Whether the recipe book lists the recipe. It does not list the copying
  /// of a banner (APPROX, R652): the book knows items and not what is on
  /// them, so it would offer it for any two banners of one colour.
  pub fn is_listed(self, c: &Content) -> bool {
    match self {
      BookRecipe::Crafting(id) => match c.recipes.get(id) {
        Recipe::Arms(r) => !r.copies(),
        _ => true,
      },
      BookRecipe::Cooking(_) => true,
    }
  }

  /// The ingredient slots of the recipe, one item each.
  pub fn ingredients(self, c: &Content) -> Vec<&Ingredient> {
    match self {
      BookRecipe::Crafting(id) => match c.recipes.get(id) {
        Recipe::Shaped(r) => r.cells.iter().flatten().collect(),
        Recipe::Shapeless(r) => r.ingredients.iter().collect(),
        // APPROX: the book lists a dye recipe as the item and one dye,
        // the least it takes; the spec says nothing of the book (R565).
        Recipe::Dye(r) => vec![&r.base, &r.dye],
        Recipe::Arms(r) => vec![&r.base, &r.banner],
      },
      BookRecipe::Cooking(j) => vec![&c.cooking.all()[j].input],
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, CookingKind, ItemKind};

  #[test]
  fn r652_the_book_lists_the_shield_with_arms_and_no_copies() {
    let c = Content::get();
    let arms = c.recipes.all().iter().filter_map(|r| match r {
      Recipe::Arms(r) => Some(BookRecipe::Crafting(r.id)),
      _ => None,
    });
    let listed: Vec<ItemId> =
      arms.filter(|e| e.is_listed(c)).map(|e| e.result(c)).collect();
    assert_eq!(listed, vec![c.items.id(ItemKind::Shield)]);
  }

  #[test]
  fn r404_a_wet_sponge_smelt_is_one_furnace_entry() {
    let c = Content::get();
    let wet = c.items.id(ItemKind::Block(BlockKind::WetSponge));
    let sponge = c.items.id(ItemKind::Block(BlockKind::Sponge));
    let j = c
      .cooking
      .all()
      .iter()
      .position(|r| r.kind == CookingKind::Smelting && r.input.matches(wet))
      .expect("a wet sponge smelt (L2935)");
    let entry = BookRecipe::Cooking(j);
    assert_eq!(entry.station(c), RecipeStation::Furnace, "the furnace tab");
    assert_eq!(entry.ingredients(c).len(), 1, "one input (L2935)");
    assert_eq!(entry.result(c), sponge, "the sponge (L2935)");
  }
}
