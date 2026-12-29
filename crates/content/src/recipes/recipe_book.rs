//! RecipeBook: every crafting recipe.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{
  Ingredient, ItemKind, ItemRegistry, Recipe, RecipeId, ShapedRecipe,
  ShapelessRecipe, TagRegistry,
};
use crate::{ArmsRecipe, DyeRecipe};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest grid side, the Crafting Table's 3 (L2805).
const GRID_SIDE: usize = 3;

/// The most ingredients a shapeless recipe can use (3 by 3).
const GRID_CELLS: usize = GRID_SIDE * GRID_SIDE;

/// The pattern character of an empty cell.
const EMPTY_CELL: char = ' ';

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The crafting recipes, indexed by `RecipeId` (Spec 7.2).
#[derive(Clone, Debug, PartialEq)]
pub struct RecipeBook {
  recipes: Vec<Recipe>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RecipeBook {
  /// Resolves `tables` in order; ids follow that order.
  ///
  /// # Panics
  ///
  /// When a pattern is empty, ragged, larger than 3 by 3, or not
  /// trimmed, a letter has no key or a key no letter, a count is 0, a
  /// shapeless recipe has 0 or more than 9 ingredients, an item is
  /// not registered, or the item of a dye recipe is itself a dye.
  pub(crate) fn build(
    items: &ItemRegistry,
    tags: &TagRegistry,
    tables: &[&[RecipeRow]],
  ) -> RecipeBook {
    let mut recipes = Vec::new();
    for table in tables {
      for row in table.iter() {
        let id = RecipeId(
          u16::try_from(recipes.len()).expect("fewer than 65,536 recipes"),
        );
        recipes.push(resolve(row, id, items, tags));
      }
    }
    RecipeBook { recipes }
  }

  /// Every recipe; the index is the `RecipeId`.
  pub fn all(&self) -> &[Recipe] {
    &self.recipes
  }

  /// The recipe `id`.
  ///
  /// # Panics
  ///
  /// When `id` is not a recipe.
  pub fn get(&self, id: RecipeId) -> &Recipe {
    self
      .recipes
      .get(id.index())
      .unwrap_or_else(|| panic!("{id:?} is not a recipe"))
  }
}

/// One row as a `Recipe`.
fn resolve(
  row: &RecipeRow,
  id: RecipeId,
  items: &ItemRegistry,
  tags: &TagRegistry,
) -> Recipe {
  match *row {
    RecipeRow::Shaped {
      pattern,
      key,
      result,
      count,
    } => {
      assert!(count > 0, "{result:?}: a recipe crafts at least one");
      check_pattern(pattern, key, result);
      let width = pattern[0].chars().count();
      let mut cells: Vec<Option<Ingredient>> = Vec::new();
      for line in pattern {
        for c in line.chars() {
          if c == EMPTY_CELL {
            cells.push(None);
            continue;
          }
          let (_, ing) = key
            .iter()
            .find(|(k, _)| *k == c)
            .expect("check_pattern found every letter");
          cells.push(Some(ing.resolve(items, tags)));
        }
      }
      Recipe::Shaped(ShapedRecipe {
        id,
        width: width as u8,
        height: pattern.len() as u8,
        cells,
        result: items.id(result),
        count,
      })
    }
    RecipeRow::Shapeless {
      ingredients,
      result,
      count,
    } => {
      assert!(count > 0, "{result:?}: a recipe crafts at least one");
      assert!(
        (1..=GRID_CELLS).contains(&ingredients.len()),
        "{result:?}: a shapeless recipe takes 1 to 9 ingredients"
      );
      Recipe::Shapeless(ShapelessRecipe {
        id,
        ingredients: ingredients
          .iter()
          .map(|i| i.resolve(items, tags))
          .collect(),
        result: items.id(result),
        count,
      })
    }
    RecipeRow::Dye { target, dye } => {
      let item = items.id(target);
      let dye = dye.resolve(items, tags);
      assert!(!dye.matches(item), "{target:?}: the dyed item is a dye");
      Recipe::Dye(DyeRecipe {
        id,
        target: item,
        base: Ingredient::new(vec![item]),
        dye,
      })
    }
    RecipeRow::Arms {
      target,
      count,
      banner,
    } => {
      assert!(count > 0, "{target:?}: a recipe crafts at least one");
      let item = items.id(target);
      Recipe::Arms(ArmsRecipe {
        id,
        target: item,
        count,
        base: Ingredient::new(vec![item]),
        banner: banner.resolve(items, tags),
      })
    }
  }
}

/// Checks a shaped pattern and its key.
///
/// # Panics
///
/// As `RecipeBook::build` describes.
fn check_pattern(
  pattern: &[&str],
  key: &[(char, IngredientRow)],
  result: ItemKind,
) {
  let height = pattern.len();
  assert!(
    (1..=GRID_SIDE).contains(&height),
    "{result:?}: a pattern has 1 to 3 rows"
  );
  let width = pattern[0].chars().count();
  assert!(
    (1..=GRID_SIDE).contains(&width),
    "{result:?}: a pattern is 1 to 3 wide"
  );
  for line in pattern {
    assert_eq!(
      line.chars().count(),
      width,
      "{result:?}: pattern rows differ in width"
    );
    for c in line.chars() {
      assert!(
        c == EMPTY_CELL || key.iter().any(|(k, _)| *k == c),
        "{result:?}: letter {c:?} has no key"
      );
    }
  }
  for (i, (k, _)) in key.iter().enumerate() {
    assert!(*k != EMPTY_CELL, "{result:?}: a space cannot be a key");
    assert!(
      !key[i + 1..].iter().any(|(j, _)| j == k),
      "{result:?}: key {k:?} appears twice"
    );
    assert!(
      pattern.iter().any(|line| line.contains(*k)),
      "{result:?}: key {k:?} is unused"
    );
  }
  let blank_row = |line: &str| line.chars().all(|c| c == EMPTY_CELL);
  let blank_col = |x: usize| {
    pattern
      .iter()
      .all(|line| line.chars().nth(x) == Some(EMPTY_CELL))
  };
  assert!(
    !blank_row(pattern[0]) && !blank_row(pattern[height - 1]),
    "{result:?}: the pattern is not trimmed to its rows"
  );
  assert!(
    !blank_col(0) && !blank_col(width - 1),
    "{result:?}: the pattern is not trimmed to its columns"
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
