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
  ArmorMaterial, ArmorPiece, BlockDef, BlockTag, Content, CookingStation,
  DamageScaling, DamageType, FoodDef, FoodEffect, FoodKind, ItemDef,
  ItemKind, MobDef, MobKind, StatusEffect, ToolKind, ToolMaterial,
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

/// The woods with planks that v1 leaves out (R75).
const OTHER_WOODS: [&str; 3] = ["Bamboo", "Crimson", "Warped"];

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
// rows (R75). Absent: the Nether, End, infested, coral, amethyst,
// sulfur, cinnabar, and resin rows, Reinforced Deepslate, Heavy Core,
// and Bone Block (R75); Smooth Quartz, the Basalt family, Crying
// Obsidian, the Prismarine family, and Pointed Dripstone (R79).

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
  check_absent_blocks(
    "L1576 (R79)",
    &[row("Smooth Quartz Block", 2.0, 6.0)],
  );
}

#[test]
fn spec_4_4_1_infested_blocks() {
  check_absent_blocks(
    "L1577 (R29, R75)",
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
  check_absent_blocks(
    "L1579 (R75)",
    &[row("Reinforced Deepslate", 55.0, 1200.0)],
  );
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
  check_absent_blocks(
    "L1581 (R75)",
    &[
      row("Blackstone", 1.5, 6.0),
      row("Polished Blackstone Bricks", 1.5, 6.0),
      row("Cracked Polished Blackstone Bricks", 1.5, 6.0),
      row("Chiseled Polished Blackstone", 1.5, 6.0),
      row("Gilded Blackstone", 1.5, 6.0),
      row("Polished Blackstone", 2.0, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_basalt_terracotta_nether() {
  check_blocks("L1582", &[row("Terracotta", 1.25, 4.2)]);
  check_absent_blocks(
    "L1582 (R75, R79)",
    &[
      row("Basalt", 1.25, 4.2),
      row("Polished Basalt", 1.25, 4.2),
      row("Smooth Basalt", 1.25, 4.2),
      row("Netherrack", 0.4, 0.4),
      hard("Crimson Nylium", 0.4),
      hard("Warped Nylium", 0.4),
    ],
  );
}

#[test]
fn spec_4_4_1_end_stone_purpur_magma() {
  check_blocks("L1583", &[row("Magma Block", 0.5, 0.5)]);
  check_absent_blocks(
    "L1583 (R75)",
    &[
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
  check_absent_blocks(
    "L1584 (R75)",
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
  check_blocks(
    "L1585",
    &[row("Bricks", 2.0, 6.0), row("Mud Bricks", 1.5, 3.0)],
  );
  check_absent_blocks(
    "L1585 (R75, R79)",
    &[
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
  check_blocks("L1586", &[row("Obsidian", 50.0, 1200.0)]);
  check_absent_blocks(
    "L1586 (R75, R79)",
    &[
      row("Bone Block", 2.0, 2.0),
      row("Crying Obsidian", 50.0, 1200.0),
      row("Dead Tube Coral Block", 1.5, 6.0),
      row("Dead Brain Coral Block", 1.5, 6.0),
      row("Dead Bubble Coral Block", 1.5, 6.0),
      row("Dead Fire Coral Block", 1.5, 6.0),
      row("Dead Horn Coral Block", 1.5, 6.0),
    ],
  );
}

#[test]
fn spec_4_4_1_sulfur_cinnabar_and_spike() {
  // L1587 lies outside v1 (R75): the mineral blocks, the spike, and the
  // slab, stair, and wall forms (2 x 3 x 3 = 18 in the spec) are absent.
  check_absent_blocks(
    "L1587 (R75)",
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
  let bad = family_problems(
    0,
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
  assert!(bad.is_empty(), "L1587 (R75): {}", bad.join("; "));
}

#[test]
fn spec_4_4_1_resin_block() {
  check_absent_blocks("L1588 (R75)", &[row("Resin Block", 0.0, 0.0)]);
}

#[test]
fn spec_4_4_1_pointed_dripstone() {
  check_absent_blocks("L1589 (R79)", &[row("Pointed Dripstone", 1.5, 3.0)]);
}

#[test]
fn spec_4_4_1_amethyst() {
  check_absent_blocks(
    "L1590 (R75)",
    &[
      row("Amethyst Block", 1.5, 1.5),
      row("Budding Amethyst", 1.5, 1.5),
      row("Amethyst Cluster", 1.5, 1.5),
    ],
  );
}

#[test]
fn spec_4_4_1_heavy_core() {
  check_absent_blocks("L1591 (R75)", &[row("Heavy Core", 10.0, 1200.0)]);
}

// Section 4.4.5, wood families (L1642-L1671). v1 holds the ten tree
// woods, each from log to fence gate (R75). Absent: Bamboo, Crimson,
// and Warped (R75); doors, trapdoors, pressure plates, and buttons
// (SHOULD, R76); signs (DEFER); shelves and the Shelf Mushroom (R79).

#[test]
fn spec_4_4_5_logs_and_bamboo_block() {
  // Stripped logs are log forms; the logs tag covers them (L1796).
  let rows = [
    per_wood(&TREE_WOODS, |w| format!("{w} Log"), 2.0, 2.0),
    per_wood(&TREE_WOODS, |w| format!("Stripped {w} Log"), 2.0, 2.0),
  ]
  .concat();
  check_blocks("L1649", &rows);
  check_absent_blocks("L1649 (R75)", &[row("Block of Bamboo", 2.0, 2.0)]);
}

#[test]
fn spec_4_4_5_wood_stripped_wood_hyphae() {
  let rows = [
    per_wood(&TREE_WOODS, |w| format!("{w} Wood"), 2.0, 2.0),
    per_wood(&TREE_WOODS, |w| format!("Stripped {w} Wood"), 2.0, 2.0),
  ]
  .concat();
  check_blocks("L1649", &rows);
  check_absent_blocks(
    "L1649 (R75)",
    &[
      row("Crimson Hyphae", 2.0, 2.0),
      row("Warped Hyphae", 2.0, 2.0),
    ],
  );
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
  check_blocks(
    "L1650",
    &per_wood(&TREE_WOODS, |w| format!("{w} Planks"), 2.0, 3.0),
  );
  let absent = [
    per_wood(&OTHER_WOODS, |w| format!("{w} Planks"), 2.0, 3.0),
    vec![row("Bamboo Mosaic", 2.0, 3.0)],
  ]
  .concat();
  check_absent_blocks("L1650 (R75)", &absent);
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
  let absent = [
    forms(&OTHER_WOODS),
    vec![
      row("Bamboo Mosaic Slab", 2.0, 3.0),
      row("Bamboo Mosaic Stairs", 2.0, 3.0),
    ],
  ]
  .concat();
  check_absent_blocks("L1650 (R75)", &absent);
}

#[test]
fn spec_4_4_5_doors_and_trapdoors() {
  let rows = [
    per_wood(&ALL_WOODS, |w| format!("{w} Door"), 3.0, 3.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Trapdoor"), 3.0, 3.0),
  ]
  .concat();
  check_absent_blocks("L1650 (SHOULD, R76)", &rows);
}

#[test]
fn spec_4_4_5_pressure_plates_and_buttons() {
  let rows = [
    per_wood(&ALL_WOODS, |w| format!("{w} Pressure Plate"), 0.5, 0.5),
    per_wood(&ALL_WOODS, |w| format!("{w} Button"), 0.5, 0.5),
  ]
  .concat();
  check_absent_blocks("L1650, L1663, L1665 (SHOULD, R76)", &rows);
}

#[test]
fn spec_4_4_5_signs_and_hanging_signs() {
  let rows = [
    per_wood(&ALL_WOODS, |w| format!("{w} Sign"), 1.0, 1.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Wall Sign"), 1.0, 1.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Hanging Sign"), 1.0, 1.0),
    per_wood(&ALL_WOODS, |w| format!("{w} Wall Hanging Sign"), 1.0, 1.0),
  ]
  .concat();
  check_absent_blocks("L1650, L1667 (signs DEFER)", &rows);
}

#[test]
fn spec_4_4_5_shelves() {
  let rows = per_wood(&ALL_WOODS, |w| format!("{w} Shelf"), 2.0, 3.0);
  check_absent_blocks("L1650, L1669 (R76, R79)", &rows);
}

#[test]
fn spec_4_4_5_shelf_mushroom() {
  check_absent_blocks("L1669 (R79)", &[hard("Shelf Mushroom", 0.0)]);
}

#[test]
fn spec_4_4_5_wood_tag_counts() {
  // The spec's 48 logs and 13 planks count Bamboo, Crimson, and Warped.
  // v1 holds the ten tree woods (R75): four log forms each, which are
  // the "logs that burn 40" of L1788, and ten planks.
  let want_logs = 4 * TREE_WOODS.len();
  let want_planks = TREE_WOODS.len();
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
  assert!(bad.is_empty(), "L1646, L1788 (R75): {}", bad.join("; "));
}

#[test]
fn spec_4_4_5_fence_tag_count() {
  // The spec's 14 are 13 wooden fences and the Nether Brick Fence; v1
  // holds the ten tree-wood fences (R75).
  let fences = Content::get().tags.blocks(BlockTag::Fences).len();
  assert_eq!(fences, TREE_WOODS.len(), "L1661 (R75): tree-wood fences");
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
// for their ticks; items v1 leaves out are checked as absent: Bamboo
// forms (R75), doors, trapdoors, pressure plates, and buttons (SHOULD,
// R76), signs (DEFER), and the rest named in R79.

#[test]
fn spec_7_4_2_fuel_lava_coal_blaze() {
  check_fuel(
    "L2907-L2911",
    &[
      (by_kind(ItemKind::LavaBucket), 20000),
      (by_name("Block of Coal"), 16000),
      (by_kind(ItemKind::Coal), 1600),
      (by_kind(ItemKind::Charcoal), 1600),
    ],
  );
  check_absent_fuel(
    "L2909-L2910 (R79)",
    &[
      (by_name("Dried Kelp Block"), 4001),
      (by_name("Blaze Rod"), 2400),
    ],
  );
}

#[test]
fn spec_7_4_2_fuel_boats_and_hanging_signs() {
  // Boats are SHOULD (8.10.4, R79), the rafts Bamboo (R75), and hanging
  // signs DEFER, so the whole of both lines lies outside v1.
  let rows = [
    fuel(&TREE_WOODS, |w| format!("{w} Boat"), 1200),
    fuel(&TREE_WOODS, |w| format!("{w} Chest Boat"), 1200),
    vec![
      (by_name("Bamboo Raft"), 1200),
      (by_name("Bamboo Chest Raft"), 1200),
    ],
    fuel(&FUEL_WOODS, |w| format!("{w} Hanging Sign"), 800),
  ]
  .concat();
  check_absent_fuel("L2912-L2913 (R75, R79)", &rows);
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
  let absent = [
    fuel(&FUEL_WOODS, |w| format!("{w} Door"), 200),
    fuel(&FUEL_WOODS, |w| format!("{w} Sign"), 200),
    vec![(by_name("Wooden Spear"), 200)],
  ]
  .concat();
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
  let singles = ["Bookshelf", "Chest", "Crafting Table", "Ladder"];
  for name in singles {
    rows.push((by_name(name), 300));
  }
  rows.push((by_kind(ItemKind::Bow), 300));
  rows.push((by_name("Mangrove Roots"), 300));
  check_fuel("L2915-L2917", &rows);
  let mut absent = [
    fuel(&FUEL_WOODS, |w| format!("{w} Trapdoor"), 300),
    fuel(&FUEL_WOODS, |w| format!("{w} Pressure Plate"), 300),
    fuel(&FUEL_WOODS, |w| format!("{w} Shelf"), 300),
  ]
  .concat();
  let outside: [&str; 20] = [
    "Bamboo Planks",
    "Bamboo Fence",
    "Bamboo Fence Gate",
    "Bamboo Stairs",
    "Block of Bamboo",
    "Bamboo Mosaic",
    "Jukebox",
    "Lectern",
    "Loom",
    "Barrel",
    "Composter",
    "Note Block",
    "Daylight Detector",
    "Trapped Chest",
    "End Crystal",
    "Cartography Table",
    "Fletching Table",
    "Smithing Table",
    "Fishing Rod",
    "Crossbow",
  ];
  for name in outside {
    absent.push((by_name(name), 300));
  }
  check_absent_fuel("L2915-L2916 (R75, R76, R79)", &absent);
}

#[test]
fn spec_7_4_2_fuel_slabs_150() {
  check_fuel("L2918", &fuel(&TREE_WOODS, |w| format!("{w} Slab"), 150));
  check_absent_fuel(
    "L2918 (R75)",
    &[
      (by_name("Bamboo Slab"), 150),
      (by_name("Bamboo Mosaic Slab"), 150),
    ],
  );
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
  ];
  rows.extend(fuel(&COLOURS, |c| format!("{c} Wool"), 100));
  check_fuel("L2919-L2921", &rows);
  let mut absent =
    vec![(by_name("Azalea"), 100), (by_name("Flowering Azalea"), 100)];
  absent.extend(fuel(&FUEL_WOODS, |w| format!("{w} Button"), 100));
  check_absent_fuel("L2919-L2920 (R75, R76)", &absent);
}

#[test]
fn spec_7_4_2_fuel_carpets_slabs_50() {
  check_fuel("L2922", &fuel(&COLOURS, |c| format!("{c} Wool Carpet"), 67));
  // Wool slabs burn 50 (L2923); the wool stairs have no stated fuel value
  // and stay unfuelled (APPROX, content README).
  check_fuel("L2923", &fuel(&COLOURS, |c| format!("{c} Wool Slab"), 50));
  let absent = vec![(by_name("Bamboo"), 50), (by_name("Scaffolding"), 50)];
  check_absent_fuel("L2924 (R75)", &absent);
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
// MUST subset (`MobKind`, section 3.2); the other creatures are checked
// as absent: Rabbit, Squid, Bat, and Cave Spider are SHOULD, the rest
// DEFER (coverage, section 8).

#[test]
fn spec_8_3_1_passive_land_health() {
  check_mobs(
    "L3476-L3510",
    &[
      ("Pig", 10.0),
      ("Cow", 10.0),
      ("Sheep", 8.0),
      ("Chicken", 4.0),
    ],
  );
  check_absent_mobs(
    "L3476-L3510 (coverage 8.3)",
    &[
      ("Mooshroom", 10.0),
      ("Rabbit", 3.0),
      ("Skeleton Horse", 15.0),
      ("Zombie Horse", 25.0),
      ("Camel", 32.0),
      ("Armadillo", 12.0),
      ("Goat", 10.0),
      ("Cat", 10.0),
      ("Ocelot", 10.0),
      ("Wolf", 8.0),
      ("Fox", 10.0),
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
      ("Villager", 20.0),
      ("Wandering Trader", 20.0),
      ("Copper Golem", 12.0),
      ("Iron Golem", 100.0),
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
      ("Spider", 16.0),
    ],
  );
  check_absent_mobs(
    "L3527-L3551 (coverage 8.3)",
    &[
      ("Husk", 20.0),
      ("Drowned", 20.0),
      ("Zombie Villager", 20.0),
      ("Stray", 20.0),
      ("Bogged", 16.0),
      ("Parched", 16.0),
      ("Cave Spider", 12.0),
      ("Enderman", 40.0),
      ("Endermite", 8.0),
      ("Silverfish", 8.0),
      ("Witch", 26.0),
      ("Creaking", 1.0),
      ("Phantom", 20.0),
      ("Guardian", 30.0),
      ("Elder Guardian", 80.0),
      ("Breeze", 30.0),
      ("Shulker", 30.0),
      ("Vex", 14.0),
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
      ("Wither Skeleton", 20.0),
      ("Blaze", 20.0),
      ("Ghast", 10.0),
      ("Warden", 500.0),
    ],
  );
}

// Section 10.1, damage types (L4562-L4649).

#[test]
fn spec_10_1_1_damage_type_count() {
  // The game defines 51 (L4566); v1 holds the 23 types of its own
  // sources (section 3.2, coverage 10.1.1 to 10.1.3, R80).
  let count = DamageType::ALL.len();
  assert_eq!(count, 23, "L4566 (section 3.2): the v1 set of the 51");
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
      DamageType::InWall,
      DamageType::Cramming,
      DamageType::Drown,
      DamageType::Starve,
      DamageType::Freeze,
      DamageType::OnFire,
      DamageType::Magic,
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
