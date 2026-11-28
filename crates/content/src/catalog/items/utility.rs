//! Spec 6.11, 8.2.10 (L2773-L2776)(L3460-L3463)(L4692): expected rows
//! 14.
//!
//! Kinds: Bucket (16); WaterBucket, LavaBucket, MilkBucket (stack 1, craft
//! remainder Bucket (L2389)); PowderSnowBucket (stack 1, no remainder, as
//! L2389 names only the other three); and `SpawnEgg(m)` for the 8
//! `MobKind`s (`ItemUse::SpawnEgg`); TotemOfUndying (stack 1, Uncommon).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{FluidKind, ItemKind, ItemUse, MobKind, Rarity};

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
  // [L2774][L3462] Spider Spawn Egg.
  ItemRow {
    kind: ItemKind::SpawnEgg(MobKind::Spider),
    name: "spider_spawn_egg",
    display_name: "Spider Spawn Egg",
    use_kind: ItemUse::SpawnEgg(MobKind::Spider),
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
