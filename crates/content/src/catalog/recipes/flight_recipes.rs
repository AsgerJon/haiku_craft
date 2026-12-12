//! Spec 7.2.3 (L2869): the firework rockets, of paper and one to three
//! gunpowder, three at a time (R558). Rockets with stars are a gap.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::ItemKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Paper, the body of a rocket.
const PAPER: IngredientRow = IngredientRow::Item(ItemKind::Paper);

/// Gunpowder, of which each adds to the flight.
const POWDER: IngredientRow = IngredientRow::Item(ItemKind::Gunpowder);

/// The rocket recipes, by flight duration.
pub(crate) const FLIGHT_RECIPES: &[RecipeRow] = &[
  RecipeRow::Shapeless {
    ingredients: &[PAPER, POWDER],
    result: ItemKind::FireworkRocket(1),
    count: 3,
  },
  RecipeRow::Shapeless {
    ingredients: &[PAPER, POWDER, POWDER],
    result: ItemKind::FireworkRocket(2),
    count: 3,
  },
  RecipeRow::Shapeless {
    ingredients: &[PAPER, POWDER, POWDER, POWDER],
    result: ItemKind::FireworkRocket(3),
    count: 3,
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
