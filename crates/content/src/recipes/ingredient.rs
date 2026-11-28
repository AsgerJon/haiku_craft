//! Ingredient: the items one recipe slot accepts.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ItemId;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A set of accepted items, sorted by id and without repeats.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Ingredient {
  /// The accepted items, ascending by `ItemId`.
  pub items: Vec<ItemId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Ingredient {
  /// An ingredient accepting `items`, sorted and deduplicated.
  ///
  /// # Panics
  ///
  /// When `items` is empty.
  pub fn new(mut items: Vec<ItemId>) -> Ingredient {
    assert!(!items.is_empty(), "an ingredient accepts at least one item");
    items.sort_by_key(|i| i.0);
    items.dedup();
    Ingredient { items }
  }

  /// Whether `item` fits this slot.
  pub fn matches(&self, item: ItemId) -> bool {
    self.items.binary_search_by_key(&item.0, |i| i.0).is_ok()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn matches_any_listed_item() {
    let ing = Ingredient::new(vec![ItemId(9), ItemId(2), ItemId(9)]);
    assert_eq!(ing.items, vec![ItemId(2), ItemId(9)]);
    assert!(ing.matches(ItemId(9)));
    assert!(!ing.matches(ItemId(3)));
  }
}
