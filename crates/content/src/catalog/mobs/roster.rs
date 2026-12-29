//! Spec 8.3, 8.6 (L3468-L3588)(L3666-L3700): expected rows 22 (the seven
//! MUST creatures, the villager of R430, the wolf, cat, and horse of
//! R433, the rabbit of R440, the fox of R441, the armadillo of R442, the
//! llama of R444, and the camel of R445), and the wither skeleton of the
//! four-creatures spec (section 8), the vex of R540, the iron golem, the
//! zombie villager and the witch of R576, and the mooshroom of R596.
//!
//! One `MobDef` per `MobKind`; sizes are our own (R11).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BlockKind, FoodKind, ItemKind, LootCondition, LootEntry, LootItem,
  MobAttack, MobDef, MobKind, SeedKind, SmallFlower, SpawnCategory,
  SpawnRule, TameRule, XpReward,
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
    tame: None,
    // Spec 5.7: rotten flesh 0 to 2. Equipment drops are a gap (Spec 5.2).
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::RottenFlesh)),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      // Spec 5.7: rarely, to a player or his wolf, each with chance 0.83
      // percent. The player-only flag covers a player's kill. A wolf's
      // kill is a gap, since wolves do not fight in v1.
      LootEntry {
        item: LootItem::Item(ItemKind::IronIngot),
        min: 1,
        max: 1,
        chance: 0.0083,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Carrot)),
        min: 1,
        max: 1,
        chance: 0.0083,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      // Spec 5.7 marks the potato (V): the same chance as the others.
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Potato)),
        min: 1,
        max: 1,
        chance: 0.0083,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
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
    // Spec 4 and 6.1: 0.6 wide and 1.99 high.
    width: 0.6,
    height: 1.99,
    // Bow document, 6.1 (R690): an arrow starts 0.1 under its eyes, which
    // is 1.64 over its feet.
    eye_height: 1.74,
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
    tame: None,
    // Spec 7.6: gunpowder 0 to 2, which falls whatever killed the creeper
    // (Spec 3.6). Gap: the Music Disc (Spec 7.6) needs a skeleton's kill,
    // which the loot form cannot name, and no Music Disc item exists.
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
  // Four-creatures spec 8.1 and 8.4: health 20, speed 0.25 at rest (the
  // 0.3125 of the hunt is set in mob.rs), melee 8, follow 16.
  MobDef {
    kind: MobKind::WitherSkeleton,
    name: "wither_skeleton",
    display_name: "Wither Skeleton",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 20.0,
    movement_speed: 0.25,
    // Four-creatures spec 8.3: a stone sword hit of 8 on Normal. Easy and
    // Hard scale it in Player::hurt (four-creatures spec 3.4).
    attack: MobAttack::Melee { damage: 8.0 },
    follow_range: 16.0,
    // Four-creatures spec 8.1 and 4: no armour.
    armor: 0.0,
    // Four-creatures spec 8.1: 0.7 wide and 2.4 high.
    width: 0.7,
    height: 2.4,
    // APPROX: the spec gives no eye height, so the 1.75 that the skeleton
    // had until R690 is scaled by the height ratio 2.4 over 1.99
    // (four-creatures spec 6.1).
    eye_height: 1.75 * 2.4 / 1.99,
    // APPROX: the spec gives no fall rule, so as the other hostiles.
    fall_immune: false,
    // Four-creatures spec 3.5 and 8.4: undead.
    undead: true,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // Four-creatures spec 3.5 and 8.4: does not burn in daylight.
    burns_in_daylight: false,
    // Four-creatures spec 3.1: no Peaceful.
    allowed_in_peaceful: false,
    // Four-creatures spec 8.2 places it only in Nether fortresses, a later
    // stage. No biome list names it yet, so natural spawning never does.
    spawn_rule: SpawnRule::Structure,
    // Four-creatures spec 3.6: 5 experience.
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    tame: None,
    // Four-creatures spec 8.5: coal 0 or 1, on average 1 time in 3, which
    // is one coal with chance 1/3; bone 0 to 2. The skull is not a row: its
    // chance of 2.5 percent plus 1 point in 100 per Looting level is
    // rolled in `Mob::loot` (R530), and a charged creeper's blast gives it
    // through the head rule of the store. The stone sword is carried
    // gear (R527).
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Coal),
        min: 1,
        max: 1,
        chance: 1.0 / 3.0,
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
    // APPROX: no document gives a reward for a villager (L3734 names only
    // animals), so it gives none, as it drops nothing of its own (villager
    // document, 4.2; R574).
    xp: XpReward::None,
    // [L3582] A villager breeds by the food points of its own pack, and
    // nobody feeds it by hand (villager document, 8.3 and 8.4), so no food
    // is listed here. The foods are in `mobs/villager_food.rs` (R575).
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
    // [L3339] Animal light rule, on the wolf floors of L3351 (R435). The
    // forest, taiga, grove, savanna plateau, sparse jungle and wooded
    // badlands lists name it (R435). APPROX: the "snow" of L3351 is read
    // as the snow layer, since L1611 names the snow layer and snow block.
    spawn_rule: SpawnRule::WolfFloor,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3625] Meat, fish, and Rabbit Stew (R434). APPROX: the spec names
    // no items for "meat", so the raw and cooked forms of beef, pork,
    // mutton, chicken, and rabbit are taken (L4437 names them). The fish
    // are cod, salmon, pufferfish, and tropical fish (L3724), raw and
    // cooked, so the spec's "fish" is read as those four kinds.
    breed_foods: &[
      ItemKind::Food(FoodKind::Beef),
      ItemKind::Food(FoodKind::CookedBeef),
      ItemKind::Food(FoodKind::Porkchop),
      ItemKind::Food(FoodKind::CookedPorkchop),
      ItemKind::Food(FoodKind::Mutton),
      ItemKind::Food(FoodKind::CookedMutton),
      ItemKind::Food(FoodKind::Chicken),
      ItemKind::Food(FoodKind::CookedChicken),
      ItemKind::Food(FoodKind::Rabbit),
      ItemKind::Food(FoodKind::CookedRabbit),
      ItemKind::Food(FoodKind::Cod),
      ItemKind::Food(FoodKind::CookedCod),
      ItemKind::Food(FoodKind::Salmon),
      ItemKind::Food(FoodKind::CookedSalmon),
      ItemKind::Food(FoodKind::Pufferfish),
      ItemKind::Food(FoodKind::TropicalFish),
      ItemKind::Food(FoodKind::RabbitStew),
    ],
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
    // in v1, so none. A creeper flees a cat (Spec 7.4, in the mob AI).
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 0.7,
    eye_height: 0.6,
    // [L4583][L1939] Immune to fall damage (R572).
    fall_immune: true,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3420] Cats spawn from structures only (8.2.5 table), so no biome
    // list names one (R435). No village or hut places one yet, so a cat
    // comes only from a spawn egg (a gap, R433).
    spawn_rule: SpawnRule::Structure,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3624] Raw Cod and Raw Salmon (R434). A wild cat takes its first
    // fish as a taming use, not a breeding use: the store checks that.
    breed_foods: &[
      ItemKind::Food(FoodKind::Cod),
      ItemKind::Food(FoodKind::Salmon),
    ],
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
    // [L3339] Standard animal rule: grass below and light above 8 (L3347).
    // The plains, sunflower plains, and savanna lists name it (R435).
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3621] Golden Carrot, Golden Apple, and Enchanted Golden Apple
    // (R434). A golden food also feeds the horse (8.5.3, R433).
    breed_foods: &[
      ItemKind::Food(FoodKind::GoldenCarrot),
      ItemKind::Food(FoodKind::GoldenApple),
      ItemKind::Food(FoodKind::EnchantedGoldenApple),
    ],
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
  // [L3481] Rabbit: health 3, speed 0.3, attack 3 (not used, see below),
  // follow 16. Jumping and fleeing (L3481) are not built.
  MobDef {
    kind: MobKind::Rabbit,
    name: "rabbit",
    display_name: "Rabbit",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    max_health: 3.0,
    movement_speed: 0.3,
    // APPROX: the spec gives attack 3 (L3481), but the rabbit is passive
    // in v1 (it flees, L3481), and a melee attack would make it hunt
    // players. So none, as the wild wolf has (R433). The Killer Bunny
    // variant (L3598, attack 8) is not built.
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.5,
    height: 0.5,
    eye_height: 0.4,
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
    // [L3339][L3352] Animal light, on the rabbit floors: grass, snow,
    // snow block, and sand (R440). APPROX: "snow" is read as the snow
    // layer, as the wolf floors read it (R435).
    spawn_rule: SpawnRule::RabbitFloor,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3620] Carrot, Golden Carrot, and Dandelion (R440).
    breed_foods: &[
      ItemKind::Food(FoodKind::Carrot),
      ItemKind::Food(FoodKind::GoldenCarrot),
      ItemKind::Block(BlockKind::Flower(SmallFlower::Dandelion)),
    ],
    tame: None,
    // [L3717] Rabbit Hide 0 to 1; Rabbit 1; Rabbit Foot 10 percent (player
    // only). APPROX: the Looting bonus of the foot (13 percent plus 3 per
    // level) is a gap, since a loot entry has no Looting field, as in the
    // other rows.
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::RabbitHide),
        min: 0,
        max: 1,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Rabbit)),
        min: 1,
        max: 1,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: true,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::RabbitFoot),
        min: 1,
        max: 1,
        chance: 0.1,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3492] Fox: health 10, speed 0.3, attack 2, follow 32. R441.
  MobDef {
    kind: MobKind::Fox,
    name: "fox",
    display_name: "Fox",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    max_health: 10.0,
    movement_speed: 0.3,
    // [L3492] The spec gives attack 2. A fox never strikes in v1: like the
    // other friendly creatures (R433, R440) it stands and never hunts, so
    // the bite is inert. APPROX: the fox's sleeping and item carrying are
    // not built either.
    attack: MobAttack::Melee { damage: 2.0 },
    // [L3492] Follow range 32, twice the 16 of the other passive animals.
    follow_range: 32.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11).
    width: 0.6,
    height: 0.6,
    eye_height: 0.5,
    // [L4583] Not immune to fall damage. The fox's safe fall of 5
    // (L3492) is a gap, since no row carries a safe fall distance.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3356] Animal light, on the fox floors: grass, snow, snow
    // block, podzol, and coarse dirt (R441). APPROX: "snow" is read as the
    // snow layer, as the wolf floors read it (R435).
    spawn_rule: SpawnRule::FoxFloor,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3627] Sweet Berries (R441) and Glow Berries (R572).
    breed_foods: &[
      ItemKind::Food(FoodKind::SweetBerries),
      ItemKind::Food(FoodKind::GlowBerries),
    ],
    tame: None,
    // [L3730] No standard loot table drops (Spec 8.6.2).
    loot: &[],
  },
  // [L3487] Armadillo: health 12, speed 0.14, no attack, follow 16. R442.
  MobDef {
    kind: MobKind::Armadillo,
    name: "armadillo",
    display_name: "Armadillo",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    max_health: 12.0,
    movement_speed: 0.14,
    // [L3487] No attack, so it never strikes.
    attack: MobAttack::None,
    // [L3487] Follow range 16, as the other passive animals.
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, proportioned to the player box (R11). The
    // spec gives no size for the armadillo.
    width: 0.7,
    height: 0.6,
    eye_height: 0.5,
    // [L4583] Not on the fall-immune list, so it takes fall damage.
    fall_immune: false,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Animals are not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // [L3339][L3359] Animal light, on the armadillo floors: grass, badlands
    // terracotta, red sand, and coarse dirt (R442). APPROX: the terracotta
    // is read as the plain and the 16 dyed blocks; glazed terracotta is
    // left out, as the spec names no set.
    spawn_rule: SpawnRule::ArmadilloFloor,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3631] Spider Eye (R442).
    breed_foods: &[ItemKind::Food(FoodKind::SpiderEye)],
    tame: None,
    // [L3730] No standard loot table drops. The scute of shedding (L3730,
    // L6270) is a gap, since shedding and the brush are not built.
    loot: &[],
  },
  // [L3484] Llama: speed about 0.175, follow 16, spit attack. Health is
  // variable (R444).
  MobDef {
    kind: MobKind::Llama,
    name: "llama",
    display_name: "Llama",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    // APPROX: the spec leaves llama health variable with no base range
    // (L3484, gap L3885), so a fixed 22 stands in.
    max_health: 22.0,
    // APPROX: the spec gives "about 0.175" (L3484), so 0.175 is used.
    movement_speed: 0.175,
    // APPROX: the spec gives a spit attack (L3484, projectile L3853). No
    // ranged attack is built for a friendly creature, so none is given.
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, that of its model up to the brow (R444, R557;
    // 1.5 high until then).
    width: 0.9,
    height: 1.9,
    eye_height: 1.8,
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
    // [L3339][L3347] Standard animal rule: grass below, light above 8.
    // The savanna plateau and windswept lists name it (R444, L3406).
    spawn_rule: SpawnRule::Animal,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3622] Wheat and Hay Bale (Spec 8.5.1, R444).
    breed_foods: &[
      ItemKind::Wheat,
      ItemKind::Block(BlockKind::HayBale),
    ],
    // [L3645] A llama is tamed by riding temper, which is not built (a
    // gap, R444), so no item rule is listed.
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
  // [L3486] Camel: health 32, speed 0.09, no attack, follow 16. The jump,
  // the step height, and the dash are not fields of this row (R445).
  MobDef {
    kind: MobKind::Camel,
    name: "camel",
    display_name: "Camel",
    // [L3301] Passive land animal, in the Creature category.
    category: SpawnCategory::Creature,
    max_health: 32.0,
    movement_speed: 0.09,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: our own size, taller than the horse (R11, R445). The spec
    // gives the camel no box size.
    // R557: that of its model up to the hump (2.0 high until then).
    width: 1.7,
    height: 2.3,
    // APPROX: our own eye height, 0.9 of the box height (R11, R445).
    eye_height: 2.07,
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
    // [L3357] Stands on any sand block (R445). APPROX: the animal light
    // of [L3339] is taken as well, since the spec lists only the floors.
    spawn_rule: SpawnRule::SandFloor,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3623] Cactus (Spec 8.5.1, R445).
    breed_foods: &[ItemKind::Block(BlockKind::Cactus)],
    // [L3647] A camel is ridden by two players, not tamed by an item, so
    // no tame rule is listed.
    tame: None,
    // [L3730] No standard loot table drops.
    loot: &[],
  },
  // [L3550] Vex (R540): health 14, flying, attack 4, follow 16. It passes
  // through solid cells (`Mob::tick` moves it without collision), and
  // only a spawner makes it (stronghold design 4, 13.4).
  MobDef {
    kind: MobKind::Vex,
    name: "vex",
    display_name: "Vex",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 14.0,
    // APPROX: the description gives the speed as "flying" and no number.
    // 0.3 blocks a tick is the speed of its hunt and one third of that
    // its drift (6 and 2 blocks a second, a little above a walking
    // player, below a sprinting one).
    movement_speed: 0.3,
    // [L3550] The attack figure is 4, a blow of 4 on Normal. Easy and
    // Hard scale it in Player::hurt.
    attack: MobAttack::Melee { damage: 4.0 },
    follow_range: 16.0,
    // APPROX: the description gives no armour for it, so 0.
    armor: 0.0,
    // APPROX: the description calls it small and gives no box. 0.4 by
    // 0.8 is our own size, a little under half the player's height.
    width: 0.4,
    height: 0.8,
    // APPROX: our own eye height, 0.64 of the box height.
    eye_height: 0.51,
    // APPROX: it flies, so a fall does not hurt it.
    fall_immune: true,
    // [L4904] The undead list names skeletons, zombies, the Wither and
    // the Phantom, so the vex is not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Not in the list of creatures that burn in daylight.
    burns_in_daylight: false,
    // [L3317] The Vex is named as allowed in Peaceful. It has no natural
    // spawning, and a spawner makes none on Peaceful, so this keeps only
    // the vexes that already live.
    allowed_in_peaceful: true,
    // The description gives it no natural spawning ("summoned by Evoker"
    // and, here, by the spawners of a sanctuary), so no biome list names
    // it.
    spawn_rule: SpawnRule::Structure,
    // [L3734] Endermite, Vex and Magma Cube reward 3.
    xp: XpReward::Fixed(3),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    tame: None,
    // [L3730] No standard loot table drops.
    loot: &[],
  },
  // [L3509] Iron Golem: health 100, speed 0.25, attack 15, follow 16
  // (R576). Knockback does not move it (`Mob::knockback_resistance`), and
  // an iron ingot heals it by 25 (`EntityStore::use_on`).
  MobDef {
    kind: MobKind::IronGolem,
    name: "iron_golem",
    display_name: "Iron Golem",
    // APPROX: L3307 lists golems as Miscellaneous, a category that this
    // game does not have. The creature category is as friendly and as
    // persistent, and `EntityStore::count` leaves golems out of its cap.
    category: SpawnCategory::Creature,
    max_health: 100.0,
    movement_speed: 0.25,
    attack: MobAttack::Melee { damage: 15.0 },
    follow_range: 16.0,
    // APPROX: the spec gives no armor for it, so 0.
    armor: 0.0,
    // APPROX: our own size, as high as its model and as wide as its body
    // and a part of its arms (R11).
    width: 1.4,
    height: 2.7,
    eye_height: 2.4,
    // [L1939][L4583] Immune to fall damage.
    fall_immune: true,
    // [L4904] Not undead.
    undead: false,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Does not burn in daylight.
    burns_in_daylight: false,
    // [L3317] Not on the Peaceful exclusion list.
    allowed_in_peaceful: true,
    // Villagers call it (villager document, 13.3), and no biome list names
    // it, so natural spawning never places one.
    spawn_rule: SpawnRule::Structure,
    // APPROX: L3734 names monsters and animals, and a golem is neither, so
    // it gives no reward.
    xp: XpReward::None,
    // [L3613] Not in the breeding list.
    breed_foods: &[],
    tame: None,
    // [L3710] Poppy 0 to 2, Iron Ingot 3 to 5.
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Block(BlockKind::Flower(
          SmallFlower::Poppy,
        ))),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::IronIngot),
        min: 3,
        max: 5,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3530] Zombie Villager: health 20, speed 0.23, melee 3, follow 35,
  // armor 2, as the zombie (R576).
  MobDef {
    kind: MobKind::ZombieVillager,
    name: "zombie_villager",
    display_name: "Zombie Villager",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 20.0,
    movement_speed: 0.23,
    attack: MobAttack::Melee { damage: 3.0 },
    follow_range: 35.0,
    // [L3530] Natural armor 2.
    armor: 2.0,
    // APPROX: the size and the eye height of the zombie (R11).
    width: 0.6,
    height: 1.95,
    eye_height: 1.75,
    // [L4583] Not immune to fall damage.
    fall_immune: false,
    // [L4904] Undead, as a variant of the zombie.
    undead: true,
    // [L4841] Not in the Bane of Arthropods list.
    arthropod: false,
    // [L208] Burns in daylight.
    burns_in_daylight: true,
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // [L3337][L3345] Standard hostile, monster light rule. GAP: no biome
    // list names it yet, though L3376 does with weight 5, so it does not
    // appear by itself.
    spawn_rule: SpawnRule::MonsterLight,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    tame: None,
    // [L3679] Rotten Flesh 0 to 2; rare iron, carrot or potato, with the
    // chances of the zombie's row (APPROX: L3679 says only "rare").
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::RottenFlesh)),
        min: 0,
        max: 2,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::IronIngot),
        min: 1,
        max: 1,
        chance: 0.0083,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Carrot)),
        min: 1,
        max: 1,
        chance: 0.0083,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::Potato)),
        min: 1,
        max: 1,
        chance: 0.0083,
        player_kill_only: true,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3541] Witch: health 26, speed 0.25, follow 16 (R576).
  MobDef {
    kind: MobKind::Witch,
    name: "witch",
    display_name: "Witch",
    // [L3300] Hostile monster.
    category: SpawnCategory::Monster,
    max_health: 26.0,
    movement_speed: 0.25,
    // GAP: L3541 gives it potions to throw, which are not built. A bottle
    // of this game belongs to the player (R548), so a witch needs an owner
    // of its own there first. Until then it strolls and harms nobody.
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for it, so 0.
    armor: 0.0,
    // APPROX: the size and the eye height of the villager it was (R11).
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
    // [L3317] Not allowed in Peaceful.
    allowed_in_peaceful: false,
    // Lightning makes it of a villager (villager document, 13.6). GAP: the
    // biome lists that name it, and the hut of a swamp (L1369), do not
    // place it yet.
    spawn_rule: SpawnRule::Structure,
    // [L3734] Monster default 5.
    xp: XpReward::Fixed(5),
    // [L3613] Hostile monsters are not in the breeding list.
    breed_foods: &[],
    tame: None,
    // [L3700] 1 to 3 rolls of six items, the stick twice as likely, 0 to 2
    // each, and Redstone 4 to 8. APPROX: an entry has no rolls, so each has
    // the chance that it has in 2 rolls, the mean: 2 in 7, and 4 in 7 for
    // the stick.
    loot: &[
      LootEntry {
        item: LootItem::Item(ItemKind::GlowstoneDust),
        min: 0,
        max: 2,
        chance: 2.0 / 7.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Sugar),
        min: 0,
        max: 2,
        chance: 2.0 / 7.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Food(FoodKind::SpiderEye)),
        min: 0,
        max: 2,
        chance: 2.0 / 7.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::GlassBottle),
        min: 0,
        max: 2,
        chance: 2.0 / 7.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Gunpowder),
        min: 0,
        max: 2,
        chance: 2.0 / 7.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Stick),
        min: 0,
        max: 2,
        chance: 4.0 / 7.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
      LootEntry {
        item: LootItem::Item(ItemKind::Redstone),
        min: 4,
        max: 8,
        chance: 1.0,
        player_kill_only: false,
        condition: LootCondition::Always,
        cooks_when_burning: false,
      },
    ],
  },
  // [L3478] Mooshroom: health 10, speed 0.2, no attack, follow 16 (R596).
  // Its bowls and flowers are `EntityStore::use_on_mooshroom`.
  MobDef {
    kind: MobKind::Mooshroom,
    name: "mooshroom",
    display_name: "Mooshroom",
    // [L3301] Passive land animal.
    category: SpawnCategory::Creature,
    max_health: 10.0,
    movement_speed: 0.2,
    attack: MobAttack::None,
    follow_range: 16.0,
    // APPROX: the spec gives no armor for animals, so 0.
    armor: 0.0,
    // APPROX: the size and the eye height of the cow (R11).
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
    // [L3339][L3368] The animal light, on a mycelium floor.
    spawn_rule: SpawnRule::MyceliumFloor,
    // [L3734] Animals reward 1 to 3 (the spec marks this inferred).
    xp: XpReward::Between(1, 3),
    // [L3617] Mooshroom: Wheat (Spec 8.5.1).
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
    assert_eq!(row.xp, XpReward::None, "R574");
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

  #[test]
  fn r434_breeding_foods_for_wolf_cat_and_horse_match_the_spec() {
    let foods = |kind: MobKind| -> &'static [ItemKind] {
      ROSTER
        .iter()
        .find(|d| d.kind == kind)
        .expect("the roster has the row")
        .breed_foods
    };
    // [L3625] Meat and fish, raw and cooked, and Rabbit Stew.
    let wolf: &[ItemKind] = &[
      ItemKind::Food(FoodKind::Beef),
      ItemKind::Food(FoodKind::CookedBeef),
      ItemKind::Food(FoodKind::Porkchop),
      ItemKind::Food(FoodKind::CookedPorkchop),
      ItemKind::Food(FoodKind::Mutton),
      ItemKind::Food(FoodKind::CookedMutton),
      ItemKind::Food(FoodKind::Chicken),
      ItemKind::Food(FoodKind::CookedChicken),
      ItemKind::Food(FoodKind::Rabbit),
      ItemKind::Food(FoodKind::CookedRabbit),
      ItemKind::Food(FoodKind::Cod),
      ItemKind::Food(FoodKind::CookedCod),
      ItemKind::Food(FoodKind::Salmon),
      ItemKind::Food(FoodKind::CookedSalmon),
      ItemKind::Food(FoodKind::Pufferfish),
      ItemKind::Food(FoodKind::TropicalFish),
      ItemKind::Food(FoodKind::RabbitStew),
    ];
    assert_eq!(foods(MobKind::Wolf), wolf, "17 wolf foods (L3625)");
    // [L3624] Raw cod and raw salmon only.
    let cat: &[ItemKind] = &[
      ItemKind::Food(FoodKind::Cod),
      ItemKind::Food(FoodKind::Salmon),
    ];
    assert_eq!(foods(MobKind::Cat), cat, "raw cod and salmon (L3624)");
    // [L3621] The three golden foods.
    let horse: &[ItemKind] = &[
      ItemKind::Food(FoodKind::GoldenCarrot),
      ItemKind::Food(FoodKind::GoldenApple),
      ItemKind::Food(FoodKind::EnchantedGoldenApple),
    ];
    assert_eq!(foods(MobKind::Horse), horse, "three golden foods (L3621)");
  }

  #[test]
  fn r444_llama_row_matches_the_spec() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Llama)
      .expect("the roster has the llama row");
    assert_eq!(row.name, "llama");
    assert_eq!(row.category, SpawnCategory::Creature);
    assert_eq!(row.movement_speed, 0.175, "about 0.175 (L3484)");
    assert_eq!(row.follow_range, 16.0, "L3484");
    assert_eq!(row.spawn_rule, SpawnRule::Animal, "grass (L3347)");
    assert!(row.tame.is_none(), "a llama is tamed by riding (L3645)");
    assert_eq!(row.loot.len(), 1, "leather only (L3718)");
    assert_eq!(row.loot[0].min, 0);
    assert_eq!(row.loot[0].max, 2);
  }

  #[test]
  fn r444_llama_breeds_on_wheat_and_hay_bale() {
    let foods = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Llama)
      .expect("the roster has the llama row")
      .breed_foods;
    // [L3622] Wheat and Hay Bale, and nothing else.
    assert_eq!(
      foods,
      &[ItemKind::Wheat, ItemKind::Block(BlockKind::HayBale)]
    );
  }

  #[test]
  fn r445_camel_row_matches_the_spec() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Camel)
      .expect("the roster has the camel row");
    assert_eq!(row.name, "camel");
    assert_eq!(row.category, SpawnCategory::Creature);
    assert_eq!(row.max_health, 32.0, "L3486");
    assert_eq!(row.movement_speed, 0.09, "L3486");
    assert_eq!(row.follow_range, 16.0, "L3486");
    assert_eq!(row.attack, MobAttack::None, "L3486");
    assert_eq!(row.spawn_rule, SpawnRule::SandFloor, "any sand (L3357)");
    assert!(row.tame.is_none(), "a camel is ridden, not tamed (L3647)");
    assert!(row.loot.is_empty(), "no standard loot table drop (L3730)");
  }

  #[test]
  fn r445_camel_breeds_on_cactus_only() {
    let foods = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Camel)
      .expect("the roster has the camel row")
      .breed_foods;
    // [L3623] Cactus, and nothing else.
    assert_eq!(foods, &[ItemKind::Block(BlockKind::Cactus)]);
  }

  #[test]
  fn r435_spawn_rules_of_wolf_cat_and_horse() {
    let rule = |kind: MobKind| -> SpawnRule {
      ROSTER
        .iter()
        .find(|d| d.kind == kind)
        .expect("the roster has the row")
        .spawn_rule
    };
    assert_eq!(rule(MobKind::Wolf), SpawnRule::WolfFloor, "L3351 floors");
    assert_eq!(rule(MobKind::Horse), SpawnRule::Animal, "grass (L3347)");
    assert_eq!(rule(MobKind::Cat), SpawnRule::Structure, "L3420");
  }

  #[test]
  fn r440_rabbit_row_matches_the_spec() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Rabbit)
      .expect("the roster has a rabbit row");
    assert_eq!(row.name, "rabbit");
    assert_eq!(row.category, SpawnCategory::Creature);
    assert_eq!(row.max_health, 3.0, "L3481");
    assert_eq!(row.movement_speed, 0.3, "L3481");
    assert_eq!(row.attack, MobAttack::None, "APPROX, see the row");
    assert_eq!(row.follow_range, 16.0, "L3481");
    assert_eq!(row.spawn_rule, SpawnRule::RabbitFloor, "L3352");
    assert!(row.tame.is_none(), "no taming item (L3481 has none)");
    assert!(row.allowed_in_peaceful, "L3317");
    assert_eq!(row.loot.len(), 3, "hide, meat, and foot (L3717)");
  }

  #[test]
  fn r440_the_rabbit_breeds_on_carrot_golden_carrot_and_dandelion() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Rabbit)
      .expect("the roster has a rabbit row");
    assert_eq!(
      row.breed_foods,
      &[
        ItemKind::Food(FoodKind::Carrot),
        ItemKind::Food(FoodKind::GoldenCarrot),
        ItemKind::Block(BlockKind::Flower(SmallFlower::Dandelion)),
      ],
      "L3620"
    );
  }

  #[test]
  fn r440_the_rabbit_drops_its_hide_its_meat_and_a_foot_by_chance() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Rabbit)
      .expect("the roster has a rabbit row");
    let [hide, meat, foot] = row.loot else {
      panic!("the rabbit has three loot entries");
    };
    assert_eq!(hide.item, LootItem::Item(ItemKind::RabbitHide));
    assert_eq!((hide.min, hide.max, hide.chance), (0, 1, 1.0));
    assert_eq!(meat.item, LootItem::Item(ItemKind::Food(FoodKind::Rabbit)));
    assert_eq!((meat.min, meat.max, meat.chance), (1, 1, 1.0));
    assert!(
      meat.cooks_when_burning,
      "a burning rabbit drops cooked meat"
    );
    assert_eq!(foot.item, LootItem::Item(ItemKind::RabbitFoot));
    assert_eq!((foot.min, foot.max), (1, 1));
    assert_eq!(foot.chance, 0.1, "10 percent (L3717)");
    assert!(foot.player_kill_only, "player only (L3717)");
  }

  #[test]
  fn r441_fox_row_matches_the_spec() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Fox)
      .expect("the roster has a fox row");
    assert_eq!(row.name, "fox");
    assert_eq!(row.category, SpawnCategory::Creature);
    assert_eq!(row.max_health, 10.0, "L3492");
    assert_eq!(row.movement_speed, 0.3, "L3492");
    assert_eq!(row.attack, MobAttack::Melee { damage: 2.0 }, "L3492");
    assert_eq!(row.follow_range, 32.0, "L3492");
    assert_eq!(row.spawn_rule, SpawnRule::FoxFloor, "L3356");
    assert!(row.tame.is_none(), "no taming item (8.5.2)");
    assert!(row.allowed_in_peaceful, "L3317");
    assert!(row.loot.is_empty(), "no standard loot table drops (L3730)");
  }

  // R572: L3627 names Glow Berries too, and the item is built, so the list
  // that R441 pinned with Sweet Berries alone holds both.
  #[test]
  fn r441_the_fox_breeds_on_sweet_berries() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Fox)
      .expect("the roster has a fox row");
    assert_eq!(
      row.breed_foods,
      &[
        ItemKind::Food(FoodKind::SweetBerries),
        ItemKind::Food(FoodKind::GlowBerries),
      ],
      "L3627"
    );
  }

  #[test]
  fn r442_armadillo_row_matches_the_spec() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Armadillo)
      .expect("the roster has an armadillo row");
    assert_eq!(row.name, "armadillo");
    assert_eq!(row.category, SpawnCategory::Creature);
    assert_eq!(row.max_health, 12.0, "L3487");
    assert_eq!(row.movement_speed, 0.14, "L3487");
    assert_eq!(row.attack, MobAttack::None, "L3487");
    assert_eq!(row.follow_range, 16.0, "L3487");
    assert_eq!(row.spawn_rule, SpawnRule::ArmadilloFloor, "L3359");
    assert!(row.tame.is_none(), "no taming item (8.5.2)");
    assert!(row.allowed_in_peaceful, "L3317");
    assert!(row.loot.is_empty(), "no standard loot table drops (L3730)");
  }

  #[test]
  fn r442_the_armadillo_breeds_on_spider_eyes() {
    let row = ROSTER
      .iter()
      .find(|d| d.kind == MobKind::Armadillo)
      .expect("the roster has an armadillo row");
    assert_eq!(
      row.breed_foods,
      &[ItemKind::Food(FoodKind::SpiderEye)],
      "L3631"
    );
  }

  /// The roster row of `kind`.
  fn row_of(kind: MobKind) -> &'static MobDef {
    ROSTER
      .iter()
      .find(|d| d.kind == kind)
      .expect("the roster has a row of every kind")
  }

  /// What `row` drops, as (item, fewest, most).
  fn drops(row: &MobDef) -> Vec<(ItemKind, i8, i8)> {
    row
      .loot
      .iter()
      .map(|entry| match entry.item {
        LootItem::Item(kind) => (kind, entry.min, entry.max),
        LootItem::OwnWoolColor => panic!("only a sheep drops its wool"),
      })
      .collect()
  }

  #[test]
  fn r576_the_iron_golem_row_matches_the_spec() {
    let row = row_of(MobKind::IronGolem);
    assert_eq!((row.max_health, row.movement_speed), (100.0, 0.25), "L3509");
    assert_eq!(row.attack, MobAttack::Melee { damage: 15.0 }, "L3509");
    assert_eq!(row.follow_range, 16.0, "L3509");
    assert!(row.category.is_friendly(), "L3307");
    assert!(row.fall_immune, "L1939");
    assert!(row.allowed_in_peaceful, "L3317");
    assert_eq!(row.spawn_rule, SpawnRule::Structure);
    let poppy = ItemKind::Block(BlockKind::Flower(SmallFlower::Poppy));
    let want = [(poppy, 0, 2), (ItemKind::IronIngot, 3, 5)];
    assert_eq!(drops(row), want, "L3710");
  }

  #[test]
  fn r576_the_zombie_villager_row_is_that_of_the_zombie() {
    let row = row_of(MobKind::ZombieVillager);
    let zombie = row_of(MobKind::Zombie);
    let as_zombie = MobDef {
      kind: zombie.kind,
      name: zombie.name,
      display_name: zombie.display_name,
      ..row.clone()
    };
    assert_eq!(&as_zombie, zombie, "L3527, L3530, L3679");
    assert!(row.undead && row.burns_in_daylight, "L208, L4904");
  }

  #[test]
  fn r576_the_witch_row_matches_the_spec() {
    let row = row_of(MobKind::Witch);
    assert_eq!((row.max_health, row.movement_speed), (26.0, 0.25), "L3541");
    assert_eq!(row.follow_range, 16.0, "L3541");
    assert_eq!(row.attack, MobAttack::None, "its potions are a gap");
    assert_eq!(row.category, SpawnCategory::Monster);
    assert!(!row.allowed_in_peaceful && !row.undead, "L3317, L4904");
    let loot = drops(row);
    assert_eq!(loot.len(), 7, "L3700");
    assert!(loot.contains(&(ItemKind::Redstone, 4, 8)), "L3700");
    // Two rolls over seven shares, the stick with two of them.
    let shares: f32 = row.loot[..6].iter().map(|entry| entry.chance).sum();
    assert!((shares - 2.0).abs() < 1e-6, "{shares}");
  }

  #[test]
  fn r596_the_mooshroom_row_is_that_of_the_cow_on_mycelium() {
    // L3478 gives the figures of the cow, L3617 and L3714 name both in
    // one line, and L3368 gives the floor.
    let row = row_of(MobKind::Mooshroom);
    let cow = row_of(MobKind::Cow);
    let as_cow = MobDef {
      kind: cow.kind,
      name: cow.name,
      display_name: cow.display_name,
      spawn_rule: cow.spawn_rule,
      ..row.clone()
    };
    assert_eq!(&as_cow, cow);
    assert_eq!((row.name, row.display_name), ("mooshroom", "Mooshroom"));
    assert_eq!(row.spawn_rule, SpawnRule::MyceliumFloor, "L3368");
    let beef = ItemKind::Food(FoodKind::Beef);
    let want = [(ItemKind::Leather, 0, 2), (beef, 1, 3)];
    assert_eq!(drops(row), want, "L3714");
  }

  /// The wither skeleton row, from the four-creatures spec 8.1 to 8.5.
  fn wither_row() -> &'static MobDef {
    ROSTER
      .iter()
      .find(|d| d.kind == MobKind::WitherSkeleton)
      .expect("the roster has the wither skeleton row")
  }

  #[test]
  fn four_creatures_wither_skeleton_row_matches_the_spec() {
    let row = wither_row();
    assert_eq!(row.name, "wither_skeleton");
    assert_eq!(row.display_name, "Wither Skeleton");
    assert_eq!(row.category, SpawnCategory::Monster);
    assert_eq!(row.max_health, 20.0, "section 8.1");
    assert_eq!(row.movement_speed, 0.25, "section 8.1 at rest");
    assert_eq!(row.attack, MobAttack::Melee { damage: 8.0 }, "section 8.3");
    assert_eq!(row.follow_range, 16.0, "section 8.4");
    assert_eq!((row.width, row.height), (0.7, 2.4), "section 8.1");
    assert_eq!(row.armor, 0.0, "section 8.1");
    assert!(row.undead, "section 3.5");
    assert!(!row.burns_in_daylight, "section 8.4");
    assert!(!row.fall_immune, "no fall rule in the spec");
    assert!(!row.allowed_in_peaceful, "section 3.1");
    assert_eq!(row.xp, XpReward::Fixed(5), "section 3.6");
    assert!(row.tame.is_none(), "no taming item");
    assert!(row.breed_foods.is_empty(), "hostile, so no breeding");
  }

  #[test]
  fn four_creatures_wither_eye_height_is_scaled_from_the_skeleton() {
    // APPROX: 1.75 was the skeleton's eye height, scaled by 2.4 over 1.99.
    let eye = wither_row().eye_height;
    let want = 1.75 * 2.4 / 1.99;
    assert!((eye - want).abs() < 1e-9, "eye height {eye}");
  }

  #[test]
  fn four_creatures_wither_skeleton_drops_coal_and_bone() {
    // Section 8.5: coal 0 or 1, on average 1 time in 3; bone 0 to 2.
    let [coal, bone] = wither_row().loot else {
      panic!("the wither skeleton has coal and bone entries");
    };
    assert_eq!(coal.item, LootItem::Item(ItemKind::Coal));
    assert_eq!((coal.min, coal.max), (1, 1));
    assert!((coal.chance - 1.0 / 3.0).abs() < 1e-6, "one third");
    assert_eq!(bone.item, LootItem::Item(ItemKind::Bone));
    assert_eq!((bone.min, bone.max), (0, 2));
    assert!(!coal.player_kill_only && !bone.player_kill_only, "3.6");
  }
}
