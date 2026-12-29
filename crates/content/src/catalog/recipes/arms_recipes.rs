//! The recipes of the banners and of the shield with arms: expected rows 27
//! (R652).
//!
//! - Ten rows make the pattern items. The document leaves their recipes to
//!   a section that has none (L2780), so all ten are our own (APPROX): a
//!   sheet of paper and one thing that goes with the picture. Two of them
//!   had to give way. Paper and gunpowder is the Firework Rocket of flight 1
//!   (L2869), so the Creeper Charge takes two sheets. The catalog has no
//!   compass, so the Globe takes an Empty Map.
//! - Sixteen rows copy a banner with layers, one for each colour (L2863).
//! - One row puts the arms of a banner on a shield (L2864).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{
  BlockKind, DyeColor, ItemKind, ItemTag, PatternItem, RockKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sheet that every pattern item is made of.
const PAPER: IngredientRow = IngredientRow::Item(ItemKind::Paper);

/// A Bone Block.
const BONE: IngredientRow =
  IngredientRow::Item(ItemKind::Block(BlockKind::BoneBlock));

/// A block of red bricks.
const BRICKS: IngredientRow =
  IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Bricks)));

/// Vines.
const VINES: IngredientRow =
  IngredientRow::Item(ItemKind::Block(BlockKind::Vine));

/// Any banner, which a shield takes its arms from (L2864).
const BANNERS: IngredientRow = IngredientRow::AnyOf(&[
  ItemKind::Block(BlockKind::Banner(DyeColor::White)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Orange)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Magenta)),
  ItemKind::Block(BlockKind::Banner(DyeColor::LightBlue)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Yellow)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Lime)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Pink)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Gray)),
  ItemKind::Block(BlockKind::Banner(DyeColor::LightGray)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Cyan)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Purple)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Blue)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Brown)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Green)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Red)),
  ItemKind::Block(BlockKind::Banner(DyeColor::Black)),
]);

/// The recipes of this file, in the order of the notes above (R652).
pub(crate) const ARMS_RECIPES: &[RecipeRow] = &[
  sheet(
    PatternItem::FlowerCharge,
    &[PAPER, IngredientRow::Tag(ItemTag::SmallFlowers)],
  ),
  // Two sheets, since one makes a rocket.
  sheet(
    PatternItem::CreeperCharge,
    &[PAPER, PAPER, IngredientRow::Item(ItemKind::Gunpowder)],
  ),
  sheet(PatternItem::SkullCharge, &[PAPER, BONE]),
  sheet(
    PatternItem::Thing,
    &[PAPER, IngredientRow::Item(ItemKind::EyeOfEnder)],
  ),
  sheet(
    PatternItem::Globe,
    &[PAPER, IngredientRow::Item(ItemKind::EmptyMap)],
  ),
  sheet(
    PatternItem::Snout,
    &[PAPER, IngredientRow::Item(ItemKind::GoldIngot)],
  ),
  sheet(
    PatternItem::Flow,
    &[PAPER, IngredientRow::Item(ItemKind::PrismarineCrystals)],
  ),
  sheet(
    PatternItem::Guster,
    &[PAPER, IngredientRow::Item(ItemKind::WindCharge)],
  ),
  sheet(PatternItem::FieldMasoned, &[PAPER, BRICKS]),
  sheet(PatternItem::BordureIndented, &[PAPER, VINES]),
  copy(DyeColor::White),
  copy(DyeColor::Orange),
  copy(DyeColor::Magenta),
  copy(DyeColor::LightBlue),
  copy(DyeColor::Yellow),
  copy(DyeColor::Lime),
  copy(DyeColor::Pink),
  copy(DyeColor::Gray),
  copy(DyeColor::LightGray),
  copy(DyeColor::Cyan),
  copy(DyeColor::Purple),
  copy(DyeColor::Blue),
  copy(DyeColor::Brown),
  copy(DyeColor::Green),
  copy(DyeColor::Red),
  copy(DyeColor::Black),
  RecipeRow::Arms {
    target: ItemKind::Shield,
    count: 1,
    banner: BANNERS,
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The banner item of `dye`.
const fn banner(dye: DyeColor) -> ItemKind {
  ItemKind::Block(BlockKind::Banner(dye))
}

/// The recipe of the pattern item `item` from `ingredients`, in any layout.
const fn sheet(
  item: PatternItem,
  ingredients: &'static [IngredientRow],
) -> RecipeRow {
  RecipeRow::Shapeless {
    ingredients,
    result: ItemKind::BannerPattern(item),
    count: 1,
  }
}

/// The recipe that copies a banner of `dye`: the copy, and the one that was
/// put in (L2863).
const fn copy(dye: DyeColor) -> RecipeRow {
  RecipeRow::Arms {
    target: banner(dye),
    count: 2,
    banner: IngredientRow::Item(banner(dye)),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{Content, Recipe};

  #[test]
  fn r652_there_are_ten_sheets_sixteen_copies_and_one_shield() {
    assert_eq!(ARMS_RECIPES.len(), 27);
    let c = Content::get();
    for item in PatternItem::ALL {
      let id = c.items.id(ItemKind::BannerPattern(item));
      let made = c
        .recipes
        .all()
        .iter()
        .filter(|r| r.result() == (id, 1))
        .count();
      assert_eq!(made, 1, "{item:?}");
    }
    let arms: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter_map(|r| match r {
        Recipe::Arms(r) => Some(r),
        _ => None,
      })
      .collect();
    let copies = arms.iter().filter(|r| r.copies()).count();
    assert_eq!((copies, arms.len()), (16, 17), "L2863, L2864");
    for dye in DyeColor::ALL {
      let id = c.items.id(banner(dye));
      let shield = arms.last().expect("the shield comes last");
      assert!(shield.banner.matches(id), "a shield takes {dye:?}");
      let own = arms.iter().find(|r| r.target == id);
      assert_eq!(own.map(|r| r.count), Some(2), "{dye:?}");
    }
  }

  #[test]
  fn r652_no_older_recipe_takes_the_things_of_a_sheet() {
    // A shapeless recipe is found by what lies in the grid, and the first
    // of the book wins, so each sheet needs a set of its own.
    let c = Content::get();
    let sets: Vec<_> = c
      .recipes
      .all()
      .iter()
      .filter_map(|r| match r {
        Recipe::Shapeless(r) => Some(r),
        _ => None,
      })
      .collect();
    for item in PatternItem::ALL {
      let id = c.items.id(ItemKind::BannerPattern(item));
      let own = sets.iter().find(|r| r.result == id).expect("a recipe");
      let same = sets.iter().filter(|r| {
        r.ingredients.len() == own.ingredients.len()
          && r.ingredients.iter().zip(&own.ingredients).all(|(a, b)| {
            a.items.iter().any(|i| b.matches(*i))
          })
      });
      assert_eq!(same.count(), 1, "{item:?}");
    }
  }
}
