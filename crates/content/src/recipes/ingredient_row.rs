//! IngredientRow: an ingredient as a catalog row writes it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Ingredient, ItemKind, ItemRegistry, ItemTag, TagRegistry};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One item, a list of items, or an item group (L2797).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum IngredientRow {
  /// Exactly this item.
  Item(ItemKind),
  /// Any of these items.
  AnyOf(&'static [ItemKind]),
  /// Any member of this tag ("any plank").
  Tag(ItemTag),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl IngredientRow {
  /// The ingredient with every item resolved to its id.
  ///
  /// # Panics
  ///
  /// When an item is not registered or the tag is empty.
  pub fn resolve(
    &self,
    items: &ItemRegistry,
    tags: &TagRegistry,
  ) -> Ingredient {
    let ids = match *self {
      IngredientRow::Item(kind) => vec![items.id(kind)],
      IngredientRow::AnyOf(kinds) => {
        kinds.iter().map(|&k| items.id(k)).collect()
      }
      IngredientRow::Tag(tag) => {
        let members = tags.items(tag);
        assert!(!members.is_empty(), "item tag {tag:?} has no members");
        members.to_vec()
      }
    };
    Ingredient::new(ids)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
