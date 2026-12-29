//! Spec 6.11, 8.2.10 (L2773-L2776)(L3460-L3463)(L4692): expected rows
//! 24.
//!
//! Kinds: Bucket (16); WaterBucket, LavaBucket, MilkBucket (stack 1, craft
//! remainder Bucket (L2389)); PowderSnowBucket (stack 1, no remainder, as
//! L2389 names only the other three); and `SpawnEgg(m)` for the 17
//! `MobKind`s (`ItemUse::SpawnEgg`), the Villager egg of R430, the Wolf,
//! Cat, and Horse eggs of R433, the Rabbit egg of R440, the Fox egg of
//! R441, the Armadillo egg of R442, the Llama egg of R444, and the Camel
//! egg of R445 included; TotemOfUndying (stack 1, Uncommon); Saddle
//! (stack 1, R433); the Ender Compass (stack 1, R528); and the Ship Book
//! (stack 1, R600). The eggs of the later kinds follow, that of the
//! Mooshroom last (R596).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{FluidKind, HeadKind, ItemKind, ItemUse, MobKind, Rarity};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The buckets and spawn eggs (L2773-L2776)(L3460-L3463).
pub(crate) const UTILITY: &[ItemRow] = &[
  // [L2366][L1860] Bucket, stack 16; fills from a fluid source.
  ItemRow {
    kind: ItemKind::Bucket,
    name: "bucket",
    display_name: "Bucket",
    max_stack: 16,
    use_kind: ItemUse::FillBucket,
    ..ItemRow::BASE
  },
  // [L2367][L2389][L2775] Water Bucket, stack 1, leaves a Bucket.
  ItemRow {
    kind: ItemKind::WaterBucket,
    name: "water_bucket",
    display_name: "Water Bucket",
    max_stack: 1,
    craft_remainder: Some(ItemKind::Bucket),
    use_kind: ItemUse::EmptyBucket(FluidKind::Water),
    ..ItemRow::BASE
  },
  // [L2367][L2389][L2775] Lava Bucket, stack 1, leaves a Bucket.
  ItemRow {
    kind: ItemKind::LavaBucket,
    name: "lava_bucket",
    display_name: "Lava Bucket",
    max_stack: 1,
    craft_remainder: Some(ItemKind::Bucket),
    use_kind: ItemUse::EmptyBucket(FluidKind::Lava),
    ..ItemRow::BASE
  },
  // [L2367][L2389][L2692] Milk Bucket, stack 1, leaves a Bucket.
  ItemRow {
    kind: ItemKind::MilkBucket,
    name: "milk_bucket",
    display_name: "Milk Bucket",
    max_stack: 1,
    craft_remainder: Some(ItemKind::Bucket),
    use_kind: ItemUse::DrinkMilk,
    ..ItemRow::BASE
  },
  // [L2367][L2775] Powder Snow Bucket, stack 1.
  // No remainder: L2389 names only Water, Lava, and Milk.
  ItemRow {
    kind: ItemKind::PowderSnowBucket,
    name: "powder_snow_bucket",
    display_name: "Powder Snow Bucket",
    max_stack: 1,
    use_kind: ItemUse::PlacePowderSnow,
    ..ItemRow::BASE
  },
  // [L4692][L2367][L2373] Totem of Undying: stack 1, Uncommon; held in
  // a hand, it prevents a death (the effects are in haiku_player).
  ItemRow {
    kind: ItemKind::TotemOfUndying,
    name: "totem_of_undying",
    display_name: "Totem of Undying",
    max_stack: 1,
    rarity: Rarity::Uncommon,
    ..ItemRow::BASE
  },
  // [L2774][L3462] Pig Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Pig),
    name: "pig_spawn_egg",
    display_name: "Pig Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Pig),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Cow Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Cow),
    name: "cow_spawn_egg",
    display_name: "Cow Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Cow),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Sheep Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Sheep),
    name: "sheep_spawn_egg",
    display_name: "Sheep Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Sheep),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Chicken Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Chicken),
    name: "chicken_spawn_egg",
    display_name: "Chicken Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Chicken),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Zombie Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Zombie),
    name: "zombie_spawn_egg",
    display_name: "Zombie Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Zombie),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Skeleton Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Skeleton),
    name: "skeleton_spawn_egg",
    display_name: "Skeleton Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Skeleton),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Creeper Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Creeper),
    name: "creeper_spawn_egg",
    display_name: "Creeper Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Creeper),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Villager Spawn Egg (R430). The Faithful pack has
  // item/villager_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Villager),
    name: "villager_spawn_egg",
    display_name: "Villager Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Villager),
    ..ItemRow::BASE
  },
  // [L2367][L2590] Saddle, stack 1: equips a mount (R433). Its recipe
  // (L2825) is a gap, and the loot that holds it is a gap (R357).
  ItemRow {
    kind: ItemKind::Saddle,
    name: "saddle",
    display_name: "Saddle",
    max_stack: 1,
    ..ItemRow::BASE
  },
  // [S4][S6.4] Ender Compass (R528): the item of the stronghold ritual.
  // Stack 1, as the Saddle. APPROX: no rarity rank (the spec gives none).
  // It has no recipe and no use yet: the ritual that makes it and the needle
  // that points to a Gatehouse door are later work. Its picture is the
  // pack's `compass_00.png`, through ITEM_FILE_ALIASES (texture_pack.rs).
  ItemRow {
    kind: ItemKind::EnderCompass,
    name: "ender_compass",
    display_name: "Ender Compass",
    max_stack: 1,
    ..ItemRow::BASE
  },
  // [L2774][L3462] Wolf Spawn Egg (R433). The Faithful pack has
  // item/wolf_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Wolf),
    name: "wolf_spawn_egg",
    display_name: "Wolf Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Wolf),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Cat Spawn Egg (R433). The Faithful pack has
  // item/cat_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Cat),
    name: "cat_spawn_egg",
    display_name: "Cat Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Cat),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Horse Spawn Egg (R433). The Faithful pack has
  // item/horse_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Horse),
    name: "horse_spawn_egg",
    display_name: "Horse Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Horse),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Rabbit Spawn Egg (R440). The Faithful pack has
  // item/rabbit_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Rabbit),
    name: "rabbit_spawn_egg",
    display_name: "Rabbit Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Rabbit),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Fox Spawn Egg (R441). The Faithful pack has
  // item/fox_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Fox),
    name: "fox_spawn_egg",
    display_name: "Fox Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Fox),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Armadillo Spawn Egg (R442). The Faithful pack has
  // item/armadillo_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Armadillo),
    name: "armadillo_spawn_egg",
    display_name: "Armadillo Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Armadillo),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Llama Spawn Egg (R444). The Faithful pack has
  // item/llama_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Llama),
    name: "llama_spawn_egg",
    display_name: "Llama Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Llama),
    ..ItemRow::BASE
  },
  // [L2774][L3462] Camel Spawn Egg (R445). The Faithful pack has
  // item/camel_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Camel),
    name: "camel_spawn_egg",
    display_name: "Camel Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Camel),
    ..ItemRow::BASE
  },
  // Four-creatures spec 8: the Wither Skeleton Spawn Egg, the last egg.
  // No item/wither_skeleton_spawn_egg.png is in the textures folder of
  // this copy, so its sprite is a gap.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::WitherSkeleton),
    name: "wither_skeleton_spawn_egg",
    display_name: "Wither Skeleton Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::WitherSkeleton),
    ..ItemRow::BASE
  },
  // Four-creatures spec 3.2, 6.5, 7.6, 8.5 (R530): the four heads. Each
  // is worn in the head slot (`ItemDef::worn_piece`) and gives no armour.
  // APPROX: the spec names no stack size and no rarity, so each stacks to
  // 64 and ranks Common. The pack has no head sprite (its item folder
  // holds no skull or head picture for a creature), so each item shows
  // the fallback picture, and placing a head as a block is not built.
  ItemRow {
    kind: ItemKind::Head(HeadKind::Zombie),
    name: "zombie_head",
    display_name: "Zombie Head",
    ..ItemRow::BASE
  },
  ItemRow {
    kind: ItemKind::Head(HeadKind::Skeleton),
    name: "skeleton_skull",
    display_name: "Skeleton Skull",
    ..ItemRow::BASE
  },
  ItemRow {
    kind: ItemKind::Head(HeadKind::Creeper),
    name: "creeper_head",
    display_name: "Creeper Head",
    ..ItemRow::BASE
  },
  ItemRow {
    kind: ItemKind::Head(HeadKind::WitherSkeleton),
    name: "wither_skeleton_skull",
    display_name: "Wither Skeleton Skull",
    ..ItemRow::BASE
  },
  // [L3462] Vex Spawn Egg (R540). The Faithful pack has
  // item/vex_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Vex),
    name: "vex_spawn_egg",
    display_name: "Vex Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Vex),
    ..ItemRow::BASE
  },
  // [L3462] Iron Golem Spawn Egg (R576). The Faithful pack has
  // item/iron_golem_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::IronGolem),
    name: "iron_golem_spawn_egg",
    display_name: "Iron Golem Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::IronGolem),
    ..ItemRow::BASE
  },
  // [L3462] Zombie Villager Spawn Egg (R576). The Faithful pack has
  // item/zombie_villager_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::ZombieVillager),
    name: "zombie_villager_spawn_egg",
    display_name: "Zombie Villager Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::ZombieVillager),
    ..ItemRow::BASE
  },
  // [L3462] Witch Spawn Egg (R576). The Faithful pack has
  // item/witch_spawn_egg.png (checked with ls).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Witch),
    name: "witch_spawn_egg",
    display_name: "Witch Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Witch),
    ..ItemRow::BASE
  },
  // [L3462] Mooshroom Spawn Egg (R596), the last egg. Both packs have
  // item/mooshroom_spawn_egg.png (checked with find).
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Mooshroom),
    name: "mooshroom_spawn_egg",
    display_name: "Mooshroom Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Mooshroom),
    ..ItemRow::BASE
  },
  // End ship design 7.1 (R600, APPROX): the book "To Steer Her" of the
  // master's cabin. Stack 1, as the Enchanted Book. It has no recipe: each
  // great End ship holds one.
  ItemRow {
    kind: ItemKind::ShipBook,
    name: "ship_book",
    display_name: "To Steer Her",
    max_stack: 1,
    use_kind: ItemUse::ReadBook,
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
