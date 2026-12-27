//! Spec 7.2.3 (L2834): the boats and the raft with a chest, each of a
//! chest and the boat of its wood, in any layout (R568).
//!
//! APPROX: the spec gives no yield, so one recipe makes one, as the boat
//! recipes do (R554).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{BlockKind, ItemKind, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chest that goes into the boat.
const CHEST: IngredientRow =
  IngredientRow::Item(ItemKind::Block(BlockKind::Chest));

/// The recipes of the boats with a chest, in the order of
/// `WoodType::WITH_BOAT`.
pub(crate) const CHEST_BOAT_RECIPES: &[RecipeRow] = &[
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Oak)),
    ],
    result: ItemKind::ChestBoat(WoodType::Oak),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Spruce)),
    ],
    result: ItemKind::ChestBoat(WoodType::Spruce),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Birch)),
    ],
    result: ItemKind::ChestBoat(WoodType::Birch),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Jungle)),
    ],
    result: ItemKind::ChestBoat(WoodType::Jungle),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Acacia)),
    ],
    result: ItemKind::ChestBoat(WoodType::Acacia),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Cherry)),
    ],
    result: ItemKind::ChestBoat(WoodType::Cherry),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::DarkOak)),
    ],
    result: ItemKind::ChestBoat(WoodType::DarkOak),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::PaleOak)),
    ],
    result: ItemKind::ChestBoat(WoodType::PaleOak),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Mangrove)),
    ],
    result: ItemKind::ChestBoat(WoodType::Mangrove),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Poplar)),
    ],
    result: ItemKind::ChestBoat(WoodType::Poplar),
    count: 1,
  },
  RecipeRow::Shapeless {
    ingredients: &[
      CHEST,
      IngredientRow::Item(ItemKind::Boat(WoodType::Bamboo)),
    ],
    result: ItemKind::ChestBoat(WoodType::Bamboo),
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
