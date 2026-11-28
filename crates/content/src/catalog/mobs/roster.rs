//! Spec 8.3, 8.6 (L3468-L3588)(L3666-L3700): expected rows 8.
//!
//! One `MobDef` per `MobKind`; sizes are our own (R11).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  FoodKind, ItemKind, LootCondition, LootEntry, LootItem, MobAttack, MobDef,
  MobKind, SpawnCategory, SpawnRule, XpReward,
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
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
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
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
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
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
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
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3347] Animal light and placement rules.
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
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
    // [L208] Burns in daylight.
    burns_in_daylight: true,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5 (the baby 12 is not this row).
    xp: XpReward::Fixed(5),
    // [L3676] Rotten Flesh 0 to 2. Left out, because the form has no
    // home for them: the rare one-of Iron Ingot, Carrot, Baked Potato;
    // Red Mushroom if riding a Zombie Horse; Music Disc if a baby rides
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
    // [L208] Burns in daylight.
    burns_in_daylight: true,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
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
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
    // [L3691] Gunpowder 0 to 2. Left out: the Music Disc if killed by a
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
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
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
