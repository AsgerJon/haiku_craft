//! Spec 7.2.3 (L2834): the boats and the raft, 5 planks in a U (R554).
//!
//! APPROX: the spec gives no yield, so one recipe makes one boat.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{BlockKind, ItemKind, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The boat recipes, in the order of `WoodType::WITH_BOAT`.
pub(crate) const BOAT_RECIPES: &[RecipeRow] = &[
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Oak,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Oak),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Spruce),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Birch),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Jungle),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Acacia),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Cherry),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
    )],
    result: ItemKind::Boat(WoodType::DarkOak),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
    )],
    result: ItemKind::Boat(WoodType::PaleOak),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Mangrove),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Poplar),
    count: 1,
  },
  RecipeRow::Shaped {
    pattern: &["P P", "PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Bamboo,
      ))),
    )],
    result: ItemKind::Boat(WoodType::Bamboo),
    count: 1,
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
