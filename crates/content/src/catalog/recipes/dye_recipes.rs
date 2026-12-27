//! Elytra spec, "Leather armor dyeing (vanilla)" and "Addition: dyeable
//! elytra": expected rows 5 (R565).
//!
//! One dye recipe for each dyeable item: the four leather armour pieces
//! and the Elytra. The spec's other two, leather horse armour and wolf
//! armour, are not items of this catalog. The dyes are the Dyes tag, the
//! spec's `#minecraft:dyes`.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{ArmorMaterial, ArmorPiece, ItemKind, ItemTag};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Any dye, the second ingredient of every dye recipe.
const DYES: IngredientRow = IngredientRow::Tag(ItemTag::Dyes);

/// The dye recipes, one for each dyeable item (R565).
pub(crate) const DYE_RECIPES: &[RecipeRow] = &[
  // Leather Helmet plus dyes.
  RecipeRow::Dye {
    target: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
    dye: DYES,
  },
  // Leather Chestplate plus dyes.
  RecipeRow::Dye {
    target: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
    dye: DYES,
  },
  // Leather Leggings plus dyes.
  RecipeRow::Dye {
    target: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Leather),
    dye: DYES,
  },
  // Leather Boots plus dyes.
  RecipeRow::Dye {
    target: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather),
    dye: DYES,
  },
  // Elytra plus dyes: the addition of the elytra spec.
  RecipeRow::Dye {
    target: ItemKind::Elytra,
    dye: DYES,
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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{is_dyeable, Content, DyeColor, Recipe};

  /// The item each row dyes, in row order.
  fn targets() -> Vec<ItemKind> {
    DYE_RECIPES
      .iter()
      .map(|row| match *row {
        RecipeRow::Dye { target, .. } => target,
        other => panic!("{other:?} is not a dye recipe"),
      })
      .collect()
  }

  #[test]
  fn r565_every_dyeable_item_has_exactly_one_dye_recipe() {
    let rows = targets();
    assert_eq!(rows.len(), 5, "four leather pieces and the Elytra");
    for kind in ItemKind::all_without_blocks() {
      let count = rows.iter().filter(|t| **t == kind).count();
      let want = usize::from(is_dyeable(kind));
      assert_eq!(count, want, "{kind:?}");
    }
  }

  #[test]
  fn r565_the_book_holds_the_dye_recipes_with_all_16_dyes() {
    let c = Content::get();
    let dye_recipes: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter_map(|recipe| match recipe {
        Recipe::Dye(r) => Some(r),
        _ => None,
      })
      .collect();
    assert_eq!(dye_recipes.len(), 5);
    for r in dye_recipes {
      assert!(is_dyeable(c.items.def(r.target).kind));
      assert_eq!(r.base.items, vec![r.target], "the item itself");
      assert_eq!(r.dye.items.len(), 16, "any of the 16 dyes");
      for dye in DyeColor::ALL {
        assert!(r.dye.matches(c.items.id(ItemKind::Dye(dye))), "{dye:?}");
      }
      assert!(!r.dye.matches(r.target), "the item is no dye");
    }
  }

  #[test]
  fn r565_a_dye_recipe_gives_one_of_its_item() {
    let c = Content::get();
    let elytra = c.items.id(ItemKind::Elytra);
    let recipe = c
      .recipes
      .all()
      .iter()
      .find(|r| matches!(r, Recipe::Dye(d) if d.target == elytra))
      .expect("the Elytra has a dye recipe");
    assert_eq!(recipe.result(), (elytra, 1), "a single item");
  }
}
