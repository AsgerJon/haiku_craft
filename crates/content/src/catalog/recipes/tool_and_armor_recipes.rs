//! Spec 7.2.2 (L2813-L2826): expected rows 56.
//!
//! Shaped rows: the five tools in the six craftable materials (wood from
//! `ItemTag::Planks`, stone from `ItemTag::StoneToolMaterials`) and the four
//! armour pieces in Leather, Copper, Iron, Golden, and Diamond (50 rows).
//! Then the five v1 items of the L2825 equipment list: Shield, Bow, Flint
//! and Steel, Shears, and Arrow, and the Turtle Shell of its "other
//! armor-like crafts" (R80). Netherite comes from smithing (DEFER).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::recipes::ingredient_row::IngredientRow;
use crate::recipes::recipe_row::RecipeRow;
use crate::{
  ArmorMaterial, ArmorPiece, ItemKind, ItemTag, ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Material tool, armour, and equipment recipes (Spec 7.2.2).
pub(crate) const TOOL_AND_ARMOR_RECIPES: &[RecipeRow] = &[
  // [L2817][L2825] Wooden Pickaxe: any plank.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", " S ", " S "],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::Planks)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood),
    count: 1,
  },
  // [L2817][L2825] Stone Pickaxe: stone tool materials.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", " S ", " S "],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::StoneToolMaterials)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Stone),
    count: 1,
  },
  // [L2817][L2825] Copper Pickaxe: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", " S ", " S "],
    key: &[
      ('X', IngredientRow::Item(ItemKind::CopperIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Copper),
    count: 1,
  },
  // [L2817][L2825] Iron Pickaxe: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", " S ", " S "],
    key: &[
      ('X', IngredientRow::Item(ItemKind::IronIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
    count: 1,
  },
  // [L2817][L2825] Gold Pickaxe: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", " S ", " S "],
    key: &[
      ('X', IngredientRow::Item(ItemKind::GoldIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Gold),
    count: 1,
  },
  // [L2817][L2825] Diamond Pickaxe: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", " S ", " S "],
    key: &[
      ('X', IngredientRow::Item(ItemKind::Diamond)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond),
    count: 1,
  },
  // [L2818][L2825] Wooden Axe: any plank.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", "XS", " S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::Planks)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood),
    count: 1,
  },
  // [L2818][L2825] Stone Axe: stone tool materials.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", "XS", " S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::StoneToolMaterials)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
    count: 1,
  },
  // [L2818][L2825] Copper Axe: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", "XS", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::CopperIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Copper),
    count: 1,
  },
  // [L2818][L2825] Iron Axe: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", "XS", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::IronIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron),
    count: 1,
  },
  // [L2818][L2825] Gold Axe: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", "XS", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::GoldIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold),
    count: 1,
  },
  // [L2818][L2825] Diamond Axe: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", "XS", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::Diamond)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond),
    count: 1,
  },
  // [L2819][L2825] Wooden Hoe: any plank.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", " S", " S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::Planks)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood),
    count: 1,
  },
  // [L2819][L2825] Stone Hoe: stone tool materials.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", " S", " S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::StoneToolMaterials)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Stone),
    count: 1,
  },
  // [L2819][L2825] Copper Hoe: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", " S", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::CopperIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Copper),
    count: 1,
  },
  // [L2819][L2825] Iron Hoe: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", " S", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::IronIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Iron),
    count: 1,
  },
  // [L2819][L2825] Gold Hoe: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", " S", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::GoldIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Gold),
    count: 1,
  },
  // [L2819][L2825] Diamond Hoe: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XX", " S", " S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::Diamond)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond),
    count: 1,
  },
  // [L2820][L2825] Wooden Shovel: any plank.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "S", "S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::Planks)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Wood),
    count: 1,
  },
  // [L2820][L2825] Stone Shovel: stone tool materials.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "S", "S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::StoneToolMaterials)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Stone),
    count: 1,
  },
  // [L2820][L2825] Copper Shovel: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "S", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::CopperIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Copper),
    count: 1,
  },
  // [L2820][L2825] Iron Shovel: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "S", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::IronIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron),
    count: 1,
  },
  // [L2820][L2825] Gold Shovel: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "S", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::GoldIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Gold),
    count: 1,
  },
  // [L2820][L2825] Diamond Shovel: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "S", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::Diamond)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Diamond),
    count: 1,
  },
  // [L2821][L2825] Wooden Sword: any plank.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "X", "S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::Planks)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Wood),
    count: 1,
  },
  // [L2821][L2825] Stone Sword: stone tool materials.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "X", "S"],
    key: &[
      ('X', IngredientRow::Tag(ItemTag::StoneToolMaterials)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
    count: 1,
  },
  // [L2821][L2825] Copper Sword: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "X", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::CopperIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Copper),
    count: 1,
  },
  // [L2821][L2825] Iron Sword: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "X", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::IronIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
    count: 1,
  },
  // [L2821][L2825] Gold Sword: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "X", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::GoldIngot)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold),
    count: 1,
  },
  // [L2821][L2825] Diamond Sword: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X", "X", "S"],
    key: &[
      ('X', IngredientRow::Item(ItemKind::Diamond)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
    ],
    result: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond),
    count: 1,
  },
  // [L2823][L2825] Leather Helmet: Leather.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::Leather))],
    result: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
    count: 1,
  },
  // [L2823][L2825] Copper Helmet: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::CopperIngot))],
    result: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Copper),
    count: 1,
  },
  // [L2823][L2825] Iron Helmet: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::IronIngot))],
    result: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
    count: 1,
  },
  // [L2823][L2825] Golden Helmet: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::GoldIngot))],
    result: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Golden),
    count: 1,
  },
  // [L2823][L2825] Diamond Helmet: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::Diamond))],
    result: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond),
    count: 1,
  },
  // [L2823][L2825] Leather Chestplate: Leather.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Leather))],
    result: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Leather),
    count: 1,
  },
  // [L2823][L2825] Copper Chestplate: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::CopperIngot))],
    result: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Copper),
    count: 1,
  },
  // [L2823][L2825] Iron Chestplate: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::IronIngot))],
    result: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron),
    count: 1,
  },
  // [L2823][L2825] Golden Chestplate: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::GoldIngot))],
    result: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Golden),
    count: 1,
  },
  // [L2823][L2825] Diamond Chestplate: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "XXX", "XXX"],
    key: &[('X', IngredientRow::Item(ItemKind::Diamond))],
    result: ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond),
    count: 1,
  },
  // [L2823][L2825] Leather Leggings: Leather.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::Leather))],
    result: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Leather),
    count: 1,
  },
  // [L2823][L2825] Copper Leggings: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::CopperIngot))],
    result: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Copper),
    count: 1,
  },
  // [L2823][L2825] Iron Leggings: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::IronIngot))],
    result: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Iron),
    count: 1,
  },
  // [L2823][L2825] Golden Leggings: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::GoldIngot))],
    result: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Golden),
    count: 1,
  },
  // [L2823][L2825] Diamond Leggings: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::Diamond))],
    result: ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Diamond),
    count: 1,
  },
  // [L2823][L2825] Leather Boots: Leather.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::Leather))],
    result: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather),
    count: 1,
  },
  // [L2823][L2825] Copper Boots: Copper Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::CopperIngot))],
    result: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Copper),
    count: 1,
  },
  // [L2823][L2825] Iron Boots: Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::IronIngot))],
    result: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron),
    count: 1,
  },
  // [L2823][L2825] Golden Boots: Gold Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::GoldIngot))],
    result: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Golden),
    count: 1,
  },
  // [L2823][L2825] Diamond Boots: Diamond.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["X X", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::Diamond))],
    result: ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond),
    count: 1,
  },
  // [L2825] Shield: 6 planks and an Iron Ingot.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["WIW", "WWW", " W "],
    key: &[
      ('W', IngredientRow::Tag(ItemTag::Planks)),
      ('I', IngredientRow::Item(ItemKind::IronIngot)),
    ],
    result: ItemKind::Shield,
    count: 1,
  },
  // [L2825] Bow: 3 sticks and 3 string.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::Stick),
      IngredientRow::Item(ItemKind::String),
      IngredientRow::Item(ItemKind::String),
      IngredientRow::Item(ItemKind::String),
    ],
    result: ItemKind::Bow,
    count: 1,
  },
  // [L2825] Flint and Steel: iron ingot and flint, shapeless.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shapeless {
    ingredients: &[
      IngredientRow::Item(ItemKind::IronIngot),
      IngredientRow::Item(ItemKind::Flint),
    ],
    result: ItemKind::FlintAndSteel,
    count: 1,
  },
  // [L2825] Shears: 2 iron ingots. The spec calls Flint and Steel beside
  // it shapeless and Shears not, and the same two ingots in a row are the
  // Heavy Weighted Pressure Plate (L2847), so Shears have a shape of their
  // own (R572). APPROX: the diagonal, and a yield of 1.
  RecipeRow::Shaped {
    pattern: &[" I", "I "],
    key: &[('I', IngredientRow::Item(ItemKind::IronIngot))],
    result: ItemKind::Shears,
    count: 1,
  },
  // [L2825] Arrow: flint over stick over feather, yields 4.
  RecipeRow::Shaped {
    pattern: &["F", "S", "B"],
    key: &[
      ('F', IngredientRow::Item(ItemKind::Flint)),
      ('S', IngredientRow::Item(ItemKind::Stick)),
      ('B', IngredientRow::Item(ItemKind::Feather)),
    ],
    result: ItemKind::Arrow,
    count: 4,
  },
  // [L2825] Turtle Shell: five Turtle Scutes in a helmet shape.
  // APPROX: no yield in spec, 1 used.
  RecipeRow::Shaped {
    pattern: &["XXX", "X X"],
    key: &[('X', IngredientRow::Item(ItemKind::TurtleScute))],
    result: ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::TurtleShell),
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
