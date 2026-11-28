//! Spec 6.11, 7.2, 7.4 (L2773-L2776)(L2813-L2937): expected rows 57.
//!
//! Kinds: `Dye(c)` for the 16 `DyeColor`s, `Seeds(s)` for the 4 `SeedKind`s
//! (each `places` its crop or stem), and Stick, Coal, Charcoal, RawIron,
//! RawCopper, RawGold, IronIngot, CopperIngot, GoldIngot, IronNugget,
//! GoldNugget, CopperNugget, Diamond, Emerald, LapisLazuli, Redstone, Flint,
//! Feather, String, Leather, Bone, BoneMeal, Gunpowder, Wheat, Sugar, Paper,
//! Book, Bowl, Snowball (16), ClayBall, Brick, Egg (16), GlassBottle,
//! NetheriteIngot and NetheriteScrap (fire resistant), TurtleScute, and
//! CocoaBeans (`places` Cocoa).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{BlockKind, CropKind, DyeColor, ItemKind, ItemUse, SeedKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The dyes, seeds, and plain materials (L2773-L2776)(L2813-L2937).
pub(crate) const MATERIALS: &[ItemRow] = &[
  // [L2774][L2854] White Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::White),
    name: "white_dye",
    display_name: "White Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Orange Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Orange),
    name: "orange_dye",
    display_name: "Orange Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Magenta Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Magenta),
    name: "magenta_dye",
    display_name: "Magenta Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Light Blue Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::LightBlue),
    name: "light_blue_dye",
    display_name: "Light Blue Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Yellow Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Yellow),
    name: "yellow_dye",
    display_name: "Yellow Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Lime Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Lime),
    name: "lime_dye",
    display_name: "Lime Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Pink Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Pink),
    name: "pink_dye",
    display_name: "Pink Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Gray Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Gray),
    name: "gray_dye",
    display_name: "Gray Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Light Gray Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::LightGray),
    name: "light_gray_dye",
    display_name: "Light Gray Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Cyan Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Cyan),
    name: "cyan_dye",
    display_name: "Cyan Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Purple Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Purple),
    name: "purple_dye",
    display_name: "Purple Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Blue Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Blue),
    name: "blue_dye",
    display_name: "Blue Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Brown Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Brown),
    name: "brown_dye",
    display_name: "Brown Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Green Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Green),
    name: "green_dye",
    display_name: "Green Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Red Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Red),
    name: "red_dye",
    display_name: "Red Dye",
    ..ItemRow::BASE
  },
  // [L2774][L2854] Black Dye.
  ItemRow {
    kind: ItemKind::Dye(DyeColor::Black),
    name: "black_dye",
    display_name: "Black Dye",
    ..ItemRow::BASE
  },
  // [L1692][L1689] Wheat Seeds plant Wheat.
  ItemRow {
    kind: ItemKind::Seeds(SeedKind::Wheat),
    name: "wheat_seeds",
    display_name: "Wheat Seeds",
    places: Some(BlockKind::Crop(CropKind::Wheat)),
    use_kind: ItemUse::Place,
    ..ItemRow::BASE
  },
  // [L1692][L1689] Beetroot Seeds. APPROX: they plant Beetroots, since
  // L1692 gives only the drop, at age 3.
  ItemRow {
    kind: ItemKind::Seeds(SeedKind::Beetroot),
    name: "beetroot_seeds",
    display_name: "Beetroot Seeds",
    places: Some(BlockKind::Crop(CropKind::Beetroots)),
    use_kind: ItemUse::Place,
    ..ItemRow::BASE
  },
  // [L1692][L1689] Pumpkin Seeds plant a Pumpkin Stem.
  ItemRow {
    kind: ItemKind::Seeds(SeedKind::Pumpkin),
    name: "pumpkin_seeds",
    display_name: "Pumpkin Seeds",
    places: Some(BlockKind::PumpkinStem),
    use_kind: ItemUse::Place,
    ..ItemRow::BASE
  },
  // [L1692][L1689] Melon Seeds plant a Melon Stem.
  ItemRow {
    kind: ItemKind::Seeds(SeedKind::Melon),
    name: "melon_seeds",
    display_name: "Melon Seeds",
    places: Some(BlockKind::MelonStem),
    use_kind: ItemUse::Place,
    ..ItemRow::BASE
  },
  // [L2832] Stick.
  ItemRow {
    kind: ItemKind::Stick,
    name: "stick",
    display_name: "Stick",
    ..ItemRow::BASE
  },
  // [L2911][L2932] Coal.
  ItemRow {
    kind: ItemKind::Coal,
    name: "coal",
    display_name: "Coal",
    ..ItemRow::BASE
  },
  // [L2911][L2936] Charcoal.
  ItemRow {
    kind: ItemKind::Charcoal,
    name: "charcoal",
    display_name: "Charcoal",
    ..ItemRow::BASE
  },
  // [L2843][L2932] Raw Iron.
  ItemRow {
    kind: ItemKind::RawIron,
    name: "raw_iron",
    display_name: "Raw Iron",
    ..ItemRow::BASE
  },
  // [L2843][L2932] Raw Copper.
  ItemRow {
    kind: ItemKind::RawCopper,
    name: "raw_copper",
    display_name: "Raw Copper",
    ..ItemRow::BASE
  },
  // [L2843][L2932] Raw Gold.
  ItemRow {
    kind: ItemKind::RawGold,
    name: "raw_gold",
    display_name: "Raw Gold",
    ..ItemRow::BASE
  },
  // [L2856] Iron Ingot.
  ItemRow {
    kind: ItemKind::IronIngot,
    name: "iron_ingot",
    display_name: "Iron Ingot",
    ..ItemRow::BASE
  },
  // [L2856] Copper Ingot.
  ItemRow {
    kind: ItemKind::CopperIngot,
    name: "copper_ingot",
    display_name: "Copper Ingot",
    ..ItemRow::BASE
  },
  // [L2856] Gold Ingot.
  ItemRow {
    kind: ItemKind::GoldIngot,
    name: "gold_ingot",
    display_name: "Gold Ingot",
    ..ItemRow::BASE
  },
  // [L2843][L2933] Iron Nugget.
  ItemRow {
    kind: ItemKind::IronNugget,
    name: "iron_nugget",
    display_name: "Iron Nugget",
    ..ItemRow::BASE
  },
  // [L2843][L2933] Gold Nugget.
  ItemRow {
    kind: ItemKind::GoldNugget,
    name: "gold_nugget",
    display_name: "Gold Nugget",
    ..ItemRow::BASE
  },
  // [L2843][L2933] Copper Nugget.
  ItemRow {
    kind: ItemKind::CopperNugget,
    name: "copper_nugget",
    display_name: "Copper Nugget",
    ..ItemRow::BASE
  },
  // [L2843][L2932] Diamond.
  ItemRow {
    kind: ItemKind::Diamond,
    name: "diamond",
    display_name: "Diamond",
    ..ItemRow::BASE
  },
  // [L2843][L2932] Emerald.
  ItemRow {
    kind: ItemKind::Emerald,
    name: "emerald",
    display_name: "Emerald",
    ..ItemRow::BASE
  },
  // [L2843][L2932] Lapis Lazuli.
  ItemRow {
    kind: ItemKind::LapisLazuli,
    name: "lapis_lazuli",
    display_name: "Lapis Lazuli",
    ..ItemRow::BASE
  },
  // [L1630][L2932] Redstone Dust.
  ItemRow {
    kind: ItemKind::Redstone,
    name: "redstone_dust",
    display_name: "Redstone Dust",
    ..ItemRow::BASE
  },
  // [L2825] Flint.
  ItemRow {
    kind: ItemKind::Flint,
    name: "flint",
    display_name: "Flint",
    ..ItemRow::BASE
  },
  // [L2825] Feather.
  ItemRow {
    kind: ItemKind::Feather,
    name: "feather",
    display_name: "Feather",
    ..ItemRow::BASE
  },
  // [L2825] String.
  ItemRow {
    kind: ItemKind::String,
    name: "string",
    display_name: "String",
    ..ItemRow::BASE
  },
  // [L2825] Leather.
  ItemRow {
    kind: ItemKind::Leather,
    name: "leather",
    display_name: "Leather",
    ..ItemRow::BASE
  },
  // [L2853] Bone.
  ItemRow {
    kind: ItemKind::Bone,
    name: "bone",
    display_name: "Bone",
    ..ItemRow::BASE
  },
  // [L1690][L2853] Bone Meal.
  ItemRow {
    kind: ItemKind::BoneMeal,
    name: "bone_meal",
    display_name: "Bone Meal",
    use_kind: ItemUse::BoneMeal,
    ..ItemRow::BASE
  },
  // [L2847] Gunpowder.
  ItemRow {
    kind: ItemKind::Gunpowder,
    name: "gunpowder",
    display_name: "Gunpowder",
    ..ItemRow::BASE
  },
  // [L2853] Wheat.
  ItemRow {
    kind: ItemKind::Wheat,
    name: "wheat",
    display_name: "Wheat",
    ..ItemRow::BASE
  },
  // [L2853] Sugar.
  ItemRow {
    kind: ItemKind::Sugar,
    name: "sugar",
    display_name: "Sugar",
    ..ItemRow::BASE
  },
  // [L2853] Paper.
  ItemRow {
    kind: ItemKind::Paper,
    name: "paper",
    display_name: "Paper",
    ..ItemRow::BASE
  },
  // [L2833][L2853] Book.
  ItemRow {
    kind: ItemKind::Book,
    name: "book",
    display_name: "Book",
    ..ItemRow::BASE
  },
  // [L2833] Bowl.
  ItemRow {
    kind: ItemKind::Bowl,
    name: "bowl",
    display_name: "Bowl",
    ..ItemRow::BASE
  },
  // [L2366][L2843] Snowball, stack 16.
  ItemRow {
    kind: ItemKind::Snowball,
    name: "snowball",
    display_name: "Snowball",
    max_stack: 16,
    ..ItemRow::BASE
  },
  // [L2841][L2936] Clay Ball.
  ItemRow {
    kind: ItemKind::ClayBall,
    name: "clay_ball",
    display_name: "Clay Ball",
    ..ItemRow::BASE
  },
  // [L2841][L2936] Brick.
  ItemRow {
    kind: ItemKind::Brick,
    name: "brick",
    display_name: "Brick",
    ..ItemRow::BASE
  },
  // [L2366][L2853] Egg, stack 16.
  ItemRow {
    kind: ItemKind::Egg,
    name: "egg",
    display_name: "Egg",
    max_stack: 16,
    ..ItemRow::BASE
  },
  // [L2836] Glass Bottle.
  ItemRow {
    kind: ItemKind::GlassBottle,
    name: "glass_bottle",
    display_name: "Glass Bottle",
    ..ItemRow::BASE
  },
  // [L2381][L2856][L2411] Netherite Ingot: fire resistant when dropped.
  ItemRow {
    kind: ItemKind::NetheriteIngot,
    name: "netherite_ingot",
    display_name: "Netherite Ingot",
    fire_resistant: true,
    ..ItemRow::BASE
  },
  // [L2381][L2856] Netherite Scrap: fire resistant when dropped.
  ItemRow {
    kind: ItemKind::NetheriteScrap,
    name: "netherite_scrap",
    display_name: "Netherite Scrap",
    fire_resistant: true,
    ..ItemRow::BASE
  },
  // [L2569][L2825] Turtle Scute: the Turtle Shell material.
  ItemRow {
    kind: ItemKind::TurtleScute,
    name: "turtle_scute",
    display_name: "Turtle Scute",
    ..ItemRow::BASE
  },
  // [L1687][L2853][L2854] Cocoa Beans: they place Cocoa on a jungle log.
  ItemRow {
    kind: ItemKind::CocoaBeans,
    name: "cocoa_beans",
    display_name: "Cocoa Beans",
    places: Some(BlockKind::Cocoa),
    use_kind: ItemUse::Place,
    ..ItemRow::BASE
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
