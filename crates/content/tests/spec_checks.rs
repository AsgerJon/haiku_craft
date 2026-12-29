//! Spec checks for the haiku_content catalogs.
//!
//! Each test names its spec section and the spec lines it reads. Only
//! the public registry lookups and public types are used. A row that
//! the registry does not hold fails as missing, so a gap between the
//! spec and the catalog shows up as a failing test.
//!
//! The spec describes the whole game; v1 holds the scope's subset, and
//! a member outside it is absent (no enum member, no row). Such rows are
//! checked as absent, with the decision that excludes them (R75, R76,
//! R79 in section 12 of docs/architecture.md). A SHOULD row keeps its
//! spec values, so it moves to the value checks once its section 3.12
//! member is added.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockDef, BlockKind, BlockLoot, BlockTag,
  Content, CookingStation, DamageScaling, DamageType, FoodDef, FoodEffect,
  FoodKind, ItemDef, ItemKind, MobDef, MobKind, Rarity, RockKind,
  StatusEffect, ToolKind, ToolMaterial,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tolerance for spec numbers written with few decimals.
const EPS: f32 = 1e-4;

/// The ten tree woods (L1644).
const TREE_WOODS: [&str; 10] = [
  "Oak", "Spruce", "Birch", "Jungle", "Acacia", "Cherry", "Dark Oak",
  "Pale Oak", "Mangrove", "Poplar",
];

/// Tree woods and Bamboo; Crimson and Warped are not wooden (L2915).
const FUEL_WOODS: [&str; 11] = [
  "Oak", "Spruce", "Birch", "Jungle", "Acacia", "Cherry", "Dark Oak",
  "Pale Oak", "Mangrove", "Poplar", "Bamboo",
];

/// The thirteen woods with planks, Crimson and Warped included (L1646).
const ALL_WOODS: [&str; 13] = [
  "Oak", "Spruce", "Birch", "Jungle", "Acacia", "Cherry", "Dark Oak",
  "Pale Oak", "Mangrove", "Poplar", "Bamboo", "Crimson", "Warped",
];

/// Bamboo, Crimson, and Warped: the woods outside the tree woods (L1644).
const OTHER_WOODS: [&str; 3] = ["Bamboo", "Crimson", "Warped"];

/// The fungus woods with stems and hyphae (L1644, L1759).
const FUNGUS_WOODS: [&str; 2] = ["Crimson", "Warped"];

/// The sixteen dye colours of wool and carpets (L2921).
const COLOURS: [&str; 16] = [
  "White",
  "Orange",
  "Magenta",
  "Light Blue",
  "Yellow",
  "Lime",
  "Pink",
  "Gray",
  "Light Gray",
  "Cyan",
  "Purple",
  "Blue",
  "Brown",
  "Green",
  "Red",
  "Black",
];

/// Unit durability of Helmet, Chestplate, Leggings, Boots (L2559).
const UNIT_DURABILITY: [u16; 4] = [11, 16, 15, 13];

/// Tool materials: material, durability, mining speed (L2405-L2411).
const TOOL_ROWS: [(ToolMaterial, u16, f32); 7] = [
  (ToolMaterial::Wood, 59, 2.0),
  (ToolMaterial::Stone, 131, 4.0),
  (ToolMaterial::Copper, 190, 5.0),
  (ToolMaterial::Iron, 250, 6.0),
  (ToolMaterial::Diamond, 1561, 8.0),
  (ToolMaterial::Gold, 32, 12.0),
  (ToolMaterial::Netherite, 2031, 9.0),
];

/// Armour rows (L2563-L2570): material, durability multiplier, defense
/// per piece (zero where the piece is absent), total defense, toughness
/// per piece, and knockback resistance per piece.
const ARMOR_ROWS: [(ArmorMaterial, u16, [u8; 4], u8, f32, f32); 8] = [
  (ArmorMaterial::Leather, 5, [1, 3, 2, 1], 7, 0.0, 0.0),
  (ArmorMaterial::Copper, 11, [2, 4, 3, 1], 10, 0.0, 0.0),
  (ArmorMaterial::Chainmail, 15, [2, 5, 4, 1], 12, 0.0, 0.0),
  (ArmorMaterial::Iron, 15, [2, 6, 5, 2], 15, 0.0, 0.0),
  (ArmorMaterial::Golden, 7, [2, 5, 3, 1], 11, 0.0, 0.0),
  (ArmorMaterial::Diamond, 33, [3, 8, 6, 3], 20, 2.0, 0.0),
  (ArmorMaterial::TurtleShell, 25, [2, 0, 0, 0], 2, 0.0, 0.0),
  (ArmorMaterial::Netherite, 37, [3, 8, 6, 3], 20, 3.0, 0.1),
];

/// Food rows of spec 6.8.3: kind, name, nutrition, saturation modifier,
/// saturation restored, and whether the food is always edible.
const FOOD_ROWS: [(FoodKind, &str, u8, f32, f32, bool); 40] = [
  (FoodKind::Apple, "Apple", 4, 0.3, 2.4, false),
  (FoodKind::BakedPotato, "Baked Potato", 5, 0.6, 6.0, false),
  (FoodKind::Beef, "Beef (raw)", 3, 0.3, 1.8, false),
  (FoodKind::CookedBeef, "Cooked Beef", 8, 0.8, 12.8, false),
  (FoodKind::Beetroot, "Beetroot", 1, 0.6, 1.2, false),
  (FoodKind::BeetrootSoup, "Beetroot Soup", 6, 0.6, 7.2, false),
  (FoodKind::Bread, "Bread", 5, 0.6, 6.0, false),
  (FoodKind::Carrot, "Carrot", 3, 0.6, 3.6, false),
  (FoodKind::Chicken, "Chicken (raw)", 2, 0.3, 1.2, false),
  (
    FoodKind::CookedChicken,
    "Cooked Chicken",
    6,
    0.6,
    7.2,
    false,
  ),
  (FoodKind::ChorusFruit, "Chorus Fruit", 4, 0.3, 2.4, true),
  (FoodKind::Cod, "Cod (raw)", 2, 0.1, 0.4, false),
  (FoodKind::CookedCod, "Cooked Cod", 5, 0.6, 6.0, false),
  (FoodKind::Cookie, "Cookie", 2, 0.1, 0.4, false),
  (FoodKind::DriedKelp, "Dried Kelp", 1, 0.3, 0.6, false),
  (
    FoodKind::EnchantedGoldenApple,
    "Enchanted Golden Apple",
    4,
    1.2,
    9.6,
    true,
  ),
  (FoodKind::GoldenApple, "Golden Apple", 4, 1.2, 9.6, true),
  (FoodKind::GoldenCarrot, "Golden Carrot", 6, 1.2, 14.4, false),
  (FoodKind::HoneyBottle, "Honey Bottle", 6, 0.1, 1.2, true),
  (FoodKind::MelonSlice, "Melon Slice", 2, 0.3, 1.2, false),
  (FoodKind::MushroomStew, "Mushroom Stew", 6, 0.6, 7.2, false),
  (FoodKind::Mutton, "Mutton (raw)", 2, 0.3, 1.2, false),
  (FoodKind::CookedMutton, "Cooked Mutton", 6, 0.8, 9.6, false),
  (
    FoodKind::PoisonousPotato,
    "Poisonous Potato",
    2,
    0.3,
    1.2,
    false,
  ),
  (FoodKind::Porkchop, "Porkchop (raw)", 3, 0.3, 1.8, false),
  (
    FoodKind::CookedPorkchop,
    "Cooked Porkchop",
    8,
    0.8,
    12.8,
    false,
  ),
  (FoodKind::Potato, "Potato", 1, 0.3, 0.6, false),
  (FoodKind::Pufferfish, "Pufferfish", 1, 0.1, 0.2, false),
  (FoodKind::PumpkinPie, "Pumpkin Pie", 8, 0.3, 4.8, false),
  (FoodKind::Rabbit, "Rabbit (raw)", 3, 0.3, 1.8, false),
  (FoodKind::CookedRabbit, "Cooked Rabbit", 5, 0.6, 6.0, false),
  (FoodKind::RabbitStew, "Rabbit Stew", 10, 0.6, 12.0, false),
  (FoodKind::RottenFlesh, "Rotten Flesh", 4, 0.1, 0.8, false),
  (FoodKind::Salmon, "Salmon (raw)", 2, 0.1, 0.4, false),
  (FoodKind::CookedSalmon, "Cooked Salmon", 6, 0.8, 9.6, false),
  (FoodKind::SpiderEye, "Spider Eye", 2, 0.8, 3.2, false),
  (
    FoodKind::SuspiciousStew,
    "Suspicious Stew",
    6,
    0.6,
    7.2,
    true,
  ),
  (FoodKind::SweetBerries, "Sweet Berries", 2, 0.1, 0.4, false),
  (FoodKind::GlowBerries, "Glow Berries", 2, 0.1, 0.4, false),
  (FoodKind::TropicalFish, "Tropical Fish", 1, 0.1, 0.2, false),
];

/// Food effects of spec 6.8.4. The amplifier is the level minus one.
/// Foods not listed here have no effect. Suspicious Stew is skipped
/// because its effect is set by the flower used.
const EFFECT_ROWS: &[(FoodKind, &[EffectRow])] = &[
  (
    FoodKind::GoldenApple,
    &[
      (StatusEffect::Regeneration, 1, 100, None),
      (StatusEffect::Absorption, 0, 2400, None),
    ],
  ),
  (
    FoodKind::EnchantedGoldenApple,
    &[
      (StatusEffect::Regeneration, 1, 400, None),
      (StatusEffect::Resistance, 0, 6000, None),
      (StatusEffect::FireResistance, 0, 6000, None),
      (StatusEffect::Absorption, 3, 2400, None),
    ],
  ),
  (
    FoodKind::Pufferfish,
    &[
      (StatusEffect::Poison, 1, 1200, None),
      (StatusEffect::Hunger, 2, 300, None),
      (StatusEffect::Nausea, 0, 300, None),
    ],
  ),
  (
    FoodKind::RottenFlesh,
    &[(StatusEffect::Hunger, 0, 600, Some(0.8))],
  ),
  (
    FoodKind::Chicken,
    &[(StatusEffect::Hunger, 0, 600, Some(0.3))],
  ),
  (
    FoodKind::PoisonousPotato,
    &[(StatusEffect::Poison, 0, 100, Some(0.6))],
  ),
  (
    FoodKind::SpiderEye,
    &[(StatusEffect::Poison, 0, 100, Some(1.0))],
  ),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block row: English name, hardness, and resistance when given.
type BlockRow = (String, f32, Option<f32>);

/// A food effect row: effect, amplifier, ticks, and chance when given.
type EffectRow = (StatusEffect, u8, u32, Option<f32>);

/// How a fuel row names its item.
#[derive(Clone, Debug)]
enum Target {
  /// A registry kind.
  Kind(ItemKind),
  /// An English display name, also matched as a snake_case name.
  Named(String),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether `a` and `b` agree within `EPS`.
fn close(a: f32, b: f32) -> bool {
  (a - b).abs() < EPS
}

/// The snake_case form of an English name, as registry names use.
fn snake(name: &str) -> String {
  name.to_lowercase().replace(' ', "_")
}

/// A block row with hardness and resistance.
fn row(name: &str, hardness: f32, resistance: f32) -> BlockRow {
  (name.to_string(), hardness, Some(resistance))
}

/// A block row that gives only a hardness.
fn hard(name: &str, hardness: f32) -> BlockRow {
  (name.to_string(), hardness, None)
}

/// One block row per wood, named by `name`.
fn per_wood(
  woods: &[&str],
  name: impl Fn(&str) -> String,
  hardness: f32,
  resistance: f32,
) -> Vec<BlockRow> {
  woods
    .iter()
    .map(|&w| row(&name(w), hardness, resistance))
    .collect()
}

/// The block whose display or snake_case name is `name`, if any.
fn block_named(name: &str) -> Option<&'static BlockDef> {
  let key = snake(name);
  Content::get()
    .blocks
    .defs()
    .iter()
    .find(|d| d.display_name == name || d.name == key.as_str())
}

/// The item a target names, if the registry holds it.
fn item_of(target: &Target) -> Option<&'static ItemDef> {
  let items = &Content::get().items;
  match target {
    Target::Kind(kind) => items.try_id(*kind).map(|id| items.def(id)),
    Target::Named(name) => {
      let key = snake(name);
      items
        .all()
        .iter()
        .find(|d| d.display_name == name.as_str() || d.name == key.as_str())
    }
  }
}

/// The mob whose display or snake_case name is `name`, if any.
fn mob_named(name: &str) -> Option<&'static MobDef> {
  let key = snake(name);
  let content = Content::get();
  MobKind::ALL
    .into_iter()
    .map(|kind| content.mob(kind))
    .find(|d| d.display_name == name || d.name == key.as_str())
}

/// The food of `kind`, if the registry holds it.
fn food_of(kind: FoodKind) -> Option<&'static FoodDef> {
  item_of(&Target::Kind(ItemKind::Food(kind)))?.food.as_ref()
}

/// The problems with a food's effects against the spec rows.
fn effect_problems(
  actual: &[FoodEffect],
  want: &[EffectRow],
) -> Vec<String> {
  let mut out: Vec<String> = Vec::new();
  if actual.len() != want.len() {
    out.push(format!("effects want {} got {}", want.len(), actual.len()));
  }
  for &(effect, amp, ticks, chance) in want {
    let found = actual.iter().any(|a| {
      let chance_ok = match chance {
        Some(c) => close(a.chance, c),
        None => true,
      };
      a.effect == effect
        && a.amplifier == amp
        && a.ticks == ticks
        && chance_ok
    });
    if !found {
      out.push(format!("missing {effect:?} amp {amp} for {ticks}"));
    }
  }
  out
}

/// Problems with block rows: each row must exist with the given
/// hardness and resistance; a row without a resistance checks hardness
/// only.
fn block_problems(rows: &[BlockRow]) -> Vec<String> {
  let mut bad: Vec<String> = Vec::new();
  for (name, hardness, resistance) in rows {
    let Some(def) = block_named(name) else {
      bad.push(format!("{name} missing"));
      continue;
    };
    let hard_ok = close(def.hardness, *hardness);
    let res_ok = match resistance {
      Some(r) => close(def.resistance, *r),
      None => true,
    };
    if !hard_ok || !res_ok {
      let want = match resistance {
        Some(r) => format!("{hardness}/{r}"),
        None => format!("{hardness}/any"),
      };
      bad.push(format!(
        "{name} want {want} got {}/{}",
        def.hardness, def.resistance
      ));
    }
  }
  bad
}

/// Checks block rows; see `block_problems`.
fn check_blocks(line: &str, rows: &[BlockRow]) {
  let bad = block_problems(rows);
  assert!(bad.is_empty(), "{line}: {}", bad.join("; "));
}

/// Checks that the registry holds no block for these rows, which lie
/// outside v1. The values stay for a SHOULD row's later value check.
fn check_absent_blocks(line: &str, rows: &[BlockRow]) {
  let held: Vec<&str> = rows
    .iter()
    .map(|(name, _, _)| name.as_str())
    .filter(|name| block_named(name).is_some())
    .collect();
  assert!(
    held.is_empty(),
    "{line}: outside v1 but present: {}",
    held.join("; ")
  );
}

/// Problems with the blocks that pass `pred`: the count and each value.
fn family_problems(
  count: usize,
  pred: impl Fn(&str) -> bool,
  hardness: f32,
  resistance: f32,
) -> Vec<String> {
  let found: Vec<&BlockDef> = Content::get()
    .blocks
    .defs()
    .iter()
    .filter(|d| pred(d.display_name))
    .collect();
  let mut bad: Vec<String> = Vec::new();
  if found.len() != count {
    bad.push(format!("count want {count} got {}", found.len()));
  }
  for def in found {
    if !close(def.hardness, hardness) || !close(def.resistance, resistance) {
      bad.push(format!(
        "{} want {hardness}/{resistance} got {}/{}",
        def.display_name, def.hardness, def.resistance
      ));
    }
  }
  bad
}

/// A target that names its item by registry kind.
fn by_kind(kind: ItemKind) -> Target {
  Target::Kind(kind)
}

/// A target that names its item by English name.
fn by_name(name: &str) -> Target {
  Target::Named(name.to_string())
}

/// Fuel rows, one per wood, named by `name`.
fn fuel(
  woods: &[&str],
  name: impl Fn(&str) -> String,
  ticks: u32,
) -> Vec<(Target, u32)> {
  woods.iter().map(|&w| (by_name(&name(w)), ticks)).collect()
}

/// The label of a target in failure messages.
fn label(target: &Target) -> String {
  match target {
    Target::Kind(kind) => format!("{kind:?}"),
    Target::Named(name) => name.clone(),
  }
}

/// Checks fuel burn times. Each target must exist with `ticks`.
fn check_fuel(line: &str, rows: &[(Target, u32)]) {
  let mut bad: Vec<String> = Vec::new();
  for (target, ticks) in rows {
    match item_of(target) {
      None => bad.push(format!("{} missing", label(target))),
      Some(def) => {
        if def.fuel_ticks != *ticks {
          bad.push(format!(
            "{} want {ticks} got {}",
            label(target),
            def.fuel_ticks
          ));
        }
      }
    }
  }
  assert!(bad.is_empty(), "{line}: {}", bad.join("; "));
}

/// Checks that the registry holds no item for these fuel rows, which lie
/// outside v1; see `check_absent_blocks`.
fn check_absent_fuel(line: &str, rows: &[(Target, u32)]) {
  let held: Vec<String> = rows
    .iter()
    .filter(|(target, _)| item_of(target).is_some())
    .map(|(target, _)| label(target))
    .collect();
  assert!(
    held.is_empty(),
    "{line}: outside v1 but present: {}",
    held.join("; ")
  );
}

/// Checks mob health. Roster names the registry lacks count as missing.
fn check_mobs(line: &str, rows: &[(&str, f32)]) {
  let mut missing: Vec<&str> = Vec::new();
  let mut wrong: Vec<String> = Vec::new();
  for &(name, health) in rows {
    match mob_named(name) {
      None => missing.push(name),
      Some(def) => {
        if !close(def.max_health, health) {
          wrong.push(format!("{name} want {health} got {}", def.max_health));
        }
      }
    }
  }
  assert!(
    missing.is_empty() && wrong.is_empty(),
    "{line}: {} of {} missing ({}); wrong health: {}",
    missing.len(),
    rows.len(),
    missing.join(", "),
    wrong.join(", ")
  );
}

/// Checks that the roster holds none of these creatures, which lie
/// outside v1; see `check_absent_blocks`.
fn check_absent_mobs(line: &str, rows: &[(&str, f32)]) {
  let held: Vec<&str> = rows
    .iter()
    .map(|&(name, _)| name)
    .filter(|name| mob_named(name).is_some())
    .collect();
  assert!(
    held.is_empty(),
    "{line}: outside v1 but present: {}",
    held.join(", ")
  );
}

/// Checks one boolean property of damage types.
fn check_flags(
  line: &str,
  flag: fn(DamageType) -> bool,
  want: &[(DamageType, bool)],
) {
  let mut bad: Vec<String> = Vec::new();
  for &(kind, expected) in want {
    let got = flag(kind);
    if got != expected {
      bad.push(format!("{kind:?} want {expected} got {got}"));
    }
  }
  assert!(bad.is_empty(), "{line}: {}", bad.join("; "));
}

/// Expectations that are `true` for the listed types and `false` for
/// every other damage type.
fn exact(listed: &[DamageType]) -> Vec<(DamageType, bool)> {
  DamageType::ALL
    .iter()
    .map(|&kind| (kind, listed.contains(&kind)))
    .collect()
}

/// Checks the fixed per-hit amount of damage types.
fn check_fixed(line: &str, want: &[(DamageType, f32)]) {
  let mut bad: Vec<String> = Vec::new();
  for &(kind, amount) in want {
    match kind.fixed_amount() {
      Some(got) if close(got, amount) => {}
      got => bad.push(format!("{kind:?} want {amount} got {got:?}")),
    }
  }
  assert!(bad.is_empty(), "{line}: {}", bad.join("; "));
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// Section 4.4.1, stone and rock (L1570-L1594). v1 holds the overworld
// rows and the Nether, End, mineral, resin, coral, and Nylium rows.
// Absent: the infested rows (R29, R75), Heavy Core, Budding Amethyst,
// Amethyst Cluster (R75). Potent Sulfur, Sulfur Spike, and Pointed
// Dripstone were absent until R250, which builds them.

#[test]
fn spec_4_4_1_stone_plain_family() {
  check_blocks(
    "L1575",
    &[
      row("Stone", 1.5, 6.0),
      row("Granite", 1.5, 6.0),
      row("Polished Granite", 1.5, 6.0),
      row("Diorite", 1.5, 6.0),
      row("Polished Diorite", 1.5, 6.0),
      row("Andesite", 1.5, 6.0),
      row("Polished Andesite", 1.5, 6.0),
      row("Stone Bricks", 1.5, 6.0),
      row("Mossy Stone Bricks", 1.5, 6.0),
      row("Cracked Stone Bricks", 1.5, 6.0),
      row("Chiseled Stone Bricks", 1.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_cobblestone_and_smooth() {
  check_blocks(
    "L1576",
    &[
      row("Cobblestone", 2.0, 6.0),
      row("Mossy Cobblestone", 2.0, 6.0),
      row("Smooth Stone", 2.0, 6.0),
      row("Smooth Sandstone", 2.0, 6.0),
      row("Smooth Red Sandstone", 2.0, 6.0),
    ],
  );
  check_blocks("L1576 (R219)", &[row("Smooth Quartz Block", 2.0, 6.0)]);
}

#[test]
fn spec_4_4_1_infested_blocks() {
  check_blocks(
    "L1577 (R220)",
    &[
      row("Infested Stone", 0.75, 0.75),
      row("Infested Cobblestone", 1.0, 0.75),
      row("Infested Stone Bricks", 0.75, 0.75),
      row("Infested Mossy Stone Bricks", 0.75, 0.75),
      row("Infested Cracked Stone Bricks", 0.75, 0.75),
      row("Infested Chiseled Stone Bricks", 0.75, 0.75),
      row("Infested Deepslate", 1.5, 0.75),
    ],
  );
}

#[test]
fn spec_4_4_1_deepslate() {
  check_blocks("L1578", &[row("Deepslate", 3.0, 6.0)]);
}

#[test]
fn spec_4_4_1_deepslate_variants() {
  check_blocks(
    "L1578",
    &[
      row("Cobbled Deepslate", 3.5, 6.0),
      row("Polished Deepslate", 3.5, 6.0),
      row("Deepslate Tiles", 3.5, 6.0),
      row("Deepslate Bricks", 3.5, 6.0),
      row("Chiseled Deepslate", 3.5, 6.0),
      row("Cracked Deepslate Bricks", 3.5, 6.0),
      row("Cracked Deepslate Tiles", 3.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_reinforced_deepslate() {
  // Reinforced Deepslate is in v1 (R206): 55 / 1200 (L1579; the block
  // breaking spec, section 10, R517).
  check_blocks("L1579", &[row("Reinforced Deepslate", 55.0, 1200.0)]);
}

#[test]
fn spec_4_4_1_tuff_calcite_dripstone() {
  check_blocks(
    "L1580",
    &[
      row("Tuff", 1.5, 6.0),
      row("Polished Tuff", 1.5, 6.0),
      row("Chiseled Tuff", 1.5, 6.0),
      row("Tuff Bricks", 1.5, 6.0),
      row("Chiseled Tuff Bricks", 1.5, 6.0),
      row("Calcite", 0.75, 0.75),
      row("Dripstone Block", 1.5, 1.0),
    ],
  );
}

#[test]
fn spec_4_4_1_blackstone_family() {
  // L1581: Polished Blackstone is hardness 2 (L1581), but its bricks and
  // chiseled form are 1.5. The Fortune levels of the gilded block are
  // checked in r675_block_drops.rs. Not built and not checked: the
  // worldgen cracking (L1127) that makes the cracked bricks.
  check_blocks(
    "L1581",
    &[
      row("Blackstone", 1.5, 6.0),
      row("Polished Blackstone", 2.0, 6.0),
      row("Polished Blackstone Bricks", 1.5, 6.0),
      row("Cracked Polished Blackstone Bricks", 1.5, 6.0),
      row("Chiseled Polished Blackstone", 1.5, 6.0),
      row("Gilded Blackstone", 1.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_gilded_blackstone_drop() {
  // L1581: 2 to 5 Gold Nuggets with a 10 percent base chance. Fortune and
  // Silk Touch are checked in r675_block_drops.rs.
  let def = block_named("Gilded Blackstone").expect("Gilded Blackstone");
  let ok = match def.loot {
    BlockLoot::ItemChance { item, min, max, chance } => {
      item == ItemKind::GoldNugget
        && min == 2
        && max == 5
        && close(chance, 0.1)
    }
    _ => false,
  };
  assert!(ok, "L1581: Gilded Blackstone loot is {:?}", def.loot);
}

#[test]
fn spec_4_4_1_basalt_terracotta_nether() {
  // L1582: Basalt and its polished and smooth forms are 1.25 / 4.2, and
  // Netherrack is 0.4 / 0.4. Not checked here: the infiniburn of
  // Netherrack (L90, L2023). Smelting Basalt to Smooth Basalt (L2935) is
  // checked in the items spec checks.
  check_blocks(
    "L1582",
    &[
      row("Terracotta", 1.25, 4.2),
      row("Basalt", 1.25, 4.2),
      row("Polished Basalt", 1.25, 4.2),
      row("Smooth Basalt", 1.25, 4.2),
      row("Netherrack", 0.4, 0.4),
    ],
  );
  // Nylium: hardness 0.4 (L1582); the resistance 0.4 is APPROX.
  check_blocks(
    "L1582",
    &[
      row("Crimson Nylium", 0.4, 0.4),
      row("Warped Nylium", 0.4, 0.4),
    ],
  );
}

#[test]
fn spec_4_4_1_nylium_drop() {
  // L1582: Nylium drops Netherrack. The count of one is APPROX, since
  // L1582 states no count. Silk Touch, which gives the Nylium, is checked
  // in r675_block_drops.rs. Spread onto Netherrack (a random tick) is not
  // built.
  let netherrack = ItemKind::Block(BlockKind::Rock(RockKind::Netherrack));
  for name in ["Crimson Nylium", "Warped Nylium"] {
    let def = block_named(name).expect(name);
    let ok = matches!(
      def.loot,
      BlockLoot::Item { item, min: 1, max: 1 } if item == netherrack
    );
    assert!(ok, "L1582 (count APPROX): {name} loot is {:?}", def.loot);
  }
}

#[test]
fn spec_4_4_1_end_stone_purpur_magma() {
  // L1583: End Stone and its bricks are 3 / 9; Purpur is 1.5 / 6.
  check_blocks(
    "L1583",
    &[
      row("Magma Block", 0.5, 0.5),
      row("End Stone", 3.0, 9.0),
      row("End Stone Bricks", 3.0, 9.0),
      row("Purpur Block", 1.5, 6.0),
      row("Purpur Pillar", 1.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_sandstone_and_quartz() {
  check_blocks(
    "L1584",
    &[
      row("Sandstone", 0.8, 0.8),
      row("Chiseled Sandstone", 0.8, 0.8),
      row("Cut Sandstone", 0.8, 0.8),
      row("Red Sandstone", 0.8, 0.8),
      row("Chiseled Red Sandstone", 0.8, 0.8),
      row("Cut Red Sandstone", 0.8, 0.8),
    ],
  );
  // Quartz Block, its chiseled and pillar forms, and Quartz Bricks are
  // 0.8 / 0.8 (L1584).
  check_blocks(
    "L1584",
    &[
      row("Quartz Block", 0.8, 0.8),
      row("Chiseled Quartz Block", 0.8, 0.8),
      row("Quartz Pillar", 0.8, 0.8),
      row("Quartz Bricks", 0.8, 0.8),
    ],
  );
}

#[test]
fn spec_4_4_1_prismarine_and_bricks() {
  // L1585: the bricks, prismarine, Nether brick, and resin brick blocks.
  // Their recipes are not checked in this test; the smelting of Nether
  // Bricks (L2935) is checked in the items spec checks.
  check_blocks(
    "L1585",
    &[
      row("Bricks", 2.0, 6.0),
      row("Mud Bricks", 1.5, 3.0),
      row("Prismarine", 1.5, 6.0),
      row("Prismarine Bricks", 1.5, 6.0),
      row("Dark Prismarine", 1.5, 6.0),
      row("Nether Bricks", 2.0, 6.0),
      row("Red Nether Bricks", 2.0, 6.0),
      row("Chiseled Nether Bricks", 2.0, 6.0),
      row("Cracked Nether Bricks", 2.0, 6.0),
      row("Resin Bricks", 1.5, 6.0),
      row("Chiseled Resin Bricks", 1.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_bone_obsidian_dead_coral() {
  // L1586: Crying Obsidian is 50 / 1200 and the dead coral blocks 1.5 / 6.
  // Not checked here: the Crying Obsidian light (L1730). Piston
  // immovability (L2265) is built (R309) and tested in haiku_world.
  check_blocks(
    "L1586",
    &[
      row("Obsidian", 50.0, 1200.0),
      row("Crying Obsidian", 50.0, 1200.0),
      row("Bone Block", 2.0, 2.0),
      row("Dead Tube Coral Block", 1.5, 6.0),
      row("Dead Brain Coral Block", 1.5, 6.0),
      row("Dead Bubble Coral Block", 1.5, 6.0),
      row("Dead Fire Coral Block", 1.5, 6.0),
      row("Dead Horn Coral Block", 1.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_live_coral() {
  // L1753: the five live coral blocks are 1.5 / 6 and need a pickaxe.
  // Dying without adjacent water after a delay is R376
  // (crates/world/src/coral.rs).
  let live = [
    "Tube Coral Block",
    "Brain Coral Block",
    "Bubble Coral Block",
    "Fire Coral Block",
    "Horn Coral Block",
  ];
  let rows: Vec<BlockRow> =
    live.iter().map(|name| row(name, 1.5, 6.0)).collect();
  check_blocks("L1753", &rows);
  // Without silk touch, a live coral block drops its dead form (L1593).
  for name in live {
    let def = block_named(name).expect(name);
    let pickaxe = matches!(def.mineable, Some(ToolKind::Pickaxe));
    assert!(pickaxe, "L1753: {name} is not mined with a pickaxe");
    let dead = format!("Dead {name}");
    let dead_def = block_named(&dead).expect(&dead);
    let drops_dead = matches!(
      def.loot,
      BlockLoot::Item { item: ItemKind::Block(kind), .. }
        if kind == dead_def.kind
    );
    assert!(drops_dead, "L1593: {name} loot is {:?}", def.loot);
  }
}

#[test]
fn spec_4_4_14_coral_plants_fans_and_wall_fans() {
  // R376: the coral plants, fans, and wall fans are v1 now (L1753), so
  // they are a present check, live and dead. Hardness 0 for both forms
  // (L1753: "live: 0 hardness; dead: 0"). The names are APPROX (L1753
  // names only the five types).
  let mut rows = Vec::new();
  for c in ["Tube", "Brain", "Bubble", "Fire", "Horn"] {
    for form in ["Coral", "Coral Fan", "Coral Wall Fan"] {
      rows.push(row(&format!("{c} {form}"), 0.0, 0.0));
      rows.push(row(&format!("Dead {c} {form}"), 0.0, 0.0));
    }
  }
  check_blocks("L1753 (R376)", &rows);
}

#[test]
fn spec_4_4_1_sulfur_cinnabar_and_spike() {
  // L1587: the mineral blocks, their bricks, and the chiseled forms are
  // 1.5 / 6. Potent Sulfur (1.5 / 6) and Sulfur Spike (1.5 / 3) were absent
  // (R75) until R250 built them, so they are checked as present here.
  check_blocks(
    "L1587",
    &[
      row("Sulfur", 1.5, 6.0),
      row("Polished Sulfur", 1.5, 6.0),
      row("Sulfur Bricks", 1.5, 6.0),
      row("Chiseled Sulfur", 1.5, 6.0),
      row("Cinnabar", 1.5, 6.0),
      row("Polished Cinnabar", 1.5, 6.0),
      row("Cinnabar Bricks", 1.5, 6.0),
      row("Chiseled Cinnabar", 1.5, 6.0),
      row("Potent Sulfur", 1.5, 6.0),
      row("Sulfur Spike", 1.5, 3.0),
    ],
  );
  // The slab, stair, and wall forms: 2 x 3 x 3 = 18 (L1599 to L1601).
  // The six slabs copy their base: APPROX, as L1599 lists only overrides.
  let bad = family_problems(
    18,
    |n| {
      let mineral = n.contains("Sulfur") || n.contains("Cinnabar");
      let shape = n.ends_with(" Slab")
        || n.ends_with(" Stairs")
        || n.ends_with(" Wall");
      mineral && shape
    },
    1.5,
    6.0,
  );
  assert!(bad.is_empty(), "L1587, L1601: {}", bad.join("; "));
}

#[test]
fn spec_4_4_1_resin_block() {
  // L1588: Resin Block is 0 / 0 and needs no tool. Resin Clump, a separate
  // placed growth, is not built and not checked.
  check_blocks("L1588", &[row("Resin Block", 0.0, 0.0)]);
}

#[test]
fn spec_4_4_1_pointed_dripstone() {
  // Absent until R250 built it (it was R79), so it is checked as present.
  check_blocks("L1589 (R250)", &[row("Pointed Dripstone", 1.5, 3.0)]);
}

#[test]
fn spec_4_4_1_amethyst() {
  // The Amethyst Block is in v1 (R205), and Budding Amethyst since R220.
  // The clusters and buds stay absent: their crystal model is not built.
  check_blocks("L1590", &[row("Amethyst Block", 1.5, 1.5)]);
  check_blocks("L1590 (R220)", &[row("Budding Amethyst", 1.5, 1.5)]);
  check_blocks("L1590 (R224)", &[row("Amethyst Cluster", 1.5, 1.5)]);
}

#[test]
fn spec_4_4_1_heavy_core() {
  check_blocks("L1591 (R220)", &[row("Heavy Core", 10.0, 1200.0)]);
}

// Section 4.4.5, wood families (L1642-L1671). v1 holds the thirteen
// woods, each from log to fence gate (L1650). Bamboo has no Wood or
// Stripped Wood (inferred from L1644). Absent: shelves (R79). The wooden
// doors and the Iron Door are in v1 now (R372), and so are the wooden
// trapdoors and the Iron Trapdoor (R373). The wooden buttons are in v1
// now (R301), and so are the wooden pressure plates (R302). The signs
// and hanging signs are in v1 now (R374). The Shelf Mushroom is in v1
// now (R226), see the 4.4 checks.

#[test]
fn spec_4_4_5_logs_and_bamboo_block() {
  // Stripped logs are log forms; the logs tag covers them (L1796).
  let rows = [
    per_wood(&TREE_WOODS, |w| format!("{w} Log"), 2.0, 2.0),
    per_wood(&TREE_WOODS, |w| format!("Stripped {w} Log"), 2.0, 2.0),
  ]
  .concat();
  check_blocks("L1649", &rows);
  // Block of Bamboo is 2 / 2 (L1649). Its stripped form is 2 / 2 APPROX,
  // inferred from L1649, since stripped logs are not named there.
  check_blocks(
    "L1649",
    &[
      row("Block of Bamboo", 2.0, 2.0),
      row("Stripped Bamboo Block", 2.0, 2.0),
    ],
  );
}

#[test]
fn spec_4_4_5_wood_stripped_wood_hyphae() {
  let rows = [
    per_wood(&TREE_WOODS, |w| format!("{w} Wood"), 2.0, 2.0),
    per_wood(&TREE_WOODS, |w| format!("Stripped {w} Wood"), 2.0, 2.0),
  ]
  .concat();
  check_blocks("L1649", &rows);
}

#[test]
fn spec_4_4_5_fungus_stems_and_hyphae() {
  // Crimson and Warped stems and hyphae are 2 / 2 and not flammable
  // (L1759). Their stripped forms are 2 / 2 APPROX, inferred from L1759,
  // since stripped stems and hyphae are not named there.
  let rows = [
    per_wood(&FUNGUS_WOODS, |w| format!("{w} Stem"), 2.0, 2.0),
    per_wood(&FUNGUS_WOODS, |w| format!("{w} Hyphae"), 2.0, 2.0),
    per_wood(&FUNGUS_WOODS, |w| format!("Stripped {w} Stem"), 2.0, 2.0),
    per_wood(&FUNGUS_WOODS, |w| format!("Stripped {w} Hyphae"), 2.0, 2.0),
  ]
  .concat();
  check_blocks("L1759", &rows);
}

#[test]
fn spec_4_4_5_mangrove_roots() {
  check_blocks(
    "L1649",
    &[
      row("Mangrove Roots", 0.7, 0.7),
      row("Muddy Mangrove Roots", 0.7, 0.7),
    ],
  );
}

#[test]
fn spec_4_4_5_planks_and_bamboo_mosaic() {
  // Planks of all thirteen woods (L1650), then the Bamboo Mosaic.
  check_blocks(
    "L1650",
    &per_wood(&ALL_WOODS, |w| format!("{w} Planks"), 2.0, 3.0),
  );
  check_blocks("L1650", &[row("Bamboo Mosaic", 2.0, 3.0)]);
}

#[test]
fn spec_4_4_5_slabs_stairs_fences_gates() {
  let forms = |woods: &[&str]| -> Vec<BlockRow> {
    [
      per_wood(woods, |w| format!("{w} Slab"), 2.0, 3.0),
      per_wood(woods, |w| format!("{w} Stairs"), 2.0, 3.0),
      per_wood(woods, |w| format!("{w} Fence"), 2.0, 3.0),
      per_wood(woods, |w| format!("{w} Fence Gate"), 2.0, 3.0),
    ]
    .concat()
  };
  check_blocks("L1650", &forms(&TREE_WOODS));
  // The mosaic stairs and slab names are APPROX, inferred from the
  // "slabs, stairs" of L1650. Their 2 / 3 is stated there.
  let rows = [
    forms(&OTHER_WOODS),
    vec![
      row("Bamboo Mosaic Slab", 2.0, 3.0),
      row("Bamboo Mosaic Stairs", 2.0, 3.0),
    ],
  ]
  .concat();
  check_blocks("L1650", &rows);
}

#[test]
fn spec_4_4_5_doors_and_trapdoors() {
  // R372: the wooden doors are v1 now, so they moved from the absent list
  // to this present check (L1650, L1655). Their halves are states of one
  // kind (L1525).
  let doors = per_wood(&ALL_WOODS, |w| format!("{w} Door"), 3.0, 3.0);
  check_blocks("L1650, L1655 (R372)", &doors);
  // R372: the Iron Door is v1 now (L1716, L1655): 5 and 5, any tool drops.
  check_blocks("L1716 (R372)", &[row("Iron Door", 5.0, 5.0)]);
  // R373: the wooden trapdoors are v1 now, so they moved from the absent
  // list to this present check (L1650, L1657). Their halves are states.
  let trapdoors =
    per_wood(&ALL_WOODS, |w| format!("{w} Trapdoor"), 3.0, 3.0);
  check_blocks("L1650, L1657 (R373)", &trapdoors);
  // R373: the Iron Trapdoor is v1 now (L1716, L2432): 5 and 5, a pickaxe.
  check_blocks("L1716 (R373)", &[row("Iron Trapdoor", 5.0, 5.0)]);
}

#[test]
fn spec_4_4_10_copper_doors_and_trapdoors_r420() {
  // R420: the unwaxed copper doors and trapdoors are v1 now, one per stage,
  // 3 and 6 (L1718). A door needs a stone tier, and a trapdoor a pickaxe on
  // the stone tier (L1718, L1457). The stage names after the first are
  // APPROX.
  // CSV (textures/minecraft_mining_data.csv): door min_tier stone.
  // The waxed forms are checked by the R423 test below.
  let mut doors = vec![row("Copper Door", 3.0, 6.0)];
  let mut trapdoors = vec![row("Copper Trapdoor", 3.0, 6.0)];
  for stage in ["Exposed", "Weathered", "Oxidized"] {
    doors.push(row(&format!("{stage} Copper Door"), 3.0, 6.0));
    trapdoors.push(row(&format!("{stage} Copper Trapdoor"), 3.0, 6.0));
  }
  check_blocks("L1718, L1655 (R420)", &doors);
  check_blocks("L1718, L1657 (R420)", &trapdoors);
}

#[test]
fn spec_4_4_10_waxed_copper_doors_and_trapdoors_r423() {
  // R423: the waxed copper doors and trapdoors are v1 now, one per stage
  // (L2849), 3 and 6 as the unwaxed forms (L1718; APPROX for the waxed
  // forms, which the spec gives no values for). The spec's 22 doors and 22
  // trapdoors (L1788) count the 8 copper ones of each family, so the family
  // counts are checked too.
  let mut doors = vec![row("Waxed Copper Door", 3.0, 6.0)];
  let mut trapdoors = vec![row("Waxed Copper Trapdoor", 3.0, 6.0)];
  for stage in ["Exposed", "Weathered", "Oxidized"] {
    doors.push(row(&format!("Waxed {stage} Copper Door"), 3.0, 6.0));
    trapdoors.push(row(&format!("Waxed {stage} Copper Trapdoor"), 3.0, 6.0));
  }
  check_blocks("L2849, L1655 (R423)", &doors);
  check_blocks("L2849, L1657 (R423)", &trapdoors);
  let all = BlockKind::all();
  let door_count = all.iter().filter(|k| k.is_door()).count();
  let trap_count = all.iter().filter(|k| k.is_trapdoor()).count();
  assert_eq!(door_count, 22, "L1788: 13 wooden, 8 copper, Iron");
  assert_eq!(trap_count, 22, "L1788: 13 wooden, 8 copper, Iron");
}

#[test]
fn spec_4_4_5_pressure_plates_and_buttons() {
  // R302: the wooden pressure plates are v1 now, so they moved from the
  // absent list to this present check (L1650, L1665).
  let plates = per_wood(
    &ALL_WOODS,
    |w| format!("{w} Pressure Plate"),
    0.5,
    0.5,
  );
  check_blocks("L1650, L1665 (R302)", &plates);
  // R302: the stone, polished blackstone, and weighted plates are v1 now
  // (L1665, L2137 to L2140). Hardness 0.5 is stated (L1665); resistance
  // 0.5 is APPROX, as the spec gives hardness only.
  let others = [
    row("Stone Pressure Plate", 0.5, 0.5),
    row("Polished Blackstone Pressure Plate", 0.5, 0.5),
    row("Light Weighted Pressure Plate", 0.5, 0.5),
    row("Heavy Weighted Pressure Plate", 0.5, 0.5),
  ];
  check_blocks("L1665, L2137 to L2140 (R302)", &others);
  // R301: the wooden buttons are v1 now, so they moved from the absent
  // list to this present check (L1650, L1663).
  let buttons = per_wood(&ALL_WOODS, |w| format!("{w} Button"), 0.5, 0.5);
  check_blocks("L1650, L1663 (R301)", &buttons);
}

#[test]
fn spec_4_4_5_signs_and_hanging_signs() {
  // R374: the signs and hanging signs are v1 now, so they moved from the
  // absent list to this present check (L1650, L1667). Hardness and
  // resistance 1 and 1 (L1667). Their text is a gap (R374).
  let rows = [
    per_wood(&ALL_WOODS, |w| format!("{w} Sign"), 1.0, 1.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Wall Sign"), 1.0, 1.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Hanging Sign"), 1.0, 1.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Wall Hanging Sign"), 1.0, 1.0),
  ]
  .concat();
  check_blocks("L1650, L1667 (R374)", &rows);
}

#[test]
fn spec_6_10_1_banners() {
  // R375: the banners are v1 now, so they are a present check (L1710,
  // L2737). Hardness and resistance 1 and 1 (L1710). Their pattern layers
  // are a gap (R375), so the check names the blocks only.
  let rows: Vec<BlockRow> = COLOURS
    .iter()
    .flat_map(|c| {
      [
        row(&format!("{c} Banner"), 1.0, 1.0),
        row(&format!("{c} Wall Banner"), 1.0, 1.0),
      ]
    })
    .collect();
  check_blocks("L1710, L2737 (R375)", &rows);
}

#[test]
fn spec_4_4_5_shelves() {
  let rows = per_wood(&ALL_WOODS, |w| format!("{w} Shelf"), 2.0, 3.0);
  check_absent_blocks("L1650, L1669 (R76, R79)", &rows);
}

#[test]
fn spec_4_4_5_wood_tag_counts() {
  // The logs tag holds 48 members and planks 13 (L1788). Four log forms
  // each for the ten tree woods and for Crimson and Warped give 48, so
  // Bamboo's two log forms are left out (APPROX: with them the count
  // would be 50). The logs that burn (40) are the tree-wood forms.
  let want_logs = 4 * (TREE_WOODS.len() + FUNGUS_WOODS.len());
  let want_planks = ALL_WOODS.len();
  let tags = &Content::get().tags;
  let logs = tags.blocks(BlockTag::Logs).len();
  let planks = tags.blocks(BlockTag::Planks).len();
  let mut bad: Vec<String> = Vec::new();
  if logs != want_logs {
    bad.push(format!("logs tag want {want_logs} got {logs}"));
  }
  if planks != want_planks {
    bad.push(format!("planks tag want {want_planks} got {planks}"));
  }
  assert!(bad.is_empty(), "L1646, L1788: {}", bad.join("; "));
}

#[test]
fn spec_4_4_5_fence_tag_count() {
  // The spec's 14 are 13 wooden fences and the Nether Brick Fence (L1661);
  // v1 holds the 13 wooden fences.
  let fences = Content::get().tags.blocks(BlockTag::Fences).len();
  assert_eq!(fences, ALL_WOODS.len(), "L1661: wooden fences");
}

// Section 6.2.1, tool materials (L2398-L2418).

#[test]
fn spec_6_2_1_material_count() {
  assert_eq!(ToolMaterial::ALL.len(), 7, "L2401: seven materials");
}

#[test]
fn spec_6_2_1_tool_durability() {
  let mut bad: Vec<String> = Vec::new();
  for (material, want, _) in TOOL_ROWS {
    let got = material.durability();
    if got != want {
      bad.push(format!("{material:?} want {want} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2403-L2411: {}", bad.join("; "));
}

#[test]
fn spec_6_2_1_mining_speed() {
  let mut bad: Vec<String> = Vec::new();
  for (material, _, want) in TOOL_ROWS {
    let got = material.speed();
    if !close(got, want) {
      bad.push(format!("{material:?} want {want} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2403-L2411: {}", bad.join("; "));
}

// Section 6.5.3, armour materials (L2558-L2570).

#[test]
fn spec_6_5_3_material_count() {
  assert_eq!(ArmorMaterial::ALL.len(), 8, "L2561-L2570: eight rows");
}

#[test]
fn spec_6_5_3_unit_durability() {
  // Body (animal) armour has no ArmorPiece; the four player slots only.
  let rows = [
    (ArmorPiece::Helmet, 11),
    (ArmorPiece::Chestplate, 16),
    (ArmorPiece::Leggings, 15),
    (ArmorPiece::Boots, 13),
  ];
  let mut bad: Vec<String> = Vec::new();
  for (piece, want) in rows {
    let got = piece.unit_durability();
    if got != want {
      bad.push(format!("{piece:?} want {want} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2559: {}", bad.join("; "));
}

#[test]
fn spec_6_5_3_durability_multiplier() {
  let mut bad: Vec<String> = Vec::new();
  for (material, mult, _, _, _, _) in ARMOR_ROWS {
    let got = material.def().durability_multiplier;
    if got != mult {
      bad.push(format!("{material:?} want {mult} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2559-L2570: {}", bad.join("; "));
}

#[test]
fn spec_6_5_3_piece_durability() {
  let mut bad: Vec<String> = Vec::new();
  for (material, mult, _, _, _, _) in ARMOR_ROWS {
    for piece in ArmorPiece::ALL {
      if !material.has_piece(piece) {
        continue;
      }
      let want = UNIT_DURABILITY[piece.index()] * mult;
      let got = material.durability(piece);
      if got != want {
        bad.push(format!("{material:?} {piece:?} want {want} got {got}"));
      }
    }
  }
  assert!(bad.is_empty(), "L2559: {}", bad.join("; "));
}

#[test]
fn spec_6_5_3_defense_points() {
  let mut bad: Vec<String> = Vec::new();
  for (material, _, defense, _, _, _) in ARMOR_ROWS {
    for (i, piece) in ArmorPiece::ALL.into_iter().enumerate() {
      let has = material.has_piece(piece);
      let want = defense[i];
      if want == 0 {
        if has {
          bad.push(format!("{material:?} {piece:?} has piece, want none"));
        }
        continue;
      }
      if !has {
        bad.push(format!("{material:?} {piece:?} missing"));
        continue;
      }
      let got = material.defense(piece);
      if got != want {
        bad.push(format!("{material:?} {piece:?} want {want} got {got}"));
      }
    }
  }
  assert!(bad.is_empty(), "L2563-L2570: {}", bad.join("; "));
}

#[test]
fn spec_6_5_3_defense_total() {
  let mut bad: Vec<String> = Vec::new();
  for (material, _, _, total, _, _) in ARMOR_ROWS {
    let got: u8 = ArmorPiece::ALL
      .into_iter()
      .filter(|&p| material.has_piece(p))
      .map(|p| material.defense(p))
      .sum();
    if got != total {
      bad.push(format!("{material:?} want {total} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2563-L2570: {}", bad.join("; "));
}

#[test]
fn spec_6_5_3_toughness() {
  let mut bad: Vec<String> = Vec::new();
  for (material, _, _, _, tough, _) in ARMOR_ROWS {
    let got = material.toughness();
    if !close(got, tough) {
      bad.push(format!("{material:?} want {tough} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2568-L2570: {}", bad.join("; "));
}

#[test]
fn spec_6_5_3_knockback_resistance() {
  let mut bad: Vec<String> = Vec::new();
  for (material, _, _, _, _, knock) in ARMOR_ROWS {
    let got = material.knockback_resistance();
    if !close(got, knock) {
      bad.push(format!("{material:?} want {knock} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2561-L2570: {}", bad.join("; "));
}

// Section 6.8.3, food table (L2642-L2686).

#[test]
fn spec_6_8_3_food_nutrition() {
  let mut bad: Vec<String> = Vec::new();
  for (kind, name, nutrition, _, _, _) in FOOD_ROWS {
    match food_of(kind) {
      None => bad.push(format!("{name} missing")),
      Some(food) => {
        if food.nutrition != nutrition {
          bad
            .push(format!("{name} want {nutrition} got {}", food.nutrition));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2646-L2685: {}", bad.join("; "));
}

#[test]
fn spec_6_8_3_food_saturation() {
  let mut bad: Vec<String> = Vec::new();
  for (kind, name, _, modifier, restored, _) in FOOD_ROWS {
    match food_of(kind) {
      None => bad.push(format!("{name} missing")),
      Some(food) => {
        let got = f32::from(food.nutrition) * food.saturation_modifier * 2.0;
        let mod_ok = close(food.saturation_modifier, modifier);
        if !mod_ok || !close(got, restored) {
          bad.push(format!(
            "{name} modifier want {modifier} got {}, restored want \
             {restored} got {got}",
            food.saturation_modifier
          ));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2643-L2685: {}", bad.join("; "));
}

#[test]
fn spec_6_8_3_food_always_edible() {
  let mut bad: Vec<String> = Vec::new();
  for (kind, name, _, _, _, always) in FOOD_ROWS {
    match food_of(kind) {
      None => bad.push(format!("{name} missing")),
      Some(food) => {
        if food.always_edible != always {
          bad.push(format!(
            "{name} want {always} got {}",
            food.always_edible
          ));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2643-L2697: {}", bad.join("; "));
}

#[test]
fn spec_6_8_3_food_remainders() {
  // The table notes name the Bowl for three stews only; L2390 names it
  // for Suspicious Stew too.
  let mut bad: Vec<String> = Vec::new();
  for (kind, name, _, _, _, _) in FOOD_ROWS {
    let want = match kind {
      FoodKind::BeetrootSoup
      | FoodKind::MushroomStew
      | FoodKind::RabbitStew
      | FoodKind::SuspiciousStew => Some(ItemKind::Bowl),
      FoodKind::HoneyBottle => Some(ItemKind::GlassBottle),
      _ => None,
    };
    match food_of(kind) {
      None => bad.push(format!("{name} missing")),
      Some(food) => {
        if food.remainder != want {
          bad.push(format!("{name} want {want:?} got {:?}", food.remainder));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2390, L2651-L2682: {}", bad.join("; "));
}

#[test]
fn spec_6_8_3_food_eat_ticks() {
  let rows = [
    (FoodKind::DriedKelp, 16_u32),
    (FoodKind::HoneyBottle, 40_u32),
  ];
  let mut bad: Vec<String> = Vec::new();
  for (kind, want) in rows {
    match food_of(kind) {
      None => bad.push(format!("{kind:?} missing")),
      Some(food) => {
        if food.eat_ticks != want {
          bad.push(format!("{kind:?} want {want} got {}", food.eat_ticks));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2660, L2664: {}", bad.join("; "));
}

#[test]
fn spec_6_8_3_food_stack_sizes() {
  let rows = [
    (FoodKind::HoneyBottle, 16_u8),
    (FoodKind::MushroomStew, 1_u8),
    (FoodKind::RabbitStew, 1_u8),
    (FoodKind::SuspiciousStew, 1_u8),
  ];
  let mut bad: Vec<String> = Vec::new();
  for (kind, want) in rows {
    match item_of(&by_kind(ItemKind::Food(kind))) {
      None => bad.push(format!("{kind:?} missing")),
      Some(item) => {
        if item.max_stack != want {
          bad.push(format!("{kind:?} want {want} got {}", item.max_stack));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2664-L2682: {}", bad.join("; "));
}

#[test]
fn spec_6_8_3_honey_clears_poison() {
  let mut bad: Vec<String> = Vec::new();
  for (kind, name, _, _, _, _) in FOOD_ROWS {
    let want = kind == FoodKind::HoneyBottle;
    match food_of(kind) {
      None => bad.push(format!("{name} missing")),
      Some(food) => {
        if food.clears_poison != want {
          bad.push(format!("{name} want {want} got {}", food.clears_poison));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2664, L2693: {}", bad.join("; "));
}

// Section 6.8.4, special food effects (L2687-L2697).

#[test]
fn spec_6_8_4_food_effects() {
  let mut bad: Vec<String> = Vec::new();
  for (kind, name, _, _, _, _) in FOOD_ROWS {
    if kind == FoodKind::SuspiciousStew {
      continue;
    }
    let want: &[EffectRow] =
      match EFFECT_ROWS.iter().find(|(k, _)| *k == kind) {
        Some((_, rows)) => rows,
        None => &[],
      };
    match food_of(kind) {
      None => bad.push(format!("{name} missing")),
      Some(food) => {
        for problem in effect_problems(food.effects, want) {
          bad.push(format!("{name} {problem}"));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2688-L2697: {}", bad.join("; "));
}

// Section 7.4.2, fuel burn values (L2901-L2926). v1 items are checked
// for their ticks; items v1 leaves out are checked as absent: the
// Bamboo stalk (L2046, L2924) and the rest named in R79. The chest boats
// are built now (R568). The wooden buttons are v1 now (R301), the wooden
// pressure plates (R302), the wooden trapdoors (R373), and the signs and
// hanging signs (R374), so they are checked as present.

#[test]
fn spec_7_4_2_fuel_lava_coal_blaze() {
  // Blaze Rod (L2910) was absent under R79 and R197. R257 adds it on the
  // user's request, so it is checked as present here, at 2400 ticks.
  check_fuel(
    "L2907-L2911",
    &[
      (by_kind(ItemKind::LavaBucket), 20000),
      (by_name("Block of Coal"), 16000),
      (by_name("Blaze Rod"), 2400),
      (by_kind(ItemKind::Coal), 1600),
      (by_kind(ItemKind::Charcoal), 1600),
    ],
  );
  // Dried Kelp Block (L2909) is a v1 block (L1751), and R400 adds its
  // burn row of 4001 ticks.
  check_fuel(
    "L2909 (R400)",
    &[(by_kind(ItemKind::Block(BlockKind::DriedKelpBlock)), 4001)],
  );
}

// Section 6.1.2 and 6.1.3: the rarity and stack size of the six plain
// items that R257 adds. Stacks are 16 for the eggs (L2366) and the default
// 64 for the rest (L2364); Dragon Breath and Disc Fragment are Uncommon
// (L2373), the others have no stated rank and are Common (L2371).
#[test]
fn spec_6_1_r257_plain_items_rarity_and_stacks() {
  let rows = [
    ("Breeze Rod", Rarity::Common, 64_u8),
    ("Blue Egg", Rarity::Common, 16_u8),
    ("Brown Egg", Rarity::Common, 16_u8),
    ("Dragon Breath", Rarity::Uncommon, 64_u8),
    ("Disc Fragment", Rarity::Uncommon, 64_u8),
    ("Blaze Rod", Rarity::Common, 64_u8),
  ];
  let mut bad: Vec<String> = Vec::new();
  for (name, rarity, stack) in rows {
    match item_of(&by_name(name)) {
      None => bad.push(format!("{name} missing")),
      Some(item) => {
        if item.rarity != rarity || item.max_stack != stack {
          bad.push(format!(
            "{name} want {rarity:?} {stack}, got {:?} {}",
            item.rarity, item.max_stack
          ));
        }
      }
    }
  }
  assert!(bad.is_empty(), "L2364-L2373: {}", bad.join("; "));
}

#[test]
fn spec_7_4_2_fuel_boats_and_hanging_signs() {
  // R554: the boats and the raft are built, and burn 1200 ticks. R568:
  // so are their chest variants, which were checked as absent until then.
  let mut built = fuel(&TREE_WOODS, |w| format!("{w} Boat"), 1200);
  built.push((by_name("Bamboo Raft"), 1200));
  check_fuel("L2912 (R554)", &built);
  let mut chests = fuel(&TREE_WOODS, |w| format!("{w} Chest Boat"), 1200);
  chests.push((by_name("Bamboo Chest Raft"), 1200));
  check_fuel("L2912 (R568)", &chests);
  // R374: the hanging signs are v1 now (L2913), so they are checked as
  // present at 800 ticks, for every wood (APPROX: as the doors are).
  check_fuel(
    "L2913 (R374)",
    &fuel(&ALL_WOODS, |w| format!("{w} Hanging Sign"), 800),
  );
}

#[test]
fn spec_7_4_2_fuel_doors_signs_tools() {
  check_fuel(
    "L2914",
    &[
      (
        by_kind(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Wood)),
        200,
      ),
      (
        by_kind(ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Wood)),
        200,
      ),
      (
        by_kind(ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood)),
        200,
      ),
      (
        by_kind(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood)),
        200,
      ),
      (
        by_kind(ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood)),
        200,
      ),
    ],
  );
  // R372: the wooden doors are v1 now, so they leave the absent list and
  // are checked as present here. APPROX: all 13 woods, as fuels.rs has.
  check_fuel(
    "L2914 (R372)",
    &fuel(&ALL_WOODS, |w| format!("{w} Door"), 200),
  );
  // R374: the signs are v1 now, so they are checked as present here, at
  // 200 ticks, for every wood (APPROX: as the doors are).
  check_fuel(
    "L2914 (R374)",
    &fuel(&ALL_WOODS, |w| format!("{w} Sign"), 200),
  );
  let absent = vec![(by_name("Wooden Spear"), 200)];
  check_absent_fuel("L2914 (R76, R79)", &absent);
}

#[test]
fn spec_7_4_2_fuel_300_blocks_and_tools() {
  let mut rows = [
    fuel(&TREE_WOODS, |w| format!("{w} Planks"), 300),
    fuel(&TREE_WOODS, |w| format!("{w} Log"), 300),
    fuel(&TREE_WOODS, |w| format!("Stripped {w} Log"), 300),
    fuel(&TREE_WOODS, |w| format!("{w} Wood"), 300),
    fuel(&TREE_WOODS, |w| format!("Stripped {w} Wood"), 300),
    fuel(&TREE_WOODS, |w| format!("{w} Fence"), 300),
    fuel(&TREE_WOODS, |w| format!("{w} Fence Gate"), 300),
    fuel(&TREE_WOODS, |w| format!("{w} Stairs"), 300),
  ]
  .concat();
  // Composter burns 300 (L2915). It is a v1 block now (R231), so it moves
  // from the absent list below to this list. The Trapped Chest burns 300
  // too (L2915, R242): L2915 names the chests.
  let singles = [
    "Bookshelf",
    "Chest",
    "Trapped Chest",
    "Barrel",
    "Crafting Table",
    "Ladder",
    "Composter",
  ];
  for name in singles {
    rows.push((by_name(name), 300));
  }
  // Bamboo planks, fence, fence gate, stairs, block, and mosaic (L2915).
  // The stripped block is APPROX: a stripped log form under the "stripped
  // logs" of L2915.
  let bamboo = [
    "Bamboo Planks",
    "Bamboo Fence",
    "Bamboo Fence Gate",
    "Bamboo Stairs",
    "Block of Bamboo",
    "Stripped Bamboo Block",
    "Bamboo Mosaic",
  ];
  for name in bamboo {
    rows.push((by_name(name), 300));
  }
  rows.push((by_kind(ItemKind::Bow), 300));
  rows.push((by_name("Mangrove Roots"), 300));
  check_fuel("L2915-L2917", &rows);
  // R302: the wooden pressure plates burn 300 ticks (L2915), so they left
  // the absent list and are checked as present here.
  check_fuel(
    "L2915 (R302)",
    &fuel(&FUEL_WOODS, |w| format!("{w} Pressure Plate"), 300),
  );
  // R373: the wooden trapdoors burn 300 ticks (L2915), so they left the
  // absent list and are checked as present here.
  check_fuel(
    "L2915 (R373)",
    &fuel(&FUEL_WOODS, |w| format!("{w} Trapdoor"), 300),
  );
  let mut absent = fuel(&FUEL_WOODS, |w| format!("{w} Shelf"), 300);
  // R306: the Daylight Detector is a v1 block now (L2146, L2202), and L2915
  // gives it 300 ticks, so it leaves this list and is checked as present
  // below.
  let outside: [&str; 3] = ["End Crystal", "Fishing Rod", "Crossbow"];
  for name in outside {
    absent.push((by_name(name), 300));
  }
  check_absent_fuel("L2915-L2916 (R75, R79)", &absent);
  // R246: the Lectern is a v1 block now (L1747, L2833). L2915 gives it 300
  // ticks with the wooden blocks, so it is checked as present at 300.
  check_fuel("L2915 (R246)", &[(by_name("Lectern"), 300)]);
  // R306: the Daylight Detector burns 300 ticks (L2915), as the plates do.
  check_fuel("L2915 (R306)", &[(by_name("Daylight Detector"), 300)]);
  // R233: the Jukebox, Loom, Note Block, Cartography, Fletching, and
  // Smithing Tables are v1 blocks now (L1747, L2833). L2915 names all six
  // at 300 ticks; they were pinned at 0 until R572 added their fuel row.
  let utility: Vec<(Target, u32)> = [
    "Jukebox",
    "Loom",
    "Note Block",
    "Cartography Table",
    "Fletching Table",
    "Smithing Table",
  ]
  .into_iter()
  .map(|name| (by_name(name), 300))
  .collect();
  check_fuel("L2915 (R233, R572)", &utility);
}

#[test]
fn spec_7_4_2_fuel_slabs_150() {
  let mut rows = fuel(&TREE_WOODS, |w| format!("{w} Slab"), 150);
  // Bamboo Slab and Bamboo Mosaic Slab (L2918).
  rows.push((by_name("Bamboo Slab"), 150));
  rows.push((by_name("Bamboo Mosaic Slab"), 150));
  check_fuel("L2918", &rows);
}

#[test]
fn spec_7_4_2_fuel_100_group() {
  // Sampled: one sapling and the propagule; the wool uses every colour.
  let mut rows = vec![
    (by_name("Oak Sapling"), 100),
    (by_name("Mangrove Propagule"), 100),
    (by_kind(ItemKind::Stick), 100),
    (by_name("Dead Bush"), 100),
    (by_kind(ItemKind::Bowl), 100),
    // Dry grass is the Short and Tall Dry Grass of L1687 (R80).
    (by_name("Short Dry Grass"), 100),
    (by_name("Tall Dry Grass"), 100),
    (by_name("Leaf Litter"), 100),
    (by_name("Azalea"), 100),
    (by_name("Flowering Azalea"), 100),
  ];
  rows.extend(fuel(&COLOURS, |c| format!("{c} Wool"), 100));
  // R301: the wooden buttons burn 100 ticks (L2920), so they moved from
  // the absent list to the present rows.
  rows.extend(fuel(&FUEL_WOODS, |w| format!("{w} Button"), 100));
  check_fuel("L2919-L2921", &rows);
}

#[test]
fn spec_7_4_2_fuel_carpets_slabs_50() {
  check_fuel("L2922", &fuel(&COLOURS, |c| format!("{c} Wool Carpet"), 67));
  // Wool slabs burn 50 (L2923); the wool stairs have no stated fuel value
  // and stay unfuelled (APPROX, content README).
  check_fuel("L2923", &fuel(&COLOURS, |c| format!("{c} Wool Slab"), 50));
  // Scaffolding is a v1 block now (R230), so it moved from the absent
  // list to this check. Bamboo is the stalk (L2046), not built, so it
  // stays absent.
  check_fuel("L2924 (R230)", &[(by_name("Scaffolding"), 50)]);
  let absent = vec![(by_name("Bamboo"), 50)];
  check_absent_fuel("L2924 (L2046, R75)", &absent);
}

#[test]
fn spec_4_4_12_composter_hardness_r231() {
  // Composter 0.6 (L1741). Its resistance is APPROX, so only the hardness
  // is checked.
  check_blocks("L1741 (R231)", &[hard("Composter", 0.6)]);
}

#[test]
fn spec_4_4_12_bee_nest_and_beehive_hardness_r232() {
  // Bee Nest 0.3 and Beehive 0.6 (L1741). Their resistance is APPROX, so
  // only the hardness is checked.
  let rows = [hard("Bee Nest", 0.3), hard("Beehive", 0.6)];
  check_blocks("L1741 (R232)", &rows);
}

#[test]
fn spec_4_4_12_dispenser_dropper_and_observer_values_r234() {
  // Dispenser and Dropper 3.5 with the pickaxe (L1716, L1741); their
  // resistance is APPROX, so only the hardness is checked. Observer 3 / 3
  // (L1751), with no tool named.
  let rows = [
    hard("Dispenser", 3.5),
    hard("Dropper", 3.5),
    row("Observer", 3.0, 3.0),
  ];
  check_blocks("L1716, L1741, L1751 (R234)", &rows);
}

#[test]
fn spec_4_4_12_crafter_and_enchanting_table_values_r244() {
  // Crafter 1.5 / 3.5 (L1741), in the stone tier (L1457, L2423). Enchanting
  // Table 5 / 1200 with the pickaxe (L1716).
  let rows = [
    row("Crafter", 1.5, 3.5),
    row("Enchanting Table", 5.0, 1200.0),
  ];
  check_blocks("L1716, L1741 (R244)", &rows);
}

#[test]
fn spec_4_4_12_hopper_lectern_and_bell_values_r246() {
  // Hopper 3 / 4.8 (L1716, L1741) with the pickaxe (L2432). Lectern 2.5
  // (L1741) with the axe (L2433); its resistance is APPROX, so only the
  // hardness is checked. Bell 5 / 5, any tool (L1716).
  let rows = [
    row("Hopper", 3.0, 4.8),
    hard("Lectern", 2.5),
    row("Bell", 5.0, 5.0),
  ];
  check_blocks("L1716, L1741 (R246)", &rows);
}

#[test]
fn spec_4_4_12_cauldron_and_brewing_stand_values_r245() {
  // Cauldron 2 / 2 with the pickaxe (L1716, L2432). Brewing Stand 0.5
  // (L1741), with the pickaxe (L2432). The Brewing Stand's resistance is
  // APPROX, so only its hardness is checked.
  let rows = [row("Cauldron", 2.0, 2.0), hard("Brewing Stand", 0.5)];
  check_blocks("L1716, L1741 (R245)", &rows);
}

#[test]
fn spec_4_4_10_beacon_and_conduit_values_r258() {
  // Beacon 3 / 3 and Conduit 3 / 3, both in the iron-family line (L1716).
  // Their light 15 (L1725) is checked in the metal family's own tests
  // (R258).
  let rows = [row("Beacon", 3.0, 3.0), row("Conduit", 3.0, 3.0)];
  check_blocks("L1716 (R258)", &rows);
}

#[test]
fn spec_4_4_12_shulker_box_values_r237() {
  // Shulker Box 2 / 2 (L1712, L1741), the plain box and the 16 dyed ones
  // (17 in all). Their resistance is stated, so both values are checked.
  let mut rows = vec![row("Shulker Box", 2.0, 2.0)];
  for colour in COLOURS {
    rows.push(row(&format!("{colour} Shulker Box"), 2.0, 2.0));
  }
  check_blocks("L1712, L1741 (R237)", &rows);
}

#[test]
fn spec_4_4_12_trapped_and_copper_chest_values_r242() {
  // Trapped Chest 2.5 / 2.5, "same" as the Chest (L1741). Copper Chest
  // 3 / 6 in each of the four stages (L1718, L1741); the Oxidized name is
  // the spec's (L1207), the other stage names are APPROX.
  let mut rows = vec![row("Trapped Chest", 2.5, 2.5)];
  for stage in ["Copper", "Exposed Copper", "Weathered Copper"] {
    rows.push(row(&format!("{stage} Chest"), 3.0, 6.0));
  }
  rows.push(row("Oxidized Copper Chest", 3.0, 6.0));
  check_blocks("L1741, L1718 (R242)", &rows);
}

#[test]
fn spec_4_4_14_scaffolding_hardness_r230() {
  // Scaffolding 0 (L1751). Its resistance is APPROX, so only the
  // hardness is checked.
  check_blocks("L1751 (R230)", &[hard("Scaffolding", 0.0)]);
}

#[test]
fn spec_4_4_14_sponge_and_dried_kelp_block_values() {
  // Sponge and Wet Sponge 0.6, Dried Kelp Block 0.5 / 2.5 (L1751). The
  // sponge resistance is APPROX, so only its hardness is checked.
  check_blocks(
    "L1751",
    &[
      hard("Sponge", 0.6),
      hard("Wet Sponge", 0.6),
      row("Dried Kelp Block", 0.5, 2.5),
    ],
  );
}

#[test]
fn spec_4_4_plain_blocks_of_r218_values() {
  // Lodestone 3.5 / 3.5 (L1716). End Rod: hardness and resistance 0 are
  // APPROX (L1726 gives its light only). The azalea leaves 0.2 / 0.2
  // (L1675). The azalea plants and the nether plants have hardness 0
  // (APPROX: L1683 and L1687 give no value).
  check_blocks("L1716", &[row("Lodestone", 3.5, 3.5)]);
  check_blocks("L1726 (light only)", &[hard("End Rod", 0.0)]);
  check_blocks(
    "L1675 (azalea leaves)",
    &[
      row("Azalea Leaves", 0.2, 0.2),
      row("Flowering Azalea Leaves", 0.2, 0.2),
    ],
  );
  check_blocks(
    "L1683 (azalea plants)",
    &[hard("Azalea", 0.0), hard("Flowering Azalea", 0.0)],
  );
  check_blocks(
    "L1687 (nether plants)",
    &[
      hard("Crimson Fungus", 0.0),
      hard("Warped Fungus", 0.0),
      hard("Crimson Roots", 0.0),
      hard("Warped Roots", 0.0),
      hard("Nether Sprouts", 0.0),
      // Nether Wart is a plant of L1687; its hardness 0 is the general
      // plant rule (L1683), as the R256 row comment records.
      hard("Nether Wart", 0.0),
    ],
  );
}

// Moved here from the absent checks (R226): the Shelf Mushroom is a plant
// of hardness 0 (L1669). The spec gives no resistance, so only hardness is
// checked.
#[test]
fn spec_4_4_plain_blocks_of_r226_values() {
  check_blocks("L1669 (R226)", &[hard("Shelf Mushroom", 0.0)]);
}

// The Creaking Heart is 10 / 10 (L1751). It is an axis block (L1541), so
// its dormant form is the only one built (R227).
#[test]
fn spec_4_4_plain_blocks_of_r227_values() {
  check_blocks("L1751 (R227)", &[row("Creaking Heart", 10.0, 10.0)]);
}

// The Sculk Catalyst and Sculk Shrieker are 3 / 3 (L1752). The Sculk Sensor
// and Calibrated Sculk Sensor are 1.5 (L1752), with no resistance given, so
// only their hardness is checked (R228).
#[test]
fn spec_4_4_plain_blocks_of_r228_values() {
  check_blocks(
    "L1752 (R228)",
    &[
      row("Sculk Catalyst", 3.0, 3.0),
      row("Sculk Shrieker", 3.0, 3.0),
      hard("Sculk Sensor", 1.5),
      hard("Calibrated Sculk Sensor", 1.5),
    ],
  );
}

// Trial Spawner and Vault are 50 / 50 (L1741), and the Spawner is 5 / 5
// (L1751). The End Portal Frame has no value in the spec, so it is not
// checked here (R229).
#[test]
fn spec_4_4_containers_and_spawners_of_r229_values() {
  check_blocks(
    "L1741, L1751 (R229)",
    &[
      row("Trial Spawner", 50.0, 50.0),
      row("Vault", 50.0, 50.0),
      row("Spawner", 5.0, 5.0),
    ],
  );
}

#[test]
fn spec_4_4_plain_blocks_of_r205_values() {
  // Bone Block 2 / 2 (L1586, L1751). Amethyst Block 1.5 / 1.5 (L1590).
  // Rooted Dirt 0.5 / 0.5 (L1606). Moss Block 0.1 (L1752) and Tinted Glass
  // 0.3 (L1696, a copy of glass) give one value, so only hardness is
  // checked for them.
  check_blocks(
    "L1586 to L1752",
    &[
      row("Bone Block", 2.0, 2.0),
      row("Amethyst Block", 1.5, 1.5),
      row("Rooted Dirt", 0.5, 0.5),
      hard("Moss Block", 0.1),
      hard("Tinted Glass", 0.3),
    ],
  );
}

#[test]
fn spec_4_4_plain_blocks_of_r222_values() {
  // Sculk 0.2 (L1752). Pale Moss Carpet 0.1 (L1493, L2048 flammable),
  // the Moss Carpet's value (APPROX). Resistance is not given for either,
  // so only hardness is checked.
  check_blocks(
    "L1752 (R222)",
    &[hard("Sculk", 0.2), hard("Pale Moss Carpet", 0.1)],
  );
}

// The Turtle Egg is 0.5 / 0.5 (L1687). The spec gives no value for the Sea
// Pickle or the Frogspawn, so their rows are not checked here (R238).
#[test]
fn spec_4_4_7_turtle_egg_values_r238() {
  check_blocks("L1687 (R238)", &[row("Turtle Egg", 0.5, 0.5)]);
}

// Suspicious Sand and Suspicious Gravel are 0.25 (L1609). The spec gives
// no resistance, so only the hardness is checked (R241).
#[test]
fn spec_4_4_3_suspicious_sand_and_gravel_values_r241() {
  check_blocks(
    "L1609 (R241)",
    &[
      hard("Suspicious Sand", 0.25),
      hard("Suspicious Gravel", 0.25),
    ],
  );
}

#[test]
fn spec_4_4_9_wool_and_concrete_slabs_and_stairs() {
  // Wool slabs and stairs: 0.8 / 0.8 (L1701, L1702). Concrete slabs and
  // stairs: 1.8 (L1704), resistance APPROX (1.8). Each family has 16.
  let bad = family_problems(16, |n| n.ends_with(" Wool Slab"), 0.8, 0.8);
  assert!(bad.is_empty(), "L1702 wool slabs: {}", bad.join("; "));
  let bad = family_problems(16, |n| n.ends_with(" Wool Stairs"), 0.8, 0.8);
  assert!(bad.is_empty(), "L1702 wool stairs: {}", bad.join("; "));
  let bad = family_problems(16, |n| n.ends_with(" Concrete Slab"), 1.8, 1.8);
  assert!(bad.is_empty(), "L1704 concrete slabs: {}", bad.join("; "));
  let bad =
    family_problems(16, |n| n.ends_with(" Concrete Stairs"), 1.8, 1.8);
  assert!(bad.is_empty(), "L1704 concrete stairs: {}", bad.join("; "));
}

#[test]
fn spec_7_4_2_unlisted_no_burn() {
  check_fuel(
    "L2926",
    &[
      (by_kind(ItemKind::IronIngot), 0),
      (by_kind(ItemKind::Diamond), 0),
      (by_name("Stone"), 0),
    ],
  );
}

#[test]
fn spec_7_4_2_station_burn_divisor() {
  let rows = [
    (CookingStation::Furnace, 1_u32),
    (CookingStation::BlastFurnace, 2_u32),
    (CookingStation::Smoker, 2_u32),
  ];
  let mut bad: Vec<String> = Vec::new();
  for (station, want) in rows {
    let got = station.burn_divisor();
    if got != want {
      bad.push(format!("{station:?} want {want} got {got}"));
    }
  }
  assert!(bad.is_empty(), "L2903: {}", bad.join("; "));
}

// Section 8.3, creature roster health (L3468-L3588). Health is in
// points; the variable rows (horses, donkeys, llamas, slimes, magma
// cubes) are left out because the spec does not fix them. v1 holds the
// MUST subset (`MobKind`, section 3.2), the Villager of R430, the Cat
// and Wolf of R433 (their horse, a variable row, is left out), the
// Rabbit of R440, the Fox of R441, the Armadillo of R442, the Camel of
// R445, and the Mooshroom of R596 (its line, L3478, lies in the range);
// the Llama of R444 is left out with the variable rows. The
// other creatures are checked as absent: Squid, Bat, and Cave Spider
// are SHOULD, the rest DEFER (coverage, section 8).

#[test]
fn spec_8_3_1_passive_land_health() {
  check_mobs(
    "L3476-L3510",
    &[
      ("Pig", 10.0),
      ("Cow", 10.0),
      ("Mooshroom", 10.0),
      ("Sheep", 8.0),
      ("Chicken", 4.0),
      ("Villager", 20.0),
      ("Cat", 10.0),
      ("Wolf", 8.0),
      ("Rabbit", 3.0),
      ("Fox", 10.0),
      ("Armadillo", 12.0),
      ("Camel", 32.0),
    ],
  );
  check_absent_mobs(
    "L3476-L3510 (coverage 8.3)",
    &[
      ("Skeleton Horse", 15.0),
      ("Zombie Horse", 25.0),
      ("Goat", 10.0),
      ("Ocelot", 10.0),
      ("Panda", 20.0),
      ("Polar Bear", 30.0),
      ("Parrot", 6.0),
      ("Bee", 10.0),
      ("Turtle", 30.0),
      ("Frog", 10.0),
      ("Tadpole", 6.0),
      ("Sniffer", 14.0),
      ("Strider", 20.0),
      ("Allay", 20.0),
      ("Axolotl", 14.0),
      ("Happy Ghast", 20.0),
      ("Nautilus", 15.0),
      ("Zombie Nautilus", 15.0),
      ("Wandering Trader", 20.0),
      ("Copper Golem", 12.0),
      ("Snow Golem", 4.0),
    ],
  );
}

#[test]
fn spec_8_3_2_aquatic_health() {
  check_absent_mobs(
    "L3518-L3521 (coverage 8.3)",
    &[
      ("Cod", 3.0),
      ("Salmon", 3.0),
      ("Pufferfish", 3.0),
      ("Tropical Fish", 3.0),
      ("Squid", 10.0),
      ("Glow Squid", 10.0),
      ("Dolphin", 10.0),
      ("Bat", 6.0),
    ],
  );
}

#[test]
fn spec_8_3_3_hostile_overworld_health() {
  check_mobs(
    "L3527-L3551",
    &[
      ("Zombie", 20.0),
      ("Skeleton", 20.0),
      ("Creeper", 20.0),
    ],
  );
  check_absent_mobs(
    "L3527-L3551 (coverage 8.3)",
    &[
      ("Husk", 20.0),
      ("Drowned", 20.0),
      ("Stray", 20.0),
      ("Bogged", 16.0),
      ("Parched", 16.0),
      ("Cave Spider", 12.0),
      ("Enderman", 40.0),
      ("Endermite", 8.0),
      ("Silverfish", 8.0),
      ("Creaking", 1.0),
      ("Phantom", 20.0),
      ("Guardian", 30.0),
      ("Elder Guardian", 80.0),
      ("Breeze", 30.0),
      ("Shulker", 30.0),
      ("Giant", 100.0),
    ],
  );
}

#[test]
fn spec_8_3_4_illager_nether_health() {
  check_absent_mobs(
    "L3557-L3570 (coverage 8.3)",
    &[
      ("Pillager", 24.0),
      ("Vindicator", 24.0),
      ("Evoker", 24.0),
      ("Illusioner", 32.0),
      ("Ravager", 100.0),
      ("Piglin", 16.0),
      ("Piglin Brute", 50.0),
      ("Hoglin", 40.0),
      ("Zoglin", 40.0),
      ("Zombified Piglin", 20.0),
      ("Blaze", 20.0),
      ("Ghast", 10.0),
      ("Warden", 500.0),
    ],
  );
}

#[test]
fn four_creatures_wither_skeleton_health() {
  // The four-creatures spec 8.1: 20 points, and the kind is v1's last.
  check_mobs("four-creatures spec 8.1", &[("Wither Skeleton", 20.0)]);
}

#[test]
fn r540_vex_health() {
  // L3550: 14 points. The vex is built since R540, so it is no longer in
  // the list of absent creatures of `spec_8_3_3_hostile_health`.
  check_mobs("L3550 (R540)", &[("Vex", 14.0)]);
}

#[test]
fn r576_health_of_the_golem_the_zombie_villager_and_the_witch() {
  // They are built since R576, so they are no longer in the lists of
  // absent creatures above.
  check_mobs(
    "L3509, L3530, L3541 (R576)",
    &[
      ("Iron Golem", 100.0),
      ("Zombie Villager", 20.0),
      ("Witch", 26.0),
    ],
  );
}

// Section 10.1, damage types (L4562-L4649).

#[test]
fn spec_10_1_1_damage_type_count() {
  // The game defines 51 (L4566); v1 holds the 23 types of its own
  // sources (section 3.2, coverage 10.1.1 to 10.1.3, R80). R367 adds
  // Thrown (L4625) for the thrown items: 24. R558 adds Fly Into Wall
  // (L4586) for a crash on wings: 25. Rammed is none of the 51 but our own
  // (R640): 26.
  let count = DamageType::ALL.len();
  assert_eq!(count, 25 + 1, "L4566 (section 3.2): the v1 set of the 51");
}

#[test]
fn spec_10_1_1_exhaustion_values() {
  let mut bad: Vec<String> = Vec::new();
  for kind in DamageType::ALL {
    let value = kind.exhaustion();
    if !close(value, 0.0) && !close(value, 0.1) {
      bad.push(format!("{kind:?} got {value}"));
    }
  }
  assert!(bad.is_empty(), "L4570 want 0 or 0.1: {}", bad.join("; "));
}

#[test]
fn spec_10_1_1_scaling_modes() {
  let mut bad: Vec<String> = Vec::new();
  for kind in DamageType::ALL {
    let want = match kind {
      DamageType::Explosion | DamageType::PlayerExplosion => {
        DamageScaling::Always
      }
      // Our own type goes by no difficulty (R640).
      DamageType::Rammed => DamageScaling::Never,
      _ => DamageScaling::WhenCausedByLivingNonPlayer,
    };
    let got = kind.scaling();
    if got != want {
      bad.push(format!("{kind:?} want {want:?} got {got:?}"));
    }
  }
  assert!(bad.is_empty(), "L4571: {}", bad.join("; "));
}

#[test]
fn spec_10_1_2_ignores_armor() {
  check_flags(
    "L4637",
    DamageType::ignores_armor,
    &exact(&[
      DamageType::Generic,
      DamageType::GenericKill,
      DamageType::OutOfWorld,
      DamageType::Fall,
      DamageType::FlyIntoWall,
      DamageType::InWall,
      DamageType::Cramming,
      DamageType::Drown,
      DamageType::Starve,
      DamageType::Freeze,
      DamageType::OnFire,
      DamageType::Magic,
      // Our own (R640).
      DamageType::Rammed,
    ]),
  );
}

#[test]
fn spec_10_1_2_pierces_shield() {
  check_flags(
    "L4638",
    DamageType::pierces_shield,
    &exact(&[
      DamageType::Generic,
      DamageType::GenericKill,
      DamageType::OutOfWorld,
      DamageType::Fall,
      DamageType::FlyIntoWall,
      DamageType::InWall,
      DamageType::Cramming,
      DamageType::Drown,
      DamageType::Starve,
      DamageType::Freeze,
      DamageType::OnFire,
      DamageType::Magic,
      DamageType::Cactus,
      DamageType::InFire,
      DamageType::Lava,
      DamageType::HotFloor,
      DamageType::LightningBolt,
      DamageType::SweetBerryBush,
      // Our own (R640).
      DamageType::Rammed,
    ]),
  );
}

#[test]
fn spec_10_1_2_no_knockback() {
  check_flags(
    "L4579-L4614",
    DamageType::no_knockback,
    &[
      (DamageType::Generic, true),
      (DamageType::GenericKill, true),
      (DamageType::Fall, true),
      (DamageType::InWall, true),
      (DamageType::Cramming, true),
      (DamageType::Drown, true),
      (DamageType::Starve, true),
      (DamageType::Freeze, true),
      (DamageType::Magic, true),
      (DamageType::InFire, true),
      (DamageType::OnFire, true),
      (DamageType::Lava, true),
      (DamageType::HotFloor, true),
      (DamageType::LightningBolt, true),
      (DamageType::Cactus, true),
      (DamageType::SweetBerryBush, true),
    ],
  );
}

#[test]
fn spec_10_1_2_invulnerability_bypass() {
  check_flags(
    "L4580, L4641",
    DamageType::bypasses_invulnerability,
    &exact(&[DamageType::OutOfWorld, DamageType::GenericKill]),
  );
}

#[test]
fn spec_10_1_3_effects_bypass() {
  check_flags(
    "L4639",
    DamageType::bypasses_effects,
    &[(DamageType::Starve, true)],
  );
}

#[test]
fn r640_nothing_stops_the_dragon_but_the_two_that_stop_all() {
  let kind = DamageType::Rammed;
  assert_eq!(DamageType::ALL.last(), Some(&kind), "it is the last");
  assert!(kind.ignores_armor() && kind.pierces_shield());
  assert!(kind.bypasses_effects() && kind.no_knockback());
  assert!(!kind.bypasses_invulnerability(), "Creative and a totem do");
  assert_eq!(kind.fixed_amount(), None);
  assert!(kind.death_message().contains("in the way of the dragon"));
}

#[test]
fn spec_10_1_2_fire_category() {
  check_flags(
    "L4603-L4606",
    DamageType::is_fire,
    &[
      (DamageType::InFire, true),
      (DamageType::OnFire, true),
      (DamageType::Lava, true),
      (DamageType::HotFloor, true),
    ],
  );
}

#[test]
fn spec_10_1_2_hurts_helmet() {
  check_flags(
    "L4616, L4645",
    DamageType::hurts_helmet,
    &exact(&[DamageType::FallingBlock]),
  );
}

#[test]
fn spec_10_1_2_player_attack() {
  check_flags(
    "L4620-L4621",
    DamageType::is_player_attack,
    &[
      (DamageType::PlayerAttack, true),
      (DamageType::MobAttack, false),
    ],
  );
}

#[test]
fn spec_10_1_2_fixed_amounts() {
  check_fixed(
    "L4581-L4614",
    &[
      (DamageType::OutOfWorld, 4.0),
      (DamageType::Lava, 4.0),
      (DamageType::InWall, 1.0),
      (DamageType::Cramming, 6.0),
      (DamageType::Drown, 2.0),
      (DamageType::Starve, 1.0),
      (DamageType::OnFire, 1.0),
      (DamageType::HotFloor, 1.0),
      (DamageType::LightningBolt, 5.0),
      (DamageType::Cactus, 1.0),
      (DamageType::SweetBerryBush, 1.0),
    ],
  );
}
