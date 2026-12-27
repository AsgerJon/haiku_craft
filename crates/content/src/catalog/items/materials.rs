//! Spec 6.11, 7.2, 7.4 (L2773-L2776)(L2813-L2937): expected rows 57.
//!
//! Kinds: `Dye(c)` for the 16 `DyeColor`s, `Seeds(s)` for the 4 `SeedKind`s
//! (each `places` its crop or stem), and Stick, Coal, Charcoal, RawIron,
//! RawCopper, RawGold, IronIngot, CopperIngot, GoldIngot, IronNugget,
//! GoldNugget, CopperNugget, Diamond, Emerald, LapisLazuli, Redstone, Flint,
//! Feather, String, Leather, Bone, BoneMeal, Gunpowder, Wheat, Sugar, Paper,
//! Book, Bowl, Snowball (16), ClayBall, Brick, Egg (16), GlassBottle,
//! NetheriteIngot and NetheriteScrap (fire resistant), TurtleScute, and
//! CocoaBeans (`places` Cocoa), NetherQuartz (R255, the Nether Quartz
//! Ore drop), NetherWart (R256, `places` the Nether Wart plant), and the
//! six plain items of R257: BreezeRod, BlueEgg, BrownEgg, DragonBreath,
//! DiscFragment, and BlazeRod (data only, with no use of their own), and
//! the EnchantedBook of R331 (stack 1, Rare, after the Book).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{
  BlockKind, CropKind, DyeColor, ItemKind, ItemUse, Rarity, SeedKind,
  ThrownKind,
};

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
  // [L2774] Empty Map, a blank map copied at a Cartography Table
  // (L2867). Its stack of 64 is the default, APPROX: L2774 gives no stack
  // size for maps. The pack picture is item/map.png.
  ItemRow {
    kind: ItemKind::EmptyMap,
    name: "map",
    display_name: "Empty Map",
    ..ItemRow::BASE
  },
  // [L2774] Filled Map, copied at a Cartography Table (L2867). Its stack
  // of 64 is the default, APPROX, as for the Empty Map. The picture is
  // item/filled_map.png.
  ItemRow {
    kind: ItemKind::FilledMap,
    name: "filled_map",
    display_name: "Filled Map",
    ..ItemRow::BASE
  },
  // [L2833][L2853] Book.
  ItemRow {
    kind: ItemKind::Book,
    name: "book",
    display_name: "Book",
    ..ItemRow::BASE
  },
  // [L2367] Enchanted Book: stack 1 by explicit setting. [L2374] Rare.
  // It holds enchantments (R331); a plain Book never does.
  ItemRow {
    kind: ItemKind::EnchantedBook,
    name: "enchanted_book",
    display_name: "Enchanted Book",
    max_stack: 1,
    rarity: Rarity::Rare,
    ..ItemRow::BASE
  },
  // [L2833] Bowl.
  ItemRow {
    kind: ItemKind::Bowl,
    name: "bowl",
    display_name: "Bowl",
    ..ItemRow::BASE
  },
  // [L2366][L2843] Snowball, stack 16. Thrown as a projectile (L2610,
  // L3841, R367): no damage but 3 to Blaze (L3841), which the roster
  // lacks, so only the knockback is built.
  ItemRow {
    kind: ItemKind::Snowball,
    name: "snowball",
    display_name: "Snowball",
    max_stack: 16,
    use_kind: ItemUse::Throw(ThrownKind::Snowball),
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
  // [L2366][L2853] Egg, stack 16. Thrown as a projectile (L2610, L3842,
  // R367): it may hatch a Chicken on impact (L3842).
  ItemRow {
    kind: ItemKind::Egg,
    name: "egg",
    display_name: "Egg",
    max_stack: 16,
    use_kind: ItemUse::Throw(ThrownKind::Egg),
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
  // [L2627][L2947] Netherite Upgrade Smithing Template: Uncommon (L2627).
  // APPROX: stack 64, the default, as the spec names none. Its pack
  // picture is `netherite_upgrade_smithing_template.png` (R401).
  ItemRow {
    kind: ItemKind::NetheriteUpgradeSmithingTemplate,
    name: "netherite_upgrade_smithing_template",
    display_name: "Netherite Upgrade Smithing Template",
    rarity: Rarity::Uncommon,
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
  // [L2364] Blaze Powder.
  ItemRow {
    kind: ItemKind::BlazePowder,
    name: "blaze_powder",
    display_name: "Blaze Powder",
    ..ItemRow::BASE
  },
  // [L2366] Ender Pearl.
  ItemRow {
    kind: ItemKind::EnderPearl,
    name: "ender_pearl",
    display_name: "Ender Pearl",
    max_stack: 16,
    use_kind: ItemUse::ThrowPearl,
    ..ItemRow::BASE
  },
  // [L2364] Eye of Ender.
  ItemRow {
    kind: ItemKind::EyeOfEnder,
    name: "ender_eye",
    display_name: "Eye of Ender",
    // R536: used in the air it is thrown toward the nearest Gatehouse
    // (design 6.5). On a frame or a pedestal the block use comes first.
    use_kind: ItemUse::Throw(ThrownKind::EyeOfEnder),
    ..ItemRow::BASE
  },
  // [L2364] Ghast Tear.
  ItemRow {
    kind: ItemKind::GhastTear,
    name: "ghast_tear",
    display_name: "Ghast Tear",
    ..ItemRow::BASE
  },
  // [L2364] Magma Cream.
  ItemRow {
    kind: ItemKind::MagmaCream,
    name: "magma_cream",
    display_name: "Magma Cream",
    ..ItemRow::BASE
  },
  // [L2364] Nether Star.
  ItemRow {
    kind: ItemKind::NetherStar,
    name: "nether_star",
    display_name: "Nether Star",
    ..ItemRow::BASE
  },
  // [L2364] Fermented Spider Eye.
  ItemRow {
    kind: ItemKind::FermentedSpiderEye,
    name: "fermented_spider_eye",
    display_name: "Fermented Spider Eye",
    ..ItemRow::BASE
  },
  // [L2364] Glistering Melon Slice.
  ItemRow {
    kind: ItemKind::GlisteringMelonSlice,
    name: "glistering_melon_slice",
    display_name: "Glistering Melon Slice",
    ..ItemRow::BASE
  },
  // [L2364] Glowstone Dust.
  ItemRow {
    kind: ItemKind::GlowstoneDust,
    name: "glowstone_dust",
    display_name: "Glowstone Dust",
    ..ItemRow::BASE
  },
  // [L2364] Honeycomb. Its use waxes copper (L4454; R421).
  ItemRow {
    kind: ItemKind::Honeycomb,
    name: "honeycomb",
    display_name: "Honeycomb",
    use_kind: ItemUse::WaxOn,
    ..ItemRow::BASE
  },
  // [L2364] Ink Sac.
  ItemRow {
    kind: ItemKind::InkSac,
    name: "ink_sac",
    display_name: "Ink Sac",
    ..ItemRow::BASE
  },
  // [L2364] Glow Ink Sac.
  ItemRow {
    kind: ItemKind::GlowInkSac,
    name: "glow_ink_sac",
    display_name: "Glow Ink Sac",
    ..ItemRow::BASE
  },
  // [L2364] Nautilus Shell.
  ItemRow {
    kind: ItemKind::NautilusShell,
    name: "nautilus_shell",
    display_name: "Nautilus Shell",
    ..ItemRow::BASE
  },
  // [L2364] Heart of the Sea.
  ItemRow {
    kind: ItemKind::HeartOfTheSea,
    name: "heart_of_the_sea",
    display_name: "Heart of the Sea",
    ..ItemRow::BASE
  },
  // [L2364] Prismarine Shard.
  ItemRow {
    kind: ItemKind::PrismarineShard,
    name: "prismarine_shard",
    display_name: "Prismarine Shard",
    ..ItemRow::BASE
  },
  // [L2364] Prismarine Crystals.
  ItemRow {
    kind: ItemKind::PrismarineCrystals,
    name: "prismarine_crystals",
    display_name: "Prismarine Crystals",
    ..ItemRow::BASE
  },
  // [L2364] Rabbit Hide.
  ItemRow {
    kind: ItemKind::RabbitHide,
    name: "rabbit_hide",
    display_name: "Rabbit Hide",
    ..ItemRow::BASE
  },
  // [L2364] Rabbit Foot.
  ItemRow {
    kind: ItemKind::RabbitFoot,
    name: "rabbit_foot",
    display_name: "Rabbit Foot",
    ..ItemRow::BASE
  },
  // [L2364] Shulker Shell.
  ItemRow {
    kind: ItemKind::ShulkerShell,
    name: "shulker_shell",
    display_name: "Shulker Shell",
    ..ItemRow::BASE
  },
  // [L2364] Slime Ball.
  ItemRow {
    kind: ItemKind::SlimeBall,
    name: "slime_ball",
    display_name: "Slime Ball",
    ..ItemRow::BASE
  },
  // [L2364] Echo Shard.
  ItemRow {
    kind: ItemKind::EchoShard,
    name: "echo_shard",
    display_name: "Echo Shard",
    ..ItemRow::BASE
  },
  // [L2364] Amethyst Shard.
  ItemRow {
    kind: ItemKind::AmethystShard,
    name: "amethyst_shard",
    display_name: "Amethyst Shard",
    ..ItemRow::BASE
  },
  // [L2364] Phantom Membrane.
  ItemRow {
    kind: ItemKind::PhantomMembrane,
    name: "phantom_membrane",
    display_name: "Phantom Membrane",
    ..ItemRow::BASE
  },
  // [L1636][L2363] Nether Quartz, the drop of Nether Quartz Ore; stack 64
  // by the default (L2363). It is smelted (L2932) and blasted (L2940)
  // from that ore (R400), and it is the Quartz trim material (L2620;
  // R566). Its pack picture is `quartz.png`, through ITEM_FILE_ALIASES
  // (R255, APPROX).
  ItemRow {
    kind: ItemKind::NetherQuartz,
    name: "nether_quartz",
    display_name: "Nether Quartz",
    ..ItemRow::BASE
  },
  // [L1687][L1793][L2364] Nether Wart: places the plant on Soul Sand
  // (R256). Stack 64 by the default (L2364), as the spec names no stack
  // for it. Its pack picture is `nether_wart.png` by its own name, with no
  // alias. The plant's drop is 2 to 4 (L1687). The brewing use (L2963,
  // 7.6) is built in R402. The Red Nether Bricks craft (L2841, R206) is a
  // gap.
  ItemRow {
    kind: ItemKind::NetherWart,
    name: "nether_wart",
    display_name: "Nether Wart",
    places: Some(BlockKind::Crop(CropKind::NetherWart)),
    use_kind: ItemUse::Place,
    ..ItemRow::BASE
  },
  // [L2364][L2371][L2525][L2853] Breeze Rod: Common (no rank, L2371), stack
  // 64 by the default (L2364). It repairs the Mace and makes the Wind Charge
  // (L2525, L2853); neither is built (R257). The breeze mob that drops it
  // (L3696) is outside v1, so no mob drops it. Its pack picture is
  // `breeze_rod.png`, by its own name.
  ItemRow {
    kind: ItemKind::BreezeRod,
    name: "breeze_rod",
    display_name: "Breeze Rod",
    ..ItemRow::BASE
  },
  // [L2366][L2371] Blue Egg: Common (no rank, L2371), stack 16 (L2366), as
  // the Egg. The chicken variants that drop it are outside v1 (R257), so
  // it has no source, and it has no use or throw, as the Egg (a gap).
  ItemRow {
    kind: ItemKind::BlueEgg,
    name: "blue_egg",
    display_name: "Blue Egg",
    max_stack: 16,
    ..ItemRow::BASE
  },
  // [L2366][L2371] Brown Egg: Common (no rank, L2371), stack 16 (L2366), as
  // the Egg. The chicken variants that drop it are outside v1 (R257), so
  // it has no source, and it has no use or throw, as the Egg (a gap).
  ItemRow {
    kind: ItemKind::BrownEgg,
    name: "brown_egg",
    display_name: "Brown Egg",
    max_stack: 16,
    ..ItemRow::BASE
  },
  // [L2373][L2389][L2364] Dragon Breath: Uncommon (L2373), stack 64 by the
  // default (L2364). In crafting it leaves a Glass Bottle (L2389), set as
  // `craft_remainder` (R257). The lingering potion item is built in R402
  // (L2968); the cloud damage of the dragon (L4597) is a gap.
  ItemRow {
    kind: ItemKind::DragonBreath,
    name: "dragon_breath",
    display_name: "Dragon Breath",
    rarity: Rarity::Uncommon,
    craft_remainder: Some(ItemKind::GlassBottle),
    ..ItemRow::BASE
  },
  // [L2373][L2732][L2853][L2364] Disc Fragment: Uncommon (L2373), stack 64
  // by the default (L2364). Nine of them make Music Disc 5 (L2853), which
  // is not built (R257), so this is data only. Its pack picture is
  // `disc_fragment_5.png`, through ITEM_FILE_ALIASES (R257, APPROX: the
  // spec names the item only as Disc Fragment).
  ItemRow {
    kind: ItemKind::DiscFragment,
    name: "disc_fragment",
    display_name: "Disc Fragment",
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2364][L2371][L2396][L2910] Blaze Rod: Common (no rank, L2371), stack
  // 64 by the default (L2364). A furnace fuel of 2400 ticks (L2910), set in
  // fuels.rs (R257). Its recipes are gaps (R257): Blaze Powder (L2853, the
  // brewing fuel), the Brewing Stand (L2853), and the End Rod (L2853). The
  // Copper Bulb recipe takes it (L2847, R422). Its Blaze mob drop (L3695)
  // is outside v1.
  ItemRow {
    kind: ItemKind::BlazeRod,
    name: "blaze_rod",
    display_name: "Blaze Rod",
    ..ItemRow::BASE
  },
  // [L2610][L2364] Fire Charge, stack 64 by the default (L2364). Thrown as
  // a projectile (R367): on impact it sets fire in front of a flammable
  // block, and it ignites TNT (L2113). Its recipe (L2853) is a gap, and so
  // is its dispenser throw (R307).
  ItemRow {
    kind: ItemKind::FireCharge,
    name: "fire_charge",
    display_name: "Fire Charge",
    use_kind: ItemUse::Throw(ThrownKind::FireCharge),
    ..ItemRow::BASE
  },
  // [L2610][L2364][L2386] Wind Charge, stack 64 by the default (L2364),
  // with a 10 tick cooldown on the item kind (L2386, R367). Thrown (L2610);
  // on impact it presses switches and pushes entities (L2085, L3850). Its
  // recipe (L2853) is a gap, and so is the Breeze Wind Charge (L3851).
  ItemRow {
    kind: ItemKind::WindCharge,
    name: "wind_charge",
    display_name: "Wind Charge",
    use_kind: ItemUse::Throw(ThrownKind::WindCharge),
    ..ItemRow::BASE
  },
  // [L2373][L2610][L2364][L3845] Experience Bottle: Uncommon (L2373), stack
  // 64 by the default (L2364). Thrown (L2610); on impact it releases
  // experience orbs (L3845, R367). Its enchantment glint (L2383) is a gap,
  // since no glint is built.
  ItemRow {
    kind: ItemKind::ExperienceBottle,
    name: "experience_bottle",
    display_name: "Experience Bottle",
    rarity: Rarity::Uncommon,
    use_kind: ItemUse::Throw(ThrownKind::ExperienceBottle),
    ..ItemRow::BASE
  },
  // [L2367][L2696] Potion: stack 1. The potion type rides on the stack
  // (R402). Drinking it takes 1.6 s and leaves a Glass Bottle (L2696).
  ItemRow {
    kind: ItemKind::Potion,
    name: "potion",
    display_name: "Potion",
    max_stack: 1,
    use_kind: ItemUse::DrinkPotion,
    ..ItemRow::BASE
  },
  // [L2367][L2610] Splash Potion: stack 1, thrown (10.12.1). Using it
  // throws it, and it bursts over the living things near its impact
  // (potion spec, Forms; R548).
  ItemRow {
    kind: ItemKind::SplashPotion,
    name: "splash_potion",
    display_name: "Splash Potion",
    max_stack: 1,
    use_kind: ItemUse::Throw(ThrownKind::SplashPotion),
    ..ItemRow::BASE
  },
  // [L2367][L2610] Lingering Potion: stack 1, thrown (10.12.2). Using it
  // throws it, and it leaves a cloud at its impact (potion spec, Forms;
  // R548).
  ItemRow {
    kind: ItemKind::LingeringPotion,
    name: "lingering_potion",
    display_name: "Lingering Potion",
    max_stack: 1,
    use_kind: ItemUse::Throw(ThrownKind::LingeringPotion),
    ..ItemRow::BASE
  },
  // [R547] Tipped Arrow: the potion spec's fourth form (Overview and
  // Forms). Stack 64 as the Arrow (older description, L2364). The potion
  // type rides on the stack. Its pictures are the pack's
  // `tipped_arrow_base.png` and the tinted `tipped_arrow_head.png`
  // (texture_pack.rs ITEM_FILE_ALIASES). A bow shoots it as it shoots an
  // Arrow (L2604: all arrows share the arrow tag; R548); the row itself
  // has no use.
  ItemRow {
    kind: ItemKind::TippedArrow,
    name: "tipped_arrow",
    display_name: "Tipped Arrow",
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
