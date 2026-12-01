//! Spec 8.3, 8.6 (L3468-L3588)(L3666-L3700): expected rows 12 (the eight
//! MUST creatures, the villager of R430, and the wolf, cat, and horse of
//! R433).
//!
//! One `MobDef` per `MobKind`; sizes are our own (R11).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  FoodKind, ItemKind, LootCondition, LootEntry, LootItem, MobAttack, MobDef,
  MobKind, SeedKind, SpawnCategory, SpawnRule, TameRule, XpReward,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// One row per mob kind (Spec 8.3, 8.6).
pub(crate) const ROSTER: &[MobDef] = &[
  // [L3476] Pig: health 10, speed 0.25, no attack, follow 16.
  MobDef {
    kind: MobKind::Pig,
    name: "pig",
    display_name: "Pig",
    // [L3301] Passive land animal.
    category: SpawnCategory::Creature,
    max_health: 10.0,
    movement_speed: 0.25,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.9,
    height: 0.9,
    eye_height: 0.75,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3618] Pig: Carrot, Potato, Beetroot (Spec 8.5.1).
    breed_foods: &[
      ItemKind::Food(FoodKind::Carrot),
      ItemKind::Food(FoodKind::Potato),
      ItemKind::Food(FoodKind::Beetroot),
    ],
    tame: None,
    // [L3713] Porkchop 1 to 3.
    loot: &[LootEntry {
      item: LootItem::Item(ItemKind::Food(FoodKind::Porkchop)),
      min: 1,
      max: 3,
      chance: 1.0,
      player_kill_only: false,
      condition: LootCondition::Always,
      cooks_when_burning: true,
    }],
  },
  // [L3477] Cow: health 10, speed 0.2, no attack, follow 16.
  MobDef {
    kind: MobKind::Cow,
    name: "cow",
    display_name: "Cow",
    // [L3301] Passive land animal.
    category: SpawnCategory::Creature,
    max_health: 10.0,
    movement_speed: 0.2,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.9,
    height: 1.4,
    eye_height: 1.3,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3617] Cow: Wheat (Spec 8.5.1).
    breed_foods: &[ItemKind::Wheat],
    tame: None,
    // [L3714] Leather 0 to 2; Beef 1 to 3.
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Leather),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Beef)),
        min: 1,
        max: 3,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: true,
      },
    ],
  },
  // [L3479] Sheep: health 8, speed 0.23, no attack, follow 16.
  MobDef {
    kind: MobKind::Sheep,
    name: "sheep",
    display_name: "Sheep",
    // [L3301] Passive land animal.
    category: SpawnCategory::Creature,
    max_health: 8.0,
    movement_speed: 0.23,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.9,
    height: 1.3,
    eye_height: 1.2,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3617] Sheep: Wheat (Spec 8.5.1).
    breed_foods: &[ItemKind::Wheat],
    tame: None,
    // [L3715] Mutton 1 to 2; wool of its colour if not sheared.
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Mutton)),
        min: 1,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: true,
      },
      // APPROX: the spec gives no wool count, so 1.
      LootEntry {
        item: LootItem::OwnWoolColor,
        min: 1,
        max: 1,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::NotSheared,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3480] Chicken: health 4, speed 0.25, no attack, follow 16.
  MobDef {
    kind: MobKind::Chicken,
    name: "chicken",
    display_name: "Chicken",
    // [L3301] Passive land animal.
    category: SpawnCategory::Creature,
    max_health: 4.0,
    movement_speed: 0.25,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.4,
    height: 0.7,
    eye_height: 0.6,
    // [L4583] Immune to fall damage.
    fall_immune: true,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3619] Chicken: Wheat, Melon, Pumpkin and Beetroot Seeds
    // (Spec 8.5.1). Torchflower Seeds and Pitcher Pod are gaps,
    // since the catalog has no such items.
    breed_foods: &[
      ItemKind::Seeds(SeedKind::Wheat),
      ItemKind::Seeds(SeedKind::Melon),
      ItemKind::Seeds(SeedKind::Pumpkin),
      ItemKind::Seeds(SeedKind::Beetroot),
    ],
    tame: None,
    // [L3716] Feather 0 to 2; Chicken (no count given).
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Feather),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      // APPROX: the spec gives no count for the chicken, so 1.
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Chicken)),
        min: 1,
        max: 1,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: true,
      },
    ],
  },
  // [L3527] Zombie: health 20, speed 0.23, melee 3, follow 35, armor 2.
  MobDef {
    kind: MobKind::Zombie,
    name: "zombie",
    display_name: "Zombie",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 20.0,
    movement_speed: 0.23,
    attack: MobAttack::Melee { damage: 3.0 },
    follow_range: 35.0,
    // [L3527] Natural armor 2.
    armor: 2.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 1.95,
    eye_height: 1.75,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Undead.
    undead: true,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Burns in daylight.
    burns_in_daylight: true,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5 (the baby 12 is not this row).
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    // [L3676] Rotten Flesh 0 to 2. Left out, because the form has no
    // home for them: the rare one-of Iron Ingot, Carrot, Baked Potato;
    // Red Mushroom if riding a Zombie Horse; Music Disc if a baby rides
    tame: None,
    // a chicken.
    loot: &[LootEntry {
      item: LootItem::Item(ItemKind::Food(FoodKind::RottenFlesh)),
      min: 0,
      max: 2,
      chance: 1.0,
      player_kill_only: false,
      condition: LootCondition::Always,
      cooks_when_burning: false,
    }],
  },
  // [L3531] Skeleton: health 20, speed 0.25, bow, follow 16.
  MobDef {
    kind: MobKind::Skeleton,
    name: "skeleton",
    display_name: "Skeleton",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 20.0,
    movement_speed: 0.25,
    attack: MobAttack::Bow,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for it, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 1.95,
    eye_height: 1.75,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Undead.
    undead: true,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Burns in daylight.
    burns_in_daylight: true,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    tame: None,
    // [L3685] Arrow 0 to 2, Bone 0 to 2.
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Arrow),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Bone),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3535] Creeper: health 20, speed 0.25, fuse 30, power 3.
  MobDef {
    kind: MobKind::Creeper,
    name: "creeper",
    display_name: "Creeper",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 20.0,
    movement_speed: 0.25,
    attack: MobAttack::Explode {
      power: 3.0,
      fuse: 30,
    },
    follow_range: 16.0,
    // APPROX: the spec gives no armor for it, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 1.7,
    eye_height: 1.5,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    // [L3691] Gunpowder 0 to 2. Left out: the Music Disc if killed by a
    tame: None,
    // Skeleton-family attacker (no such condition).
    loot: &[LootEntry {
      item: LootItem::Item(ItemKind::Gunpowder),
      min: 0,
      max: 2,
      chance: 1.0,
      player_kill_only: false,
      condition: LootCondition::Always,
      cooks_when_burning: false,
    }],
  },
  // [L3536] Spider: health 16, speed 0.3, melee 2, follow 16.
  MobDef {
    kind: MobKind::Spider,
    name: "spider",
    display_name: "Spider",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 16.0,
    movement_speed: 0.3,
    attack: MobAttack::Melee { damage: 2.0 },
    follow_range: 16.0,
    // APPROX: the spec gives no armor for it, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 1.4,
    height: 0.9,
    eye_height: 0.65,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Spider is in the Bane of Arthropods list.
    arthropod: true,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    tame: None,
    // [L3692] String 0 to 2; Spider Eye -1 to 1 (player only).
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::String),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::SpiderEye)),
        min: -1,
        max: 1,
        chance: 1.0,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3506] Villager: health 20, speed 0.5, no attack, follow 16. R430.
  MobDef {
    kind: MobKind::Villager,
    name: "villager",
    display_name: "Villager",
    // [L3301] Creature category: land animals, villagers, and traders.
    category: SpawnCategory::Creature,
    max_health: 20.0,
    movement_speed: 0.5,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for it, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 1.95,
    eye_height: 1.62,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L1161][L3301] Placed by village structures and spawn eggs, and no
    // biome list names it, so natural spawning never places one.
    spawn_rule: SpawnRule::Structure,
    // APPROX: the spec gives no reward for a villager (L3734 names only
    // animals), so the animal range of 1 to 3 is used.
    xp: XpReward::Between(1, 3),
    // [L3582] A villager breeds by food threshold (Spec 8.7), which
    // is a gap: no threshold is built, so no food is listed.
    breed_foods: &[],
    tame: None,
    // [L3730] No standard loot table drops.
    loot: &[],
  },
  // [L3491] Wolf: health 8 wild (40 tamed), speed 0.3, follow 16. R433.
  MobDef {
    kind: MobKind::Wolf,
    name: "wolf",
    display_name: "Wolf",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    max_health: 8.0,
    movement_speed: 0.3,
    // APPROX: the spec gives attack 4 (L3491), but a wild wolf is not
    // hostile in v1 (its angry state is a gap, R433), so none.
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 0.85,
    eye_height: 0.7,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339] Animal light rule. No biome list names a wolf yet, so
    // natural spawning of wolves is a gap (R433).
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3625] Breeding on meat and fish is a gap (R432 built four kinds),
    // so no food is listed.
    breed_foods: &[],
    // [L3642] A bone tames a wolf, with a 1 in 3 chance per use. A tamed
    // wolf has 40 health (L3642, L3491).
    tame: Some(TameRule {
      foods: &[ItemKind::Bone],
      one_in: 3,
      tamed_health: 40.0,
    }),
    // [L3730] No standard loot table drops.
    loot: &[],
  },
  // [L3489] Cat: health 10, speed 0.3, follow 16. R433.
  MobDef {
    kind: MobKind::Cat,
    name: "cat",
    display_name: "Cat",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    max_health: 10.0,
    movement_speed: 0.3,
    // APPROX: the spec gives attack 3 (L3489), but a cat is not hostile
    // in v1, so none. The cat's Creeper scare is a gap.
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 0.7,
    eye_height: 0.6,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339] Animal light rule. Cats spawn only in structures (L3420),
    // and no village or hut places one yet (a gap, R433).
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3624] Breeding on raw fish is a gap, so no food is listed.
    breed_foods: &[],
    // [L3643] Raw fish tames a cat. The spec gives no chance for a cat,
    // so every use tames it. APPROX: one in one. The tamed health is the
    // wild value, since the spec gives none for a cat.
    tame: Some(TameRule {
      foods: &[
        ItemKind::Food(FoodKind::Cod),
        ItemKind::Food(FoodKind::Salmon),
      ],
      one_in: 1,
      tamed_health: 10.0,
    }),
    // [L3723] String 0 to 2.
    loot: &[LootEntry {
      item: LootItem::Item(ItemKind::String),
      min: 0,
      max: 2,
      chance: 1.0,
      player_kill_only: false,
      condition: LootCondition::Always,
      cooks_when_burning: false,
    }],
  },
  // [L3482] Horse: health 53 base, speed 0.225 base, follow 16. R433.
  MobDef {
    kind: MobKind::Horse,
    name: "horse",
    display_name: "Horse",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    // APPROX: the base health of L3482. The spec rolls each horse's
    // health, which is a gap.
    max_health: 53.0,
    // APPROX: the base speed of L3482. The spec rolls each horse's speed,
    // which is a gap.
    movement_speed: 0.225,
    // [L3482] No attack.
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 1.4,
    height: 1.6,
    eye_height: 1.5,
    // [L4583] Not immune to fall damage (the spec halves it, a gap).
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339] Animal light rule. No biome list names a horse yet, so
    // natural spawning of horses is a gap (R433).
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3621] Breeding on golden foods is a gap, so no food is listed.
    breed_foods: &[],
    // [L3645] A horse is tamed by riding, not by items, so no item rule
    // is listed. Feeding raises its temper (L3650 to L3660), see
    // `horse_food` and `Mob::ride_attempt` (R433).
    tame: None,
    // [L3718] Leather 0 to 2.
    loot: &[LootEntry {
      item: LootItem::Item(ItemKind::Leather),
      min: 0,
      max: 2,
      chance: 1.0,
      player_kill_only: false,
      condition: LootCondition::Always,
      cooks_when_burning: false,
    }],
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

  #[test]
  fn r430_villager_row_matches_the_spec() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Villager)
      .expect("the roster has a villager row");
    assert_eq!(row.name, "villager");
    assert_eq!(row.category, SpawnCategory::Creature);
    assert_eq!(row.max_health, 20.0);
    assert_eq!(row.movement_speed, 0.5);
    assert_eq!(row.attack, MobAttack::None);
    assert_eq!(row.follow_range, 16.0);
    assert_eq!(row.spawn_rule, SpawnRule::Structure);
    assert!(row.loot.is_empty());
  }

  #[test]
  fn r432_breeding_foods_match_the_spec_table() {
    let foods = |kind: MobKind| -> &'static [ItemKind] {
      ROSTER
        .iter()
        .find(|d| d.kind == kind)
        .expect("the roster has the row")
        .breed_foods
    };
    assert_eq!(foods(MobKind::Cow), &[ItemKind::Wheat]);
    assert_eq!(foods(MobKind::Sheep), &[ItemKind::Wheat]);
    assert_eq!(
      foods(MobKind::Pig),
      &[
        ItemKind::Food(FoodKind::Carrot),
        ItemKind::Food(FoodKind::Potato),
        ItemKind::Food(FoodKind::Beetroot),
      ]
    );
    assert_eq!(
      foods(MobKind::Chicken),
      &[
        ItemKind::Seeds(SeedKind::Wheat),
        ItemKind::Seeds(SeedKind::Melon),
        ItemKind::Seeds(SeedKind::Pumpkin),
        ItemKind::Seeds(SeedKind::Beetroot),
      ]
    );
    let none = [
      MobKind::Zombie,
      MobKind::Skeleton,
      MobKind::Creeper,
      MobKind::Spider,
      MobKind::Villager,
    ];
    for kind in none {
      assert!(foods(kind).is_empty(), "{kind:?} breeds on no food");
    }
  }

  #[test]
  fn r433_wolf_cat_and_horse_rows_match_the_spec() {
    let row = |kind: MobKind| -> &'static MobDef {
      ROSTER
        .iter()
        .find(|d| d.kind == kind)
        .expect("the roster has the row")
    };
    let wolf = row(MobKind::Wolf);
    assert_eq!(wolf.name, "wolf");
    assert_eq!(wolf.max_health, 8.0, "the wild wolf (L3491)");
    assert_eq!(wolf.movement_speed, 0.3);
    assert_eq!(wolf.follow_range, 16.0);
    assert!(wolf.loot.is_empty(), "no standard loot (L3730)");
    let cat = row(MobKind::Cat);
    assert_eq!(cat.max_health, 10.0, "the cat (L3489)");
    assert_eq!(cat.movement_speed, 0.3);
    let horse = row(MobKind::Horse);
    assert_eq!(horse.max_health, 53.0, "the base horse (L3482)");
    assert_eq!(horse.movement_speed, 0.225, "the base horse (L3482)");
    assert_eq!(horse.loot.len(), 1, "leather only (L3718)");
  }

  #[test]
  fn r433_the_tame_rules_are_the_bone_and_the_raw_fish() {
    let tame = |kind: MobKind| -> Option<TameRule> {
      ROSTER
        .iter()
        .find(|d| d.kind == kind)
        .expect("the roster has the row")
        .tame
    };
    let wolf = tame(MobKind::Wolf).expect("a wolf is tamed by items");
    assert_eq!(wolf.foods, &[ItemKind::Bone]);
    assert_eq!(wolf.one_in, 3, "one use in three (L3642)");
    assert_eq!(wolf.tamed_health, 40.0, "40 health tamed (L3642)");
    let cat = tame(MobKind::Cat).expect("a cat is tamed by items");
    assert_eq!(cat.foods.len(), 2, "raw cod and raw salmon (L3643)");
    assert_eq!(cat.one_in, 1, "no spec chance, so every use (APPROX)");
    assert!(tame(MobKind::Horse).is_none(), "a horse is tamed by riding");
    assert!(tame(MobKind::Cow).is_none(), "a cow is not tamed");
  }
}
