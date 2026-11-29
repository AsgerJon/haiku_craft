//! StonecuttingBook: every stonecutter conversion, found by input.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use crate::recipes::stonecutting_row::StonecuttingRow;
use crate::{ItemId, ItemRegistry, StonecuttingRecipe};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Stonecutter conversions, grouped by input (Spec 7.3).
#[derive(Clone, Debug, PartialEq)]
pub struct StonecuttingBook {
  recipes: Vec<StonecuttingRecipe>,
  index: HashMap<ItemId, Vec<usize>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StonecuttingBook {
  /// Resolves `rows` in order.
  ///
  /// # Panics
  ///
  /// When an item is not registered, a count is 0, or one input
  /// offers the same result twice.
  pub(crate) fn build(
    items: &ItemRegistry,
    rows: &[StonecuttingRow],
  ) -> StonecuttingBook {
    let mut book = StonecuttingBook {
      recipes: Vec::new(),
      index: HashMap::new(),
    };
    for row in rows {
      assert!(row.count > 0, "{:?}: a use yields nothing", row.result);
      let recipe = StonecuttingRecipe {
        input: items.id(row.input),
        result: items.id(row.result),
        count: row.count,
      };
      let slots = book.index.entry(recipe.input).or_default();
      assert!(
        slots
          .iter()
          .all(|&i| book.recipes[i].result != recipe.result),
        "{:?}: two conversions give {:?}",
        row.input,
        row.result
      );
      slots.push(book.recipes.len());
      book.recipes.push(recipe);
    }
    book
  }

  /// The conversions `input` offers, in table order.
  ///
  /// The list is empty when the table has no row for `input`.
  pub fn options(&self, input: ItemId) -> Vec<&StonecuttingRecipe> {
    self
      .index
      .get(&input)
      .into_iter()
      .flatten()
      .map(|&i| &self.recipes[i])
      .collect()
  }

  /// Every conversion, in table order.
  pub fn all(&self) -> &[StonecuttingRecipe] {
    &self.recipes
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
