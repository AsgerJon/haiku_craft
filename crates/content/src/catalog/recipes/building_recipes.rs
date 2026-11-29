//! Spec 7.2.3 (L2827-L2858): expected rows one per v1 recipe of 7.2.3.
//!
//! Shaped and shapeless rows whose result is a v1 item; recipes for DEFER or
//! SHOULD results stay out.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{
  BlockKind, CopperStage, DyeColor, FoodKind, ItemKind, ItemTag,
  MineralKind, RockKind, SmallFlower, TallFlower, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Building, redstone, and food recipes (Spec 7.2.3).
pub(crate) const BUILDING_RECIPES: &[RecipeRow] = &[
  // [L2831] Oak Planks: 1 Oak Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Oak,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Oak)),
    count: 4,
  },
  // [L2831] Spruce Planks: 1 Spruce Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Spruce,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Spruce)),
    count: 4,
  },
  // [L2831] Birch Planks: 1 Birch Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Birch,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Birch)),
    count: 4,
  },
  // [L2831] Jungle Planks: 1 Jungle Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Jungle,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Jungle)),
    count: 4,
  },
  // [L2831] Acacia Planks: 1 Acacia Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Acacia,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Acacia)),
    count: 4,
  },
  // [L2831] Cherry Planks: 1 Cherry Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Cherry,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Cherry)),
    count: 4,
  },
  // [L2831] Dark Oak Planks: 1 Dark Oak Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::DarkOak,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::DarkOak)),
    count: 4,
  },
  // [L2831] Pale Oak Planks: 1 Pale Oak Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::PaleOak,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::PaleOak)),
    count: 4,
  },
  // [L2831] Mangrove Planks: 1 Mangrove Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Mangrove,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Mangrove)),
    count: 4,
  },
  // [L2831] Poplar Planks: 1 Poplar Log gives 4.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Log(
      WoodType::Poplar,
    )))],
    result: ItemKind::Block(BlockKind::Planks(WoodType::Poplar)),
    count: 4,
  },
  // [L2831] Oak Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Oak))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Oak)),
    count: 3,
  },
  // [L2831] Spruce Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Spruce))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Spruce)),
    count: 3,
  },
  // [L2831] Birch Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Birch))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Birch)),
    count: 3,
  },
  // [L2831] Jungle Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Jungle))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Jungle)),
    count: 3,
  },
  // [L2831] Acacia Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Acacia))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Acacia)),
    count: 3,
  },
  // [L2831] Cherry Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Cherry))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Cherry)),
    count: 3,
  },
  // [L2831] Dark Oak Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(
        WoodType::DarkOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::DarkOak)),
    count: 3,
  },
  // [L2831] Pale Oak Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(
        WoodType::PaleOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::PaleOak)),
    count: 3,
  },
  // [L2831] Mangrove Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(
        WoodType::Mangrove,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Mangrove)),
    count: 3,
  },
  // [L2831] Poplar Wood: 4 logs in a square give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::Log(WoodType::Poplar))),
    )],
    result: ItemKind::Block(BlockKind::Wood(WoodType::Poplar)),
    count: 3,
  },
  // [L2831] Stripped Oak Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Oak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Oak)),
    count: 3,
  },
  // [L2831] Stripped Spruce Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Spruce,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Spruce)),
    count: 3,
  },
  // [L2831] Stripped Birch Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Birch,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Birch)),
    count: 3,
  },
  // [L2831] Stripped Jungle Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Jungle,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Jungle)),
    count: 3,
  },
  // [L2831] Stripped Acacia Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Acacia,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Acacia)),
    count: 3,
  },
  // [L2831] Stripped Cherry Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Cherry,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Cherry)),
    count: 3,
  },
  // [L2831] Stripped Dark Oak Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::DarkOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::DarkOak)),
    count: 3,
  },
  // [L2831] Stripped Pale Oak Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::PaleOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::PaleOak)),
    count: 3,
  },
  // [L2831] Stripped Mangrove Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Mangrove,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Mangrove)),
    count: 3,
  },
  // [L2831] Stripped Poplar Wood: 4 stripped logs give 3.
  RecipeRow::Shaped {
    pattern: &["LL", "LL"],
    key: &[(
      'L',
      IngredientRow::Item(ItemKind::Block(BlockKind::StrippedLog(
        WoodType::Poplar,
      ))),
    )],
    result: ItemKind::Block(BlockKind::StrippedWood(WoodType::Poplar)),
    count: 3,
  },
  // [L2832] Stick: 2 planks vertically give 4.
  RecipeRow::Shaped {
    pattern: &["P", "P"],
    key: &[('P', IngredientRow::Tag(ItemTag::Planks))],
    result: ItemKind::Stick,
    count: 4,
  },
  // [L2833] Crafting Table: 4 planks in a square.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["PP", "PP"],
    key: &[('P', IngredientRow::Tag(ItemTag::Planks))],
    result: ItemKind::Block(BlockKind::CraftingTable),
    count: 1,
  },
  // [L2833] Chest: 8 planks in a ring.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["PPP", "P P", "PPP"],
    key: &[('P', IngredientRow::Tag(ItemTag::Planks))],
    result: ItemKind::Block(BlockKind::Chest),
    count: 1,
  },
  // [L2833] Bowl: 3 planks in a V, yields 4.
  RecipeRow::Shaped {
    pattern: &["P P", " P "],
    key: &[('P', IngredientRow::Tag(ItemTag::Planks))],
    result: ItemKind::Bowl,
    count: 4,
  },
  // [L2833] Bookshelf: 6 planks and 3 books.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Tag(ItemTag::Planks),
      IngredientRow::Tag(ItemTag::Planks),
      IngredientRow::Tag(ItemTag::Planks),
      IngredientRow::Tag(ItemTag::Planks),
      IngredientRow::Tag(ItemTag::Planks),
      IngredientRow::Tag(ItemTag::Planks),
      IngredientRow::Item(ItemKind::Book),
      IngredientRow::Item(ItemKind::Book),
      IngredientRow::Item(ItemKind::Book),
    ],
    result: ItemKind::Block(BlockKind::Bookshelf),
    count: 1,
  },
  // [L2833] Smoker: furnace among 4 logs (cross layout).
  // APPROX: layout not in spec, cross used; no yield, 1 used.
  RecipeRow::Shaped {
    pattern: &[" L ", "LFL", " L "],
    key: &[
      ('L', IngredientRow::Tag(ItemTag::Logs)),
      (
        'F',
        IngredientRow::Item(ItemKind::Block(BlockKind::Furnace)),
      ),
    ],
    result: ItemKind::Block(BlockKind::Smoker),
    count: 1,
  },
  // [L2833] Furnace: 8 stone tool materials in a ring.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["SSS", "S S", "SSS"],
    key: &[('S', IngredientRow::Tag(ItemTag::StoneToolMaterials))],
    result: ItemKind::Block(BlockKind::Furnace),
    count: 1,
  },
  // [L2833] Blast Furnace: furnace, 5 smooth stone, 3 iron ingots.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Furnace)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothStone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothStone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothStone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothStone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothStone,
      ))),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
    ],
    result: ItemKind::Block(BlockKind::BlastFurnace),
    count: 1,
  },
  // [L2834] Oak Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Oak)),
    count: 6,
  },
  // [L2834] Spruce Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Spruce)),
    count: 6,
  },
  // [L2834] Birch Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Birch)),
    count: 6,
  },
  // [L2834] Jungle Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Jungle)),
    count: 6,
  },
  // [L2834] Acacia Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Acacia)),
    count: 6,
  },
  // [L2834] Cherry Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Cherry)),
    count: 6,
  },
  // [L2834] Dark Oak Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::DarkOak)),
    count: 6,
  },
  // [L2834] Pale Oak Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::PaleOak)),
    count: 6,
  },
  // [L2834] Mangrove Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Mangrove)),
    count: 6,
  },
  // [L2834] Poplar Slab: 3 planks across, yields 6.
  RecipeRow::Shaped {
    pattern: &["PPP"],
    key: &[(
      'P',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodSlab(WoodType::Poplar)),
    count: 6,
  },
  // [L2834] Oak Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Oak)),
    count: 4,
  },
  // [L2834] Spruce Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Spruce)),
    count: 4,
  },
  // [L2834] Birch Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Birch)),
    count: 4,
  },
  // [L2834] Jungle Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Jungle)),
    count: 4,
  },
  // [L2834] Acacia Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Acacia)),
    count: 4,
  },
  // [L2834] Cherry Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Cherry)),
    count: 4,
  },
  // [L2834] Dark Oak Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::DarkOak)),
    count: 4,
  },
  // [L2834] Pale Oak Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::PaleOak)),
    count: 4,
  },
  // [L2834] Mangrove Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Mangrove)),
    count: 4,
  },
  // [L2834] Poplar Stairs: 6 planks in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoodStairs(WoodType::Poplar)),
    count: 4,
  },
  // [L2834] Oak Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Oak)),
    count: 3,
  },
  // [L2834] Spruce Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Spruce)),
    count: 3,
  },
  // [L2834] Birch Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Birch)),
    count: 3,
  },
  // [L2834] Jungle Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Jungle)),
    count: 3,
  },
  // [L2834] Acacia Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Acacia)),
    count: 3,
  },
  // [L2834] Cherry Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Cherry)),
    count: 3,
  },
  // [L2834] Dark Oak Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::DarkOak)),
    count: 3,
  },
  // [L2834] Pale Oak Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::PaleOak)),
    count: 3,
  },
  // [L2834] Mangrove Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Mangrove)),
    count: 3,
  },
  // [L2834] Poplar Fence: 4 planks and 2 sticks, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::Fence(WoodType::Poplar)),
    count: 3,
  },
  // [L2834] Oak Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(WoodType::Oak))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Oak)),
    count: 1,
  },
  // [L2834] Spruce Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Spruce,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Spruce)),
    count: 1,
  },
  // [L2834] Birch Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Birch,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Birch)),
    count: 1,
  },
  // [L2834] Jungle Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Jungle,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Jungle)),
    count: 1,
  },
  // [L2834] Acacia Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Acacia,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Acacia)),
    count: 1,
  },
  // [L2834] Cherry Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Cherry,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Cherry)),
    count: 1,
  },
  // [L2834] Dark Oak Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::DarkOak,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::DarkOak)),
    count: 1,
  },
  // [L2834] Pale Oak Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::PaleOak,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::PaleOak)),
    count: 1,
  },
  // [L2834] Mangrove Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Mangrove,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Mangrove)),
    count: 1,
  },
  // [L2834] Poplar Fence Gate: 2 planks and 4 sticks, yields 1.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Planks(
        WoodType::Poplar,
      ))),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
    ],
    result: ItemKind::Block(BlockKind::FenceGate(WoodType::Poplar)),
    count: 1,
  },
  // [L2835] White Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::White,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::White)),
    count: 1,
  },
  // [L2835] Orange Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Orange,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Orange)),
    count: 1,
  },
  // [L2835] Magenta Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Magenta,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Magenta)),
    count: 1,
  },
  // [L2835] Light Blue Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::LightBlue,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::LightBlue)),
    count: 1,
  },
  // [L2835] Yellow Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Yellow,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Yellow)),
    count: 1,
  },
  // [L2835] Lime Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Lime,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Lime)),
    count: 1,
  },
  // [L2835] Pink Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Pink,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Pink)),
    count: 1,
  },
  // [L2835] Gray Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Gray,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Gray)),
    count: 1,
  },
  // [L2835] Light Gray Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::LightGray,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::LightGray)),
    count: 1,
  },
  // [L2835] Cyan Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Cyan,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Cyan)),
    count: 1,
  },
  // [L2835] Purple Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Purple,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Purple)),
    count: 1,
  },
  // [L2835] Blue Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Blue,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Blue)),
    count: 1,
  },
  // [L2835] Brown Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Brown,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Brown)),
    count: 1,
  },
  // [L2835] Green Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Green,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Green)),
    count: 1,
  },
  // [L2835] Red Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Red))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Red)),
    count: 1,
  },
  // [L2835] Black Bed: 3 wool over 3 planks.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WWW", "PPP"],
    key: &[
      (
        'W',
        IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
          DyeColor::Black,
        ))),
      ),
      ('P', IngredientRow::Tag(ItemTag::Planks)),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Black)),
    count: 1,
  },
  // [L2835] White Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::White))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::White))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::White)),
    count: 3,
  },
  // [L2835] Orange Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Orange,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Orange,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Orange)),
    count: 3,
  },
  // [L2835] Magenta Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Magenta,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Magenta,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Magenta)),
    count: 3,
  },
  // [L2835] Light Blue Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightBlue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightBlue,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::LightBlue)),
    count: 3,
  },
  // [L2835] Yellow Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Yellow,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Yellow,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Yellow)),
    count: 3,
  },
  // [L2835] Lime Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Lime))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Lime))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Lime)),
    count: 3,
  },
  // [L2835] Pink Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Pink))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Pink))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Pink)),
    count: 3,
  },
  // [L2835] Gray Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Gray))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Gray))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Gray)),
    count: 3,
  },
  // [L2835] Light Gray Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightGray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightGray,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::LightGray)),
    count: 3,
  },
  // [L2835] Cyan Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Cyan))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Cyan))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Cyan)),
    count: 3,
  },
  // [L2835] Purple Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Purple,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Purple,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Purple)),
    count: 3,
  },
  // [L2835] Blue Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Blue))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Blue))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Blue)),
    count: 3,
  },
  // [L2835] Brown Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Brown))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Brown))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Brown)),
    count: 3,
  },
  // [L2835] Green Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Green))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Green))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Green)),
    count: 3,
  },
  // [L2835] Red Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Red))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Red))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Red)),
    count: 3,
  },
  // [L2835] Black Carpet: 2 wool, yields 3.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Black))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Black))),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Black)),
    count: 3,
  },
  // [L2835] White Wool: 4 string.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::String),
      IngredientRow::Item(ItemKind::String),
      IngredientRow::Item(ItemKind::String),
      IngredientRow::Item(ItemKind::String),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::White)),
    count: 1,
  },
  // [L2835] Dye recolour: White dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::White)),
    count: 1,
  },
  // [L2835] Dye recolour: White dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::White)),
    count: 1,
  },
  // [L2835] Dye recolour: White dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::White)),
    count: 1,
  },
  // [L2835] Dye recolour: Orange dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Orange)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Orange)),
    count: 1,
  },
  // [L2835] Dye recolour: Orange dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Orange)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Orange)),
    count: 1,
  },
  // [L2835] Dye recolour: Orange dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Orange)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Orange)),
    count: 1,
  },
  // [L2835] Dye recolour: Magenta dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Magenta)),
    count: 1,
  },
  // [L2835] Dye recolour: Magenta dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Magenta)),
    count: 1,
  },
  // [L2835] Dye recolour: Magenta dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Magenta)),
    count: 1,
  },
  // [L2835] Dye recolour: Light Blue dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::LightBlue)),
    count: 1,
  },
  // [L2835] Dye recolour: Light Blue dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::LightBlue)),
    count: 1,
  },
  // [L2835] Dye recolour: Light Blue dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::LightBlue)),
    count: 1,
  },
  // [L2835] Dye recolour: Yellow dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Yellow)),
    count: 1,
  },
  // [L2835] Dye recolour: Yellow dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Yellow)),
    count: 1,
  },
  // [L2835] Dye recolour: Yellow dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Yellow)),
    count: 1,
  },
  // [L2835] Dye recolour: Lime dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Lime)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Lime)),
    count: 1,
  },
  // [L2835] Dye recolour: Lime dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Lime)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Lime)),
    count: 1,
  },
  // [L2835] Dye recolour: Lime dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Lime)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Lime)),
    count: 1,
  },
  // [L2835] Dye recolour: Pink dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Pink)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Pink)),
    count: 1,
  },
  // [L2835] Dye recolour: Pink dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Pink)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Pink)),
    count: 1,
  },
  // [L2835] Dye recolour: Pink dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Pink)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Pink)),
    count: 1,
  },
  // [L2835] Dye recolour: Gray dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Gray)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Gray)),
    count: 1,
  },
  // [L2835] Dye recolour: Gray dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Gray)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Gray)),
    count: 1,
  },
  // [L2835] Dye recolour: Gray dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Gray)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Gray)),
    count: 1,
  },
  // [L2835] Dye recolour: Light Gray dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::LightGray)),
    count: 1,
  },
  // [L2835] Dye recolour: Light Gray dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::LightGray)),
    count: 1,
  },
  // [L2835] Dye recolour: Light Gray dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::LightGray)),
    count: 1,
  },
  // [L2835] Dye recolour: Cyan dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Cyan)),
    count: 1,
  },
  // [L2835] Dye recolour: Cyan dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Cyan)),
    count: 1,
  },
  // [L2835] Dye recolour: Cyan dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Cyan)),
    count: 1,
  },
  // [L2835] Dye recolour: Purple dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Purple)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Purple)),
    count: 1,
  },
  // [L2835] Dye recolour: Purple dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Purple)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Purple)),
    count: 1,
  },
  // [L2835] Dye recolour: Purple dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Purple)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Purple)),
    count: 1,
  },
  // [L2835] Dye recolour: Blue dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Blue)),
    count: 1,
  },
  // [L2835] Dye recolour: Blue dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Blue)),
    count: 1,
  },
  // [L2835] Dye recolour: Blue dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Blue)),
    count: 1,
  },
  // [L2835] Dye recolour: Brown dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Brown)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Brown)),
    count: 1,
  },
  // [L2835] Dye recolour: Brown dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Brown)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Brown)),
    count: 1,
  },
  // [L2835] Dye recolour: Brown dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Brown)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Brown)),
    count: 1,
  },
  // [L2835] Dye recolour: Green dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Green)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Green)),
    count: 1,
  },
  // [L2835] Dye recolour: Green dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Green)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Green)),
    count: 1,
  },
  // [L2835] Dye recolour: Green dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Green)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Green)),
    count: 1,
  },
  // [L2835] Dye recolour: Red dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Red)),
    count: 1,
  },
  // [L2835] Dye recolour: Red dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Red)),
    count: 1,
  },
  // [L2835] Dye recolour: Red dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Red)),
    count: 1,
  },
  // [L2835] Dye recolour: Black dye and any wool.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Black)),
      IngredientRow::Tag(ItemTag::Wool),
    ],
    result: ItemKind::Block(BlockKind::Wool(DyeColor::Black)),
    count: 1,
  },
  // [L2835] Dye recolour: Black dye and any carpet.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Black)),
      IngredientRow::Tag(ItemTag::WoolCarpets),
    ],
    result: ItemKind::Block(BlockKind::Carpet(DyeColor::Black)),
    count: 1,
  },
  // [L2835] Dye recolour: Black dye and any bed.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Black)),
      IngredientRow::Tag(ItemTag::Beds),
    ],
    result: ItemKind::Block(BlockKind::Bed(DyeColor::Black)),
    count: 1,
  },
  // [L2835] White Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::White))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::White)),
    count: 6,
  },
  // [L2835] White Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::White))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::White)),
    count: 4,
  },
  // [L2835] Orange Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Orange,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Orange)),
    count: 6,
  },
  // [L2835] Orange Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Orange,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Orange)),
    count: 4,
  },
  // [L2835] Magenta Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Magenta,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Magenta)),
    count: 6,
  },
  // [L2835] Magenta Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Magenta,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Magenta)),
    count: 4,
  },
  // [L2835] Light Blue Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightBlue,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::LightBlue)),
    count: 6,
  },
  // [L2835] Light Blue Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightBlue,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::LightBlue)),
    count: 4,
  },
  // [L2835] Yellow Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Yellow,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Yellow)),
    count: 6,
  },
  // [L2835] Yellow Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Yellow,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Yellow)),
    count: 4,
  },
  // [L2835] Lime Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Lime))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Lime)),
    count: 6,
  },
  // [L2835] Lime Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Lime))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Lime)),
    count: 4,
  },
  // [L2835] Pink Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Pink))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Pink)),
    count: 6,
  },
  // [L2835] Pink Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Pink))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Pink)),
    count: 4,
  },
  // [L2835] Gray Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Gray))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Gray)),
    count: 6,
  },
  // [L2835] Gray Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Gray))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Gray)),
    count: 4,
  },
  // [L2835] Light Gray Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightGray,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::LightGray)),
    count: 6,
  },
  // [L2835] Light Gray Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::LightGray,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::LightGray)),
    count: 4,
  },
  // [L2835] Cyan Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Cyan))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Cyan)),
    count: 6,
  },
  // [L2835] Cyan Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Cyan))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Cyan)),
    count: 4,
  },
  // [L2835] Purple Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Purple,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Purple)),
    count: 6,
  },
  // [L2835] Purple Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(
        DyeColor::Purple,
      ))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Purple)),
    count: 4,
  },
  // [L2835] Blue Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Blue))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Blue)),
    count: 6,
  },
  // [L2835] Blue Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Blue))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Blue)),
    count: 4,
  },
  // [L2835] Brown Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Brown))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Brown)),
    count: 6,
  },
  // [L2835] Brown Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Brown))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Brown)),
    count: 4,
  },
  // [L2835] Green Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Green))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Green)),
    count: 6,
  },
  // [L2835] Green Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Green))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Green)),
    count: 4,
  },
  // [L2835] Red Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Red))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Red)),
    count: 6,
  },
  // [L2835] Red Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Red))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Red)),
    count: 4,
  },
  // [L2835] Black Wool Slab: 3 wool across, yields 6.
  RecipeRow::Shaped {
    pattern: &["WWW"],
    key: &[(
      'W',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Black))),
    )],
    result: ItemKind::Block(BlockKind::WoolSlab(DyeColor::Black)),
    count: 6,
  },
  // [L2835] Black Wool Stairs: 6 wool in a stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Wool(DyeColor::Black))),
    )],
    result: ItemKind::Block(BlockKind::WoolStairs(DyeColor::Black)),
    count: 4,
  },
  // [L2836] White Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::White))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::White)),
    count: 8,
  },
  // [L2836] Orange Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Orange))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Orange)),
    count: 8,
  },
  // [L2836] Magenta Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Magenta)),
    count: 8,
  },
  // [L2836] Light Blue Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::LightBlue)),
    count: 8,
  },
  // [L2836] Yellow Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Yellow)),
    count: 8,
  },
  // [L2836] Lime Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Lime))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Lime)),
    count: 8,
  },
  // [L2836] Pink Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Pink))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Pink)),
    count: 8,
  },
  // [L2836] Gray Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Gray))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Gray)),
    count: 8,
  },
  // [L2836] Light Gray Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::LightGray)),
    count: 8,
  },
  // [L2836] Cyan Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Cyan)),
    count: 8,
  },
  // [L2836] Purple Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Purple))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Purple)),
    count: 8,
  },
  // [L2836] Blue Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Blue))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Blue)),
    count: 8,
  },
  // [L2836] Brown Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Brown))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Brown)),
    count: 8,
  },
  // [L2836] Green Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Green))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Green)),
    count: 8,
  },
  // [L2836] Red Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Red))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Red)),
    count: 8,
  },
  // [L2836] Black Stained Glass: 8 glass around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass))),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Black))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlass(DyeColor::Black)),
    count: 8,
  },
  // [L2836] Glass Pane: 6 glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Glass)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Glass)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Glass)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Glass)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Glass)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Glass)),
    ],
    result: ItemKind::Block(BlockKind::GlassPane),
    count: 16,
  },
  // [L2836] White Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::White,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::White,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::White,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::White,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::White,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::White,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::White)),
    count: 16,
  },
  // [L2836] Orange Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Orange,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Orange,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Orange,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Orange,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Orange,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Orange,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Orange)),
    count: 16,
  },
  // [L2836] Magenta Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Magenta,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Magenta,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Magenta,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Magenta,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Magenta,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Magenta,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Magenta)),
    count: 16,
  },
  // [L2836] Light Blue Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightBlue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightBlue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightBlue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightBlue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightBlue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightBlue,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(
      DyeColor::LightBlue,
    )),
    count: 16,
  },
  // [L2836] Yellow Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Yellow,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Yellow,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Yellow,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Yellow,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Yellow,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Yellow,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Yellow)),
    count: 16,
  },
  // [L2836] Lime Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Lime,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Lime,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Lime,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Lime,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Lime,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Lime,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Lime)),
    count: 16,
  },
  // [L2836] Pink Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Pink,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Pink,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Pink,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Pink,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Pink,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Pink,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Pink)),
    count: 16,
  },
  // [L2836] Gray Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Gray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Gray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Gray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Gray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Gray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Gray,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Gray)),
    count: 16,
  },
  // [L2836] Light Gray Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightGray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightGray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightGray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightGray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightGray,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::LightGray,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(
      DyeColor::LightGray,
    )),
    count: 16,
  },
  // [L2836] Cyan Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Cyan,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Cyan,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Cyan,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Cyan,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Cyan,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Cyan,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Cyan)),
    count: 16,
  },
  // [L2836] Purple Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Purple,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Purple,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Purple,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Purple,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Purple,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Purple,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Purple)),
    count: 16,
  },
  // [L2836] Blue Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Blue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Blue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Blue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Blue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Blue,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Blue,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Blue)),
    count: 16,
  },
  // [L2836] Brown Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Brown,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Brown,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Brown,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Brown,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Brown,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Brown,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Brown)),
    count: 16,
  },
  // [L2836] Green Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Green,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Green,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Green,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Green,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Green,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Green,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Green)),
    count: 16,
  },
  // [L2836] Red Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Red,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Red,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Red,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Red,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Red,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Red,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Red)),
    count: 16,
  },
  // [L2836] Black Stained Glass Pane: 6 stained glass, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Black,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Black,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Black,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Black,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Black,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::StainedGlass(
        DyeColor::Black,
      ))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Black)),
    count: 16,
  },
  // [L2836] White Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::White))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::White)),
    count: 8,
  },
  // [L2836] Orange Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Orange))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Orange)),
    count: 8,
  },
  // [L2836] Magenta Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Magenta)),
    count: 8,
  },
  // [L2836] Light Blue Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(
      DyeColor::LightBlue,
    )),
    count: 8,
  },
  // [L2836] Yellow Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Yellow)),
    count: 8,
  },
  // [L2836] Lime Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Lime))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Lime)),
    count: 8,
  },
  // [L2836] Pink Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Pink))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Pink)),
    count: 8,
  },
  // [L2836] Gray Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Gray))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Gray)),
    count: 8,
  },
  // [L2836] Light Gray Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(
      DyeColor::LightGray,
    )),
    count: 8,
  },
  // [L2836] Cyan Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Cyan)),
    count: 8,
  },
  // [L2836] Purple Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Purple))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Purple)),
    count: 8,
  },
  // [L2836] Blue Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Blue))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Blue)),
    count: 8,
  },
  // [L2836] Brown Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Brown))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Brown)),
    count: 8,
  },
  // [L2836] Green Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Green))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Green)),
    count: 8,
  },
  // [L2836] Red Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Red))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Red)),
    count: 8,
  },
  // [L2836] Black Stained Glass Pane: 8 panes around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::GlassPane)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Black))),
    ],
    result: ItemKind::Block(BlockKind::StainedGlassPane(DyeColor::Black)),
    count: 8,
  },
  // [L2836] White Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::White))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::White)),
    count: 8,
  },
  // [L2836] Orange Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Orange))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Orange)),
    count: 8,
  },
  // [L2836] Magenta Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Magenta)),
    count: 8,
  },
  // [L2836] Light Blue Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::LightBlue)),
    count: 8,
  },
  // [L2836] Yellow Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Yellow)),
    count: 8,
  },
  // [L2836] Lime Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Lime))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Lime)),
    count: 8,
  },
  // [L2836] Pink Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Pink))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Pink)),
    count: 8,
  },
  // [L2836] Gray Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Gray))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Gray)),
    count: 8,
  },
  // [L2836] Light Gray Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::LightGray)),
    count: 8,
  },
  // [L2836] Cyan Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Cyan)),
    count: 8,
  },
  // [L2836] Purple Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Purple))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Purple)),
    count: 8,
  },
  // [L2836] Blue Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Blue))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Blue)),
    count: 8,
  },
  // [L2836] Brown Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Brown))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Brown)),
    count: 8,
  },
  // [L2836] Green Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Green))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Green)),
    count: 8,
  },
  // [L2836] Red Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Red))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Red)),
    count: 8,
  },
  // [L2836] Black Terracotta: 8 terracotta around a dye, yields 8.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      (
        'G',
        IngredientRow::Item(ItemKind::Block(BlockKind::Terracotta)),
      ),
      ('D', IngredientRow::Item(ItemKind::Dye(DyeColor::Black))),
    ],
    result: ItemKind::Block(BlockKind::DyedTerracotta(DyeColor::Black)),
    count: 8,
  },
  // [L2836] White Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::White)),
    count: 8,
  },
  // [L2836] Orange Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Orange)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Orange)),
    count: 8,
  },
  // [L2836] Magenta Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Magenta)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Magenta)),
    count: 8,
  },
  // [L2836] Light Blue Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightBlue)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::LightBlue)),
    count: 8,
  },
  // [L2836] Yellow Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Yellow)),
    count: 8,
  },
  // [L2836] Lime Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Lime)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Lime)),
    count: 8,
  },
  // [L2836] Pink Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Pink)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Pink)),
    count: 8,
  },
  // [L2836] Gray Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Gray)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Gray)),
    count: 8,
  },
  // [L2836] Light Gray Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::LightGray)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::LightGray)),
    count: 8,
  },
  // [L2836] Cyan Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Cyan)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Cyan)),
    count: 8,
  },
  // [L2836] Purple Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Purple)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Purple)),
    count: 8,
  },
  // [L2836] Blue Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Blue)),
    count: 8,
  },
  // [L2836] Brown Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Brown)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Brown)),
    count: 8,
  },
  // [L2836] Green Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Green)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Green)),
    count: 8,
  },
  // [L2836] Red Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Red)),
    count: 8,
  },
  // [L2836] Black Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Black)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Gravel)),
    ],
    result: ItemKind::Block(BlockKind::ConcretePowder(DyeColor::Black)),
    count: 8,
  },
  // [L2836] Glass Bottle: 3 glass in a V, yields 3.
  RecipeRow::Shaped {
    pattern: &["G G", " G "],
    key: &[('G', IngredientRow::Item(ItemKind::Block(BlockKind::Glass)))],
    result: ItemKind::GlassBottle,
    count: 3,
  },
  // [L2840] Stone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Stone)),
    count: 6,
  },
  // [L2840] Cobblestone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Cobblestone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Cobblestone)),
    count: 6,
  },
  // [L2840] Mossy Cobblestone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MossyCobblestone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::MossyCobblestone)),
    count: 6,
  },
  // [L2840] Stone Bricks Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::StoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::StoneBricks)),
    count: 6,
  },
  // [L2840] Mossy Stone Bricks Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MossyStoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::MossyStoneBricks)),
    count: 6,
  },
  // [L2840] Granite Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Granite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Granite)),
    count: 6,
  },
  // [L2840] Polished Granite Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedGranite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedGranite)),
    count: 6,
  },
  // [L2840] Diorite Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Diorite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Diorite)),
    count: 6,
  },
  // [L2840] Polished Diorite Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDiorite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedDiorite)),
    count: 6,
  },
  // [L2840] Andesite Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Andesite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Andesite)),
    count: 6,
  },
  // [L2840] Polished Andesite Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedAndesite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedAndesite)),
    count: 6,
  },
  // [L2840] Sandstone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Sandstone)),
    count: 6,
  },
  // [L2840] Smooth Sandstone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SmoothSandstone)),
    count: 6,
  },
  // [L2840] Red Sandstone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::RedSandstone)),
    count: 6,
  },
  // [L2840] Smooth Red Sandstone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothRedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::SmoothRedSandstone,
    )),
    count: 6,
  },
  // [L2840] Bricks Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Bricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Bricks)),
    count: 6,
  },
  // [L2840] Mud Bricks Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MudBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::MudBricks)),
    count: 6,
  },
  // [L2840] Cobbled Deepslate Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::CobbledDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CobbledDeepslate)),
    count: 6,
  },
  // [L2840] Polished Deepslate Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(
      RockKind::PolishedDeepslate,
    )),
    count: 6,
  },
  // [L2840] Deepslate Tiles Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateTiles,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateTiles)),
    count: 6,
  },
  // [L2840] Deepslate Bricks Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::DeepslateBricks)),
    count: 6,
  },
  // [L2840] Tuff Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Tuff))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::Tuff)),
    count: 6,
  },
  // [L2840] Polished Tuff Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::PolishedTuff)),
    count: 6,
  },
  // [L2840] Tuff Bricks Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::TuffBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::TuffBricks)),
    count: 6,
  },
  // [L2840] Smooth Stone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothStone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::SmoothStone)),
    count: 6,
  },
  // [L2840] Cut Sandstone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::CutSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CutSandstone)),
    count: 6,
  },
  // [L2840] Cut Red Sandstone Slab: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::CutRedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockSlab(RockKind::CutRedSandstone)),
    count: 6,
  },
  // [L2840] Stone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Stone)),
    count: 4,
  },
  // [L2840] Cobblestone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Cobblestone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Cobblestone)),
    count: 4,
  },
  // [L2840] Mossy Cobblestone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MossyCobblestone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::MossyCobblestone,
    )),
    count: 4,
  },
  // [L2840] Stone Bricks Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::StoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::StoneBricks)),
    count: 4,
  },
  // [L2840] Mossy Stone Bricks Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MossyStoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::MossyStoneBricks,
    )),
    count: 4,
  },
  // [L2840] Granite Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Granite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Granite)),
    count: 4,
  },
  // [L2840] Polished Granite Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedGranite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedGranite,
    )),
    count: 4,
  },
  // [L2840] Diorite Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Diorite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Diorite)),
    count: 4,
  },
  // [L2840] Polished Diorite Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDiorite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedDiorite,
    )),
    count: 4,
  },
  // [L2840] Andesite Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Andesite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Andesite)),
    count: 4,
  },
  // [L2840] Polished Andesite Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedAndesite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedAndesite,
    )),
    count: 4,
  },
  // [L2840] Sandstone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Sandstone)),
    count: 4,
  },
  // [L2840] Smooth Sandstone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::SmoothSandstone,
    )),
    count: 4,
  },
  // [L2840] Red Sandstone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::RedSandstone)),
    count: 4,
  },
  // [L2840] Smooth Red Sandstone Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::SmoothRedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::SmoothRedSandstone,
    )),
    count: 4,
  },
  // [L2840] Bricks Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Bricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Bricks)),
    count: 4,
  },
  // [L2840] Mud Bricks Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MudBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::MudBricks)),
    count: 4,
  },
  // [L2840] Cobbled Deepslate Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::CobbledDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::CobbledDeepslate,
    )),
    count: 4,
  },
  // [L2840] Polished Deepslate Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::PolishedDeepslate,
    )),
    count: 4,
  },
  // [L2840] Deepslate Tiles Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateTiles,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::DeepslateTiles)),
    count: 4,
  },
  // [L2840] Deepslate Bricks Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(
      RockKind::DeepslateBricks,
    )),
    count: 4,
  },
  // [L2840] Tuff Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Tuff))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::Tuff)),
    count: 4,
  },
  // [L2840] Polished Tuff Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::PolishedTuff)),
    count: 4,
  },
  // [L2840] Tuff Bricks Stairs: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::TuffBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockStairs(RockKind::TuffBricks)),
    count: 4,
  },
  // [L2840] Cobblestone Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Cobblestone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Cobblestone)),
    count: 6,
  },
  // [L2840] Mossy Cobblestone Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MossyCobblestone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::MossyCobblestone)),
    count: 6,
  },
  // [L2840] Bricks Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Bricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Bricks)),
    count: 6,
  },
  // [L2840] Red Sandstone Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::RedSandstone)),
    count: 6,
  },
  // [L2840] Mossy Stone Bricks Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MossyStoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::MossyStoneBricks)),
    count: 6,
  },
  // [L2840] Granite Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Granite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Granite)),
    count: 6,
  },
  // [L2840] Stone Bricks Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::StoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::StoneBricks)),
    count: 6,
  },
  // [L2840] Mud Bricks Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::MudBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::MudBricks)),
    count: 6,
  },
  // [L2840] Andesite Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Andesite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Andesite)),
    count: 6,
  },
  // [L2840] Sandstone Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Sandstone)),
    count: 6,
  },
  // [L2840] Diorite Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Diorite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Diorite)),
    count: 6,
  },
  // [L2840] Cobbled Deepslate Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::CobbledDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::CobbledDeepslate)),
    count: 6,
  },
  // [L2840] Polished Deepslate Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(
      RockKind::PolishedDeepslate,
    )),
    count: 6,
  },
  // [L2840] Deepslate Bricks Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateBricks)),
    count: 6,
  },
  // [L2840] Deepslate Tiles Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateTiles,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::DeepslateTiles)),
    count: 6,
  },
  // [L2840] Tuff Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Tuff))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::Tuff)),
    count: 6,
  },
  // [L2840] Polished Tuff Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::PolishedTuff)),
    count: 6,
  },
  // [L2840] Tuff Bricks Wall: 6 in a 3x2 block, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::TuffBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::RockWall(RockKind::TuffBricks)),
    count: 6,
  },
  // [L2841] Polished Andesite: 4 Andesite in a square, yields 4.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Andesite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedAndesite)),
    count: 4,
  },
  // [L2841] Polished Diorite: 4 Diorite in a square, yields 4.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Diorite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDiorite)),
    count: 4,
  },
  // [L2841] Polished Granite: 4 Granite in a square, yields 4.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Granite,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedGranite)),
    count: 4,
  },
  // [L2841] Polished Deepslate: 4 Cobbled Deepslate in a square, yields 4.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::CobbledDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedDeepslate)),
    count: 4,
  },
  // [L2841] Polished Tuff: 4 Tuff in a square, yields 4.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Tuff))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::PolishedTuff)),
    count: 4,
  },
  // [L2841] Stone Bricks: 4 Stone, yields 4.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(RockKind::Stone))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::StoneBricks)),
    count: 4,
  },
  // [L2841] Deepslate Bricks: 4 Polished Deepslate, yields 4.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedDeepslate,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateBricks)),
    count: 4,
  },
  // [L2841] Deepslate Tiles: 4 Deepslate Bricks, yields 4 (the
  // list's "from Bricks" names the bricks just before it).
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::DeepslateBricks,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::DeepslateTiles)),
    count: 4,
  },
  // [L2841] Tuff Bricks: 4 Polished Tuff, yields 4.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::PolishedTuff,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::TuffBricks)),
    count: 4,
  },
  // [L2841] Mud Bricks: 4 packed mud, yields 4.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::PackedMud)),
      IngredientRow::Item(ItemKind::Block(BlockKind::PackedMud)),
      IngredientRow::Item(ItemKind::Block(BlockKind::PackedMud)),
      IngredientRow::Item(ItemKind::Block(BlockKind::PackedMud)),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::MudBricks)),
    count: 4,
  },
  // [L2841] Chiseled Stone Bricks: 2 Stone Bricks slabs stacked, yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::RockSlab(
        RockKind::StoneBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledStoneBricks)),
    count: 1,
  },
  // [L2841] Chiseled Sandstone: 2 Sandstone slabs stacked, yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::RockSlab(
        RockKind::Sandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledSandstone)),
    count: 1,
  },
  // [L2841] Chiseled Red Sandstone: 2 Red Sandstone slabs stacked, yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::RockSlab(
        RockKind::RedSandstone,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledRedSandstone)),
    count: 1,
  },
  // [L2841] Chiseled Tuff: 2 Tuff slabs stacked, yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::RockSlab(
        RockKind::Tuff,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledTuff)),
    count: 1,
  },
  // [L2841] Chiseled Tuff Bricks: 2 Tuff Bricks slabs stacked, yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::RockSlab(
        RockKind::TuffBricks,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledTuffBricks)),
    count: 1,
  },
  // [L2841] Cut Sandstone: 4 sandstone give 4.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Sandstone,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::CutSandstone)),
    count: 4,
  },
  // [L2841] Cut Red Sandstone: 4 Red Sandstone give 4 (each cut
  // block from its own sandstone; plain Sandstone makes Cut Sandstone).
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::RedSandstone,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::CutRedSandstone)),
    count: 4,
  },
  // [L2841] Cut Copper, Unaffected: 4 copper blocks give 4. APPROX: in a
  // square, as the polished stones, so the Copper Grate diamond (L2847)
  // is a different pattern.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Unaffected,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Unaffected)),
    count: 4,
  },
  // [L2841] Cut Copper, Exposed: 4 copper blocks give 4. APPROX: in a
  // square, as the polished stones, so the Copper Grate diamond (L2847)
  // is a different pattern.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Exposed,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Exposed)),
    count: 4,
  },
  // [L2841] Cut Copper, Weathered: 4 copper blocks give 4. APPROX: in a
  // square, as the polished stones, so the Copper Grate diamond (L2847)
  // is a different pattern.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Weathered,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Weathered)),
    count: 4,
  },
  // [L2841] Cut Copper, Oxidized: 4 copper blocks give 4. APPROX: in a
  // square, as the polished stones, so the Copper Grate diamond (L2847)
  // is a different pattern.
  RecipeRow::Shaped {
    pattern: &["XX", "XX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Oxidized,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopper(CopperStage::Oxidized)),
    count: 4,
  },
  // [L2840] Cut Copper Slab, Unaffected: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Unaffected,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperSlab(
      CopperStage::Unaffected,
    )),
    count: 6,
  },
  // [L2840] Cut Copper Slab, Exposed: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Exposed,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperSlab(CopperStage::Exposed)),
    count: 6,
  },
  // [L2840] Cut Copper Slab, Weathered: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Weathered,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperSlab(
      CopperStage::Weathered,
    )),
    count: 6,
  },
  // [L2840] Cut Copper Slab, Oxidized: 3 across, yields 6.
  RecipeRow::Shaped {
    pattern: &["XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Oxidized,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperSlab(CopperStage::Oxidized)),
    count: 6,
  },
  // [L2840] Cut Copper Stairs, Unaffected: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Unaffected,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Unaffected,
    )),
    count: 4,
  },
  // [L2840] Cut Copper Stairs, Exposed: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Exposed,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Exposed,
    )),
    count: 4,
  },
  // [L2840] Cut Copper Stairs, Weathered: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Weathered,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Weathered,
    )),
    count: 4,
  },
  // [L2840] Cut Copper Stairs, Oxidized: stair shape, yields 4.
  RecipeRow::Shaped {
    pattern: &["X  ", "XX ", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopper(
        CopperStage::Oxidized,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CutCopperStairs(
      CopperStage::Oxidized,
    )),
    count: 4,
  },
  // [L2841] Clay: 4 clay balls.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::ClayBall),
      IngredientRow::Item(ItemKind::ClayBall),
      IngredientRow::Item(ItemKind::ClayBall),
      IngredientRow::Item(ItemKind::ClayBall),
    ],
    result: ItemKind::Block(BlockKind::Clay),
    count: 1,
  },
  // [L2841] Bricks: 4 brick items.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Brick),
      IngredientRow::Item(ItemKind::Brick),
      IngredientRow::Item(ItemKind::Brick),
      IngredientRow::Item(ItemKind::Brick),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::Bricks)),
    count: 1,
  },
  // [L2841] Packed Mud: mud plus wheat.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Mud)),
      IngredientRow::Item(ItemKind::Wheat),
    ],
    result: ItemKind::Block(BlockKind::PackedMud),
    count: 1,
  },
  // [L2841] Sandstone: 4 sand.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::Sand)),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::Sandstone)),
    count: 1,
  },
  // [L2841] Red Sandstone: 4 red sand.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::RedSand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::RedSand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::RedSand)),
      IngredientRow::Item(ItemKind::Block(BlockKind::RedSand)),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::RedSandstone)),
    count: 1,
  },
  // [L2842] Andesite: Diorite plus Cobblestone, yields 2.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Diorite,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Cobblestone,
      ))),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::Andesite)),
    count: 2,
  },
  // [L2842] Coarse Dirt: 2 dirt and 2 gravel diagonally, yields 4.
  RecipeRow::Shaped {
    pattern: &["DG", "GD"],
    key: &[
      ('D', IngredientRow::Item(ItemKind::Block(BlockKind::Dirt))),
      ('G', IngredientRow::Item(ItemKind::Block(BlockKind::Gravel))),
    ],
    result: ItemKind::Block(BlockKind::CoarseDirt),
    count: 4,
  },
  // [L2843] Iron Block: 9 Iron Ingot in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::IronIngot))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Iron)),
    count: 1,
  },
  // [L2843] Gold Block: 9 Gold Ingot in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::GoldIngot))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Gold)),
    count: 1,
  },
  // [L2843] Diamond Block: 9 Diamond in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Diamond))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Diamond)),
    count: 1,
  },
  // [L2843] Emerald Block: 9 Emerald in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Emerald))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Emerald)),
    count: 1,
  },
  // [L2843] Lapis Block: 9 Lapis Lazuli in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::LapisLazuli))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Lapis)),
    count: 1,
  },
  // [L2843] Redstone Block: 9 Redstone in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Redstone))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Redstone)),
    count: 1,
  },
  // [L2843] Coal Block: 9 Coal in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Coal))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Coal)),
    count: 1,
  },
  // [L2843] Raw Iron Block: 9 Raw Iron in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::RawIron))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::RawIron)),
    count: 1,
  },
  // [L2843] Raw Gold Block: 9 Raw Gold in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::RawGold))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::RawGold)),
    count: 1,
  },
  // [L2843] Raw Copper Block: 9 Raw Copper in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::RawCopper))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::RawCopper)),
    count: 1,
  },
  // [L2843] Copper Block: 9 Copper Ingot in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::CopperIngot))],
    result: ItemKind::Block(BlockKind::CopperBlock(CopperStage::Unaffected)),
    count: 1,
  },
  // [L2843][L2853] Hay Block: 9 wheat in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Wheat))],
    result: ItemKind::Block(BlockKind::HayBale),
    count: 1,
  },
  // [L2843] Melon: 9 melon slices in a 3x3.
  // APPROX: ingredient not in spec, inferred.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Food(FoodKind::MelonSlice)),
    )],
    result: ItemKind::Block(BlockKind::Melon),
    count: 1,
  },
  // [L2843] Packed Ice: 9 ice in a 3x3.
  // APPROX: ingredient not in spec, inferred.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Block(BlockKind::Ice)))],
    result: ItemKind::Block(BlockKind::PackedIce),
    count: 1,
  },
  // [L2843] Blue Ice: 9 packed ice in a 3x3.
  // APPROX: ingredient not in spec, inferred.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[(
      'X',
      IngredientRow::Item(ItemKind::Block(BlockKind::PackedIce)),
    )],
    result: ItemKind::Block(BlockKind::BlueIce),
    count: 1,
  },
  // [L2843] Iron Block: reverses into 9 Iron Ingot.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Iron),
    ))],
    result: ItemKind::IronIngot,
    count: 9,
  },
  // [L2843] Gold Block: reverses into 9 Gold Ingot.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Gold),
    ))],
    result: ItemKind::GoldIngot,
    count: 9,
  },
  // [L2843] Diamond Block: reverses into 9 Diamond.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Diamond),
    ))],
    result: ItemKind::Diamond,
    count: 9,
  },
  // [L2843] Emerald Block: reverses into 9 Emerald.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Emerald),
    ))],
    result: ItemKind::Emerald,
    count: 9,
  },
  // [L2843] Lapis Block: reverses into 9 Lapis Lazuli.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Lapis),
    ))],
    result: ItemKind::LapisLazuli,
    count: 9,
  },
  // [L2843] Redstone Block: reverses into 9 Redstone.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Redstone),
    ))],
    result: ItemKind::Redstone,
    count: 9,
  },
  // [L2843] Coal Block: reverses into 9 Coal.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Coal),
    ))],
    result: ItemKind::Coal,
    count: 9,
  },
  // [L2843] Raw Iron Block: reverses into 9 Raw Iron.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::RawIron),
    ))],
    result: ItemKind::RawIron,
    count: 9,
  },
  // [L2843] Raw Gold Block: reverses into 9 Raw Gold.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::RawGold),
    ))],
    result: ItemKind::RawGold,
    count: 9,
  },
  // [L2843] Raw Copper Block: reverses into 9 Raw Copper.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::RawCopper),
    ))],
    result: ItemKind::RawCopper,
    count: 9,
  },
  // [L2843] Copper Block: reverses into 9 Copper Ingot.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::CopperBlock(CopperStage::Unaffected),
    ))],
    result: ItemKind::CopperIngot,
    count: 9,
  },
  // [L2853] Hay Block: gives 9 wheat.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::HayBale))],
    result: ItemKind::Wheat,
    count: 9,
  },
  // [L2843] Melon: reverses into 9 melon slices.
  // APPROX: ingredient not in spec, inferred.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Melon))],
    result: ItemKind::Food(FoodKind::MelonSlice),
    count: 9,
  },
  // [L2843] Packed Ice: reverses into 9 ice.
  // APPROX: ingredient not in spec, inferred.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::PackedIce,
    ))],
    result: ItemKind::Block(BlockKind::Ice),
    count: 9,
  },
  // [L2843] Blue Ice: reverses into 9 packed ice.
  // APPROX: ingredient not in spec, inferred.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::BlueIce))],
    result: ItemKind::Block(BlockKind::PackedIce),
    count: 9,
  },
  // [L2843] Iron Ingot: 1 gives 9 nuggets.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::IronIngot)],
    result: ItemKind::IronNugget,
    count: 9,
  },
  // [L2843] Iron Ingot: 9 nuggets give an ingot.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
      IngredientRow::Item(ItemKind::IronNugget),
    ],
    result: ItemKind::IronIngot,
    count: 1,
  },
  // [L2843] Gold Ingot: 1 gives 9 nuggets.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::GoldIngot)],
    result: ItemKind::GoldNugget,
    count: 9,
  },
  // [L2843] Gold Ingot: 9 nuggets give an ingot.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
      IngredientRow::Item(ItemKind::GoldNugget),
    ],
    result: ItemKind::GoldIngot,
    count: 1,
  },
  // [L2843] Copper Ingot: 1 gives 9 nuggets.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::CopperIngot)],
    result: ItemKind::CopperNugget,
    count: 9,
  },
  // [L2843] Copper Ingot: 9 nuggets give an ingot.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
      IngredientRow::Item(ItemKind::CopperNugget),
    ],
    result: ItemKind::CopperIngot,
    count: 1,
  },
  // [L2843] Snow Block: 4 snowballs.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Snowball),
      IngredientRow::Item(ItemKind::Snowball),
      IngredientRow::Item(ItemKind::Snowball),
      IngredientRow::Item(ItemKind::Snowball),
    ],
    result: ItemKind::Block(BlockKind::SnowBlock),
    count: 1,
  },
  // [L2843] Snow: 3 snow blocks, yields 6.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::SnowBlock)),
      IngredientRow::Item(ItemKind::Block(BlockKind::SnowBlock)),
      IngredientRow::Item(ItemKind::Block(BlockKind::SnowBlock)),
    ],
    result: ItemKind::Block(BlockKind::SnowLayer),
    count: 6,
  },
  // [L2847] Torch: coal or charcoal over stick, yields 4.
  RecipeRow::Shaped {
    pattern: &["C", "S"],
    key: &[
      ('C', IngredientRow::Tag(ItemTag::Coals)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Block(BlockKind::Torch),
    count: 4,
  },
  // [L2847] Lantern: torch among 8 iron nuggets.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["NNN", "NTN", "NNN"],
    key: &[
      ('N', IngredientRow::Item(ItemKind::IronNugget)),
      ('T', IngredientRow::Item(ItemKind::Block(BlockKind::Torch))),
    ],
    result: ItemKind::Block(BlockKind::Lantern),
    count: 1,
  },
  // [L2847] Iron Bars: 6 ingots, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
    ],
    result: ItemKind::Block(BlockKind::IronBars),
    count: 16,
  },
  // [L2847] TNT: 5 gunpowder and 4 sand or red sand.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Gunpowder),
      IngredientRow::Item(ItemKind::Gunpowder),
      IngredientRow::Item(ItemKind::Gunpowder),
      IngredientRow::Item(ItemKind::Gunpowder),
      IngredientRow::Item(ItemKind::Gunpowder),
      IngredientRow::Tag(ItemTag::Sand),
      IngredientRow::Tag(ItemTag::Sand),
      IngredientRow::Tag(ItemTag::Sand),
      IngredientRow::Tag(ItemTag::Sand),
    ],
    result: ItemKind::Block(BlockKind::Tnt),
    count: 1,
  },
  // [L2853] Bread: 3 wheat.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Wheat),
      IngredientRow::Item(ItemKind::Wheat),
      IngredientRow::Item(ItemKind::Wheat),
    ],
    result: ItemKind::Food(FoodKind::Bread),
    count: 1,
  },
  // [L2853] Pumpkin Pie: pumpkin, sugar, egg.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Pumpkin)),
      IngredientRow::Item(ItemKind::Sugar),
      IngredientRow::Item(ItemKind::Egg),
    ],
    result: ItemKind::Food(FoodKind::PumpkinPie),
    count: 1,
  },
  // [L2853] Golden Apple: 8 gold ingots around an apple.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["GGG", "GAG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::GoldIngot)),
      ('A', IngredientRow::Item(ItemKind::Food(FoodKind::Apple))),
    ],
    result: ItemKind::Food(FoodKind::GoldenApple),
    count: 1,
  },
  // [L2853] Golden Carrot: 8 gold nuggets around a carrot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["GGG", "GCG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::GoldNugget)),
      ('C', IngredientRow::Item(ItemKind::Food(FoodKind::Carrot))),
    ],
    result: ItemKind::Food(FoodKind::GoldenCarrot),
    count: 1,
  },
  // [L2853] Mushroom Stew: 2 mushrooms and a bowl.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::Item(ItemKind::Bowl),
    ],
    result: ItemKind::Food(FoodKind::MushroomStew),
    count: 1,
  },
  // [L2853] Beetroot Soup: 6 beetroot and a bowl.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot)),
      IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot)),
      IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot)),
      IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot)),
      IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot)),
      IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot)),
      IngredientRow::Item(ItemKind::Bowl),
    ],
    result: ItemKind::Food(FoodKind::BeetrootSoup),
    count: 1,
  },
  // [L2853] Rabbit Stew: baked potato, rabbit, bowl, carrot, mushroom.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Food(FoodKind::BakedPotato)),
      IngredientRow::Item(ItemKind::Food(FoodKind::CookedRabbit)),
      IngredientRow::Item(ItemKind::Bowl),
      IngredientRow::Item(ItemKind::Food(FoodKind::Carrot)),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
    ],
    result: ItemKind::Food(FoodKind::RabbitStew),
    count: 1,
  },
  // [L2853] Suspicious Stew: bowl, 2 mushrooms, Allium.
  // APPROX: no yield in spec, 1 used.
  // NOTE: v1 flowers only (decision R23); effect has no RecipeRow field.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Bowl),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
        SmallFlower::Allium,
      ))),
    ],
    result: ItemKind::Food(FoodKind::SuspiciousStew),
    count: 1,
  },
  // [L2853] Suspicious Stew: bowl, 2 mushrooms, Oxeye Daisy.
  // APPROX: no yield in spec, 1 used.
  // NOTE: v1 flowers only (decision R23); effect has no RecipeRow field.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Bowl),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
        SmallFlower::OxeyeDaisy,
      ))),
    ],
    result: ItemKind::Food(FoodKind::SuspiciousStew),
    count: 1,
  },
  // [L2853] Suspicious Stew: bowl, 2 mushrooms, Lily of the Valley.
  // APPROX: no yield in spec, 1 used.
  // NOTE: v1 flowers only (decision R23); effect has no RecipeRow field.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Bowl),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::AnyOf(&[
        ItemKind::Block(BlockKind::BrownMushroom),
        ItemKind::Block(BlockKind::RedMushroom),
      ]),
      IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
        SmallFlower::LilyOfTheValley,
      ))),
    ],
    result: ItemKind::Food(FoodKind::SuspiciousStew),
    count: 1,
  },
  // [L2853] Sugar: sugar cane gives 1.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::SugarCane,
    ))],
    result: ItemKind::Sugar,
    count: 1,
  },
  // [L2853] Sugar: honey bottle gives 3.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Food(
      FoodKind::HoneyBottle,
    ))],
    result: ItemKind::Sugar,
    count: 3,
  },
  // [L2853] Paper: 3 sugar cane across, yields 3.
  RecipeRow::Shaped {
    pattern: &["SSS"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::SugarCane)),
    )],
    result: ItemKind::Paper,
    count: 3,
  },
  // [L2853] Book: 3 paper and leather.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Paper),
      IngredientRow::Item(ItemKind::Paper),
      IngredientRow::Item(ItemKind::Paper),
      IngredientRow::Item(ItemKind::Leather),
    ],
    result: ItemKind::Book,
    count: 1,
  },
  // [L2853] Bone Meal: 1 bone gives 3.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Bone)],
    result: ItemKind::BoneMeal,
    count: 3,
  },
  // [L2853] Bucket: 3 iron ingots.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::IronIngot),
    ],
    result: ItemKind::Bucket,
    count: 1,
  },
  // [L2854] Blue Dye: Lapis Lazuli.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::LapisLazuli)],
    result: ItemKind::Dye(DyeColor::Blue),
    count: 1,
  },
  // [L2854] Blue Dye: Cornflower.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::Cornflower,
    )))],
    result: ItemKind::Dye(DyeColor::Blue),
    count: 1,
  },
  // [L2854] White Dye: Bone Meal.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::BoneMeal)],
    result: ItemKind::Dye(DyeColor::White),
    count: 1,
  },
  // [L2854] White Dye: Lily of the Valley.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::LilyOfTheValley,
    )))],
    result: ItemKind::Dye(DyeColor::White),
    count: 1,
  },
  // [L2854] Lime Dye: Green plus White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Green)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::Lime),
    count: 2,
  },
  // [L2854] Red Dye: Beetroot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Food(FoodKind::Beetroot))],
    result: ItemKind::Dye(DyeColor::Red),
    count: 1,
  },
  // [L2854] Red Dye: Poppy.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::Poppy,
    )))],
    result: ItemKind::Dye(DyeColor::Red),
    count: 1,
  },
  // [L2854] Red Dye: Red Tulip.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::RedTulip,
    )))],
    result: ItemKind::Dye(DyeColor::Red),
    count: 1,
  },
  // [L2854] Red Dye: Rose Bush.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::TallFlower(TallFlower::RoseBush),
    ))],
    result: ItemKind::Dye(DyeColor::Red),
    count: 2,
  },
  // [L2854] Yellow Dye: Dandelion.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::Dandelion,
    )))],
    result: ItemKind::Dye(DyeColor::Yellow),
    count: 1,
  },
  // [L2854] Yellow Dye: Sunflower.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::TallFlower(TallFlower::Sunflower),
    ))],
    result: ItemKind::Dye(DyeColor::Yellow),
    count: 2,
  },
  // [L2854] Orange Dye: Red plus Yellow.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Yellow)),
    ],
    result: ItemKind::Dye(DyeColor::Orange),
    count: 2,
  },
  // [L2854] Orange Dye: Orange Tulip.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::OrangeTulip,
    )))],
    result: ItemKind::Dye(DyeColor::Orange),
    count: 1,
  },
  // [L2854] Magenta Dye: Allium.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::Allium,
    )))],
    result: ItemKind::Dye(DyeColor::Magenta),
    count: 1,
  },
  // [L2854] Magenta Dye: Lilac.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::TallFlower(TallFlower::Lilac),
    ))],
    result: ItemKind::Dye(DyeColor::Magenta),
    count: 2,
  },
  // [L2854] Magenta Dye: Purple plus Pink.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Purple)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Pink)),
    ],
    result: ItemKind::Dye(DyeColor::Magenta),
    count: 2,
  },
  // [L2854] Magenta Dye: Blue plus Red plus Pink.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Pink)),
    ],
    result: ItemKind::Dye(DyeColor::Magenta),
    count: 3,
  },
  // [L2854] Magenta Dye: Blue plus 2 Red plus White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::Magenta),
    count: 4,
  },
  // [L2854] Pink Dye: Peony.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::TallFlower(TallFlower::Peony),
    ))],
    result: ItemKind::Dye(DyeColor::Pink),
    count: 2,
  },
  // [L2854] Pink Dye: Pink Tulip.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::PinkTulip,
    )))],
    result: ItemKind::Dye(DyeColor::Pink),
    count: 1,
  },
  // [L2854] Pink Dye: Red plus White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::Pink),
    count: 2,
  },
  // [L2854] Light Blue Dye: Blue Orchid.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::BlueOrchid,
    )))],
    result: ItemKind::Dye(DyeColor::LightBlue),
    count: 1,
  },
  // [L2854] Light Blue Dye: Blue plus White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::LightBlue),
    count: 2,
  },
  // [L2854] Cyan Dye: Blue plus Green.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Green)),
    ],
    result: ItemKind::Dye(DyeColor::Cyan),
    count: 2,
  },
  // [L2854] Purple Dye: Blue plus Red.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Blue)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::Red)),
    ],
    result: ItemKind::Dye(DyeColor::Purple),
    count: 2,
  },
  // [L2854] Gray Dye: Black plus White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Black)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::Gray),
    count: 2,
  },
  // [L2854] Light Gray Dye: Azure Bluet.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::AzureBluet,
    )))],
    result: ItemKind::Dye(DyeColor::LightGray),
    count: 1,
  },
  // [L2854] Light Gray Dye: Oxeye Daisy.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::OxeyeDaisy,
    )))],
    result: ItemKind::Dye(DyeColor::LightGray),
    count: 1,
  },
  // [L2854] Light Gray Dye: White Tulip.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::WhiteTulip,
    )))],
    result: ItemKind::Dye(DyeColor::LightGray),
    count: 1,
  },
  // [L2854] Light Gray Dye: Gray plus White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Gray)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::LightGray),
    count: 2,
  },
  // [L2854] Light Gray Dye: Black plus 2 White.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Dye(DyeColor::Black)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
      IngredientRow::Item(ItemKind::Dye(DyeColor::White)),
    ],
    result: ItemKind::Dye(DyeColor::LightGray),
    count: 3,
  },
  // [L2841] Chiseled Deepslate: 2 deepslate slabs stacked, yields 1.
  // APPROX: "Deepslate" read as the Cobbled Deepslate slab, the
  // base the Deepslate family slabs start from.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::RockSlab(
        RockKind::CobbledDeepslate,
      ))),
    )],
    result: ItemKind::Block(BlockKind::Rock(RockKind::ChiseledDeepslate)),
    count: 1,
  },
  // [L2841] Chiseled Copper: 2 Cut Copper Slabs stacked,
  // yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopperSlab(
        CopperStage::Unaffected,
      ))),
    )],
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Unaffected,
    )),
    count: 1,
  },
  // [L2841] Exposed Chiseled Copper: 2 Exposed Cut Copper Slabs stacked,
  // yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopperSlab(
        CopperStage::Exposed,
      ))),
    )],
    result: ItemKind::Block(BlockKind::ChiseledCopper(CopperStage::Exposed)),
    count: 1,
  },
  // [L2841] Weathered Chiseled Copper: 2 Weathered Cut Copper Slabs stacked,
  // yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopperSlab(
        CopperStage::Weathered,
      ))),
    )],
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Weathered,
    )),
    count: 1,
  },
  // [L2841] Oxidized Chiseled Copper: 2 Oxidized Cut Copper Slabs stacked,
  // yields 1.
  RecipeRow::Shaped {
    pattern: &["S", "S"],
    key: &[(
      'S',
      IngredientRow::Item(ItemKind::Block(BlockKind::CutCopperSlab(
        CopperStage::Oxidized,
      ))),
    )],
    result: ItemKind::Block(BlockKind::ChiseledCopper(
      CopperStage::Oxidized,
    )),
    count: 1,
  },
  // [L2847] Copper Grate: 4 copper blocks, yields 4.
  // APPROX: a diamond of 4, since Cut Copper takes the 2 by 2 square
  // (L2841).
  RecipeRow::Shaped {
    pattern: &[" C ", "C C", " C "],
    key: &[(
      'C',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Unaffected,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Unaffected)),
    count: 4,
  },
  // [L2847] Exposed Copper Grate: 4 exposed copper blocks, yields 4.
  // APPROX: a diamond of 4, since Cut Copper takes the 2 by 2 square
  // (L2841).
  RecipeRow::Shaped {
    pattern: &[" C ", "C C", " C "],
    key: &[(
      'C',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Exposed,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Exposed)),
    count: 4,
  },
  // [L2847] Weathered Copper Grate: 4 weathered copper blocks, yields 4.
  // APPROX: a diamond of 4, since Cut Copper takes the 2 by 2 square
  // (L2841).
  RecipeRow::Shaped {
    pattern: &[" C ", "C C", " C "],
    key: &[(
      'C',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Weathered,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Weathered)),
    count: 4,
  },
  // [L2847] Oxidized Copper Grate: 4 oxidized copper blocks, yields 4.
  // APPROX: a diamond of 4, since Cut Copper takes the 2 by 2 square
  // (L2841).
  RecipeRow::Shaped {
    pattern: &[" C ", "C C", " C "],
    key: &[(
      'C',
      IngredientRow::Item(ItemKind::Block(BlockKind::CopperBlock(
        CopperStage::Oxidized,
      ))),
    )],
    result: ItemKind::Block(BlockKind::CopperGrate(CopperStage::Oxidized)),
    count: 4,
  },
  // [L2847] Lightning Rod: 3 copper ingots. APPROX: a column, and no
  // yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["C", "C", "C"],
    key: &[('C', IngredientRow::Item(ItemKind::CopperIngot))],
    result: ItemKind::Block(BlockKind::LightningRod(
      CopperStage::Unaffected,
    )),
    count: 1,
  },
  // [L2847] Iron Chain: nugget, ingot, nugget. APPROX: a column, and
  // no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["N", "I", "N"],
    key: &[
      ('N', IngredientRow::Item(ItemKind::IronNugget)),
      ('I', IngredientRow::Item(ItemKind::IronIngot)),
    ],
    result: ItemKind::Block(BlockKind::IronChain),
    count: 1,
  },
  // [L2847] Copper Chain: nugget, ingot, nugget. APPROX: a column, and
  // no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["N", "I", "N"],
    key: &[
      ('N', IngredientRow::Item(ItemKind::CopperNugget)),
      ('I', IngredientRow::Item(ItemKind::CopperIngot)),
    ],
    result: ItemKind::Block(BlockKind::CopperChain(CopperStage::Unaffected)),
    count: 1,
  },
  // [L2847] Copper Bars: 6 ingots, yields 16.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::CopperIngot),
      IngredientRow::Item(ItemKind::CopperIngot),
      IngredientRow::Item(ItemKind::CopperIngot),
      IngredientRow::Item(ItemKind::CopperIngot),
      IngredientRow::Item(ItemKind::CopperIngot),
      IngredientRow::Item(ItemKind::CopperIngot),
    ],
    result: ItemKind::Block(BlockKind::CopperBars(CopperStage::Unaffected)),
    count: 16,
  },
  // [L2847] Copper Torch: copper nugget over coal or charcoal over
  // stick, yields 4.
  RecipeRow::Shaped {
    pattern: &["N", "C", "S"],
    key: &[
      ('N', IngredientRow::Item(ItemKind::CopperNugget)),
      ('C', IngredientRow::Tag(ItemTag::Coals)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Block(BlockKind::CopperTorch),
    count: 4,
  },
  // [L2847] Soul Torch: coal or charcoal over stick over soul sand,
  // yields 4. Soul Soil has no variant (R75).
  RecipeRow::Shaped {
    pattern: &["C", "S", "X"],
    key: &[
      ('C', IngredientRow::Tag(ItemTag::Coals)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
      (
        'X',
        IngredientRow::Item(ItemKind::Block(BlockKind::SoulSand)),
      ),
    ],
    result: ItemKind::Block(BlockKind::SoulTorch),
    count: 4,
  },
  // [L2847] Copper Lantern: copper torch among 8 copper nuggets.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["NNN", "NTN", "NNN"],
    key: &[
      ('N', IngredientRow::Item(ItemKind::CopperNugget)),
      (
        'T',
        IngredientRow::Item(ItemKind::Block(BlockKind::CopperTorch)),
      ),
    ],
    result: ItemKind::Block(BlockKind::CopperLantern(
      CopperStage::Unaffected,
    )),
    count: 1,
  },
  // [L2847] Soul Lantern: soul torch among 8 iron nuggets (as the
  // Lantern). APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["NNN", "NTN", "NNN"],
    key: &[
      ('N', IngredientRow::Item(ItemKind::IronNugget)),
      (
        'T',
        IngredientRow::Item(ItemKind::Block(BlockKind::SoulTorch)),
      ),
    ],
    result: ItemKind::Block(BlockKind::SoulLantern),
    count: 1,
  },
  // [L2843][L2856] Netherite Block: 9 Netherite Ingot in a 3x3.
  RecipeRow::Shaped {
    pattern: &["XXX", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::NetheriteIngot))],
    result: ItemKind::Block(BlockKind::MineralBlock(MineralKind::Netherite)),
    count: 1,
  },
  // [L2843] Netherite Block: reverses into 9 Netherite Ingot.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::MineralBlock(MineralKind::Netherite),
    ))],
    result: ItemKind::NetheriteIngot,
    count: 9,
  },
  // [L2856] Netherite Ingot: 4 netherite scraps and 4 gold ingots,
  // shapeless. APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::NetheriteScrap),
      IngredientRow::Item(ItemKind::NetheriteScrap),
      IngredientRow::Item(ItemKind::NetheriteScrap),
      IngredientRow::Item(ItemKind::NetheriteScrap),
      IngredientRow::Item(ItemKind::GoldIngot),
      IngredientRow::Item(ItemKind::GoldIngot),
      IngredientRow::Item(ItemKind::GoldIngot),
      IngredientRow::Item(ItemKind::GoldIngot),
    ],
    result: ItemKind::NetheriteIngot,
    count: 1,
  },
  // [L2853] Golden Dandelion: 8 gold nuggets around a dandelion.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["GGG", "GDG", "GGG"],
    key: &[
      ('G', IngredientRow::Item(ItemKind::GoldNugget)),
      (
        'D',
        IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
          SmallFlower::Dandelion,
        ))),
      ),
    ],
    result: ItemKind::Block(BlockKind::Flower(SmallFlower::GoldenDandelion)),
    count: 1,
  },
  // [L2853] Cookie: 2 wheat around cocoa beans, yields 8.
  RecipeRow::Shaped {
    pattern: &["WCW"],
    key: &[
      ('W', IngredientRow::Item(ItemKind::Wheat)),
      ('C', IngredientRow::Item(ItemKind::CocoaBeans)),
    ],
    result: ItemKind::Food(FoodKind::Cookie),
    count: 8,
  },
  // [L2842] Mossy Cobblestone: Cobblestone plus Vine. Moss Block has
  // no variant (R80). APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::Cobblestone,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Vine)),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::MossyCobblestone)),
    count: 1,
  },
  // [L2842] Mossy Stone Bricks: Stone Bricks plus Vine. Moss Block
  // has no variant (R80). APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Block(BlockKind::Rock(
        RockKind::StoneBricks,
      ))),
      IngredientRow::Item(ItemKind::Block(BlockKind::Vine)),
    ],
    result: ItemKind::Block(BlockKind::Rock(RockKind::MossyStoneBricks)),
    count: 1,
  },
  // [L2854] Brown Dye: Cocoa Beans. APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::CocoaBeans)],
    result: ItemKind::Dye(DyeColor::Brown),
    count: 1,
  },
  // [L2854] Yellow Dye: Golden Dandelion. APPROX: no yield in spec,
  // 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(BlockKind::Flower(
      SmallFlower::GoldenDandelion,
    )))],
    result: ItemKind::Dye(DyeColor::Yellow),
    count: 1,
  },
  // [L2854] Yellow Dye: Wildflowers. APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::Wildflowers,
    ))],
    result: ItemKind::Dye(DyeColor::Yellow),
    count: 1,
  },
  // [L2854] Pink Dye: Cactus Flower. APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[IngredientRow::Item(ItemKind::Block(
      BlockKind::CactusFlower,
    ))],
    result: ItemKind::Dye(DyeColor::Pink),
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
