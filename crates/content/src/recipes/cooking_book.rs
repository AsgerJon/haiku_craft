//! CookingBook: every furnace-style recipe.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use crate::recipes::cooking_row::CookingRow;
use crate::{CookingKind, CookingRecipe, ItemId, ItemRegistry, TagRegistry};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Cooking recipes, found by station kind and input (Spec 7.4).
#[derive(Clone, Debug, PartialEq)]
pub struct CookingBook {
  recipes: Vec<CookingRecipe>,
  index: HashMap<(CookingKind, ItemId), usize>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CookingBook {
  /// Resolves `tables` in order.
  ///
  /// # Panics
  ///
  /// When an item is not registered, a time is 0, experience is
  /// negative, or two recipes of one kind accept the same input.
  pub(crate) fn build(
    items: &ItemRegistry,
    tags: &TagRegistry,
    tables: &[&[CookingRow]],
  ) -> CookingBook {
    let mut book = CookingBook {
      recipes: Vec::new(),
      index: HashMap::new(),
    };
    for table in tables {
      for row in table.iter() {
        assert!(row.ticks > 0, "{:?}: cooking takes time", row.result);
        assert!(row.xp >= 0.0, "{:?}: experience is negative", row.result);
        let recipe = CookingRecipe {
          kind: row.kind,
          input: row.input.resolve(items, tags),
          result: items.id(row.result),
          xp: row.xp,
          ticks: row.ticks,
        };
        let slot = book.recipes.len();
        for &item in &recipe.input.items {
          assert!(
            book.index.insert((row.kind, item), slot).is_none(),
            "{:?}: two {:?} recipes accept {}",
            row.result,
            row.kind,
            items.def(item).name
          );
        }
        book.recipes.push(recipe);
      }
    }
    book
  }

  /// The recipe of `kind` that accepts `item`, if any.
  pub fn find(
    &self,
    kind: CookingKind,
    item: ItemId,
  ) -> Option<&CookingRecipe> {
    self.index.get(&(kind, item)).map(|&i| &self.recipes[i])
  }

  /// Every recipe, in table order.
  pub fn all(&self) -> &[CookingRecipe] {
    &self.recipes
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
