//! Spec checks for haiku_items, one test per numbered spec rule.
//!
//! Each test uses only the public API of haiku_items, haiku_content,
//! and haiku_core. It compares that API with the values of one rule in
//! cleanroom-game-description.md. A value that the public API cannot
//! reach is reported as a mismatch.
//!
//! The spec describes the whole game; v1 holds the scope's subset. A
//! catalog row outside v1 is checked as absent by name, citing the
//! decision that leaves it out, and a value that no v1 member holds
//! (enchanting, audio, DEFER stations) is named in a comment with its
//! decision instead (R6, R75, R76, R79, R82 in section 12 of
//! docs/architecture.md).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt::Debug;

use haiku_content::{
  ArmorMaterial, ArmorPiece, BlockKind, BlockStateId, Content, CookingKind,
  CookingStation, DyeColor, FoodDef, FoodKind, ItemDef, ItemKind, LeafType,
  MineralKind, MiningSpeed, OreKind, Recipe, RockKind, StatusEffect,
  ToolDef, ToolKind, ToolMaterial, WoodType,
};
use haiku_items::{ArmorStats, CraftingGrid, Furnace, ItemStack};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Float tolerance for test comparisons: largest allowed difference.
const TOL: f32 = 1e-4;

/// The 16 dye colours in spec order (L2798).
const DYES: [DyeColor; 16] = [
  DyeColor::White,
  DyeColor::Orange,
  DyeColor::Magenta,
  DyeColor::LightBlue,
  DyeColor::Yellow,
  DyeColor::Lime,
  DyeColor::Pink,
  DyeColor::Gray,
  DyeColor::LightGray,
  DyeColor::Cyan,
  DyeColor::Purple,
  DyeColor::Blue,
  DyeColor::Brown,
  DyeColor::Green,
  DyeColor::Red,
  DyeColor::Black,
];

/// The 12 leaf types of "any leaves" (L2935).
const LEAVES: [LeafType; 12] = [
  LeafType::Oak,
  LeafType::Spruce,
  LeafType::Birch,
  LeafType::Jungle,
  LeafType::Acacia,
  LeafType::Cherry,
  LeafType::DarkOak,
  LeafType::PaleOak,
  LeafType::Mangrove,
  LeafType::RedPoplar,
  LeafType::OrangePoplar,
  LeafType::YellowPoplar,
];

/// The 10 tree woods of "any burnable log" (L2936). The logs that burn
/// are the 40 tree-wood forms (L1788).
const WOODS: [WoodType; 10] = [
  WoodType::Oak,
  WoodType::Spruce,
  WoodType::Birch,
  WoodType::Jungle,
  WoodType::Acacia,
  WoodType::Cherry,
  WoodType::DarkOak,
  WoodType::PaleOak,
  WoodType::Mangrove,
  WoodType::Poplar,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An armor material row (L2563-L2570): spec line, material,
/// multiplier, defense per piece (0 when absent), total defense,
/// toughness per piece, knockback resistance per piece.
type ArmorRow = (u32, ArmorMaterial, u16, [u8; 4], u8, f32, f32);

/// A fuel row outside v1: spec line, decision, names, spec burn ticks.
type AbsentFuel = (u32, &'static str, Vec<String>, u32);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records one mismatch under its spec line.
fn note(miss: &mut Vec<String>, line: u32, text: &str) {
  miss.push(format!("L{line} {text}"));
}

/// Records a mismatch when two values differ.
fn check_eq<T: PartialEq + Debug>(
  miss: &mut Vec<String>,
  line: u32,
  what: &str,
  expected: T,
  actual: T,
) {
  if expected != actual {
    let text = format!("{what}: expected {expected:?}, got {actual:?}");
    note(miss, line, &text);
  }
}

/// Records a mismatch when two floats differ by more than `TOL`.
fn check_f32(
  miss: &mut Vec<String>,
  line: u32,
  what: &str,
  expected: f32,
  actual: f32,
) {
  if (expected - actual).abs() > TOL {
    let text = format!("{what}: expected {expected}, got {actual}");
    note(miss, line, &text);
  }
}

/// Fails the test, listing every recorded mismatch.
fn finish(miss: &[String]) {
  assert!(
    miss.is_empty(),
    "{} mismatch(es):\n{}",
    miss.len(),
    miss.join("\n")
  );
}

/// The definition of `kind`, when the catalog registers it.
fn item_def(c: &Content, kind: ItemKind) -> Option<&ItemDef> {
  let id = c.items.try_id(kind)?;
  Some(c.items.def(id))
}

/// A stack of `count` items of `kind`, when the catalog has the item.
fn stack(c: &Content, kind: ItemKind, count: u8) -> Option<ItemStack> {
  let id = c.items.try_id(kind)?;
  Some(ItemStack::new(id, count, c))
}

/// The tool values of a material tool, when the catalog has it.
fn tool_def(c: &Content, k: ToolKind, m: ToolMaterial) -> Option<ToolDef> {
  item_def(c, ItemKind::Tool(k, m))?.tool
}

/// The food values of `kind`, when the catalog has them.
fn food_of(c: &Content, kind: FoodKind) -> Option<&FoodDef> {
  item_def(c, ItemKind::Food(kind))?.food.as_ref()
}

/// Whether `food` carries `effect` with this chance and duration.
fn has_effect(
  food: &FoodDef,
  effect: StatusEffect,
  chance: f32,
  ticks: u32,
) -> bool {
  food.effects.iter().any(|e| {
    e.effect == effect
      && (e.chance - chance).abs() <= TOL
      && e.ticks == ticks
  })
}

/// The mining speed of `tool` on `state`; `None` is the empty hand.
fn mining(
  c: &Content,
  tool: Option<(ToolKind, ToolMaterial)>,
  state: BlockStateId,
) -> Option<MiningSpeed> {
  let Some((k, m)) = tool else {
    return Some(c.mining_speed(None, state));
  };
  let id = c.items.try_id(ItemKind::Tool(k, m))?;
  Some(c.mining_speed(Some(id), state))
}

/// Checks one smelting recipe: input, result, experience, and time.
fn smelt(
  c: &Content,
  miss: &mut Vec<String>,
  line: u32,
  input: ItemKind,
  result: ItemKind,
  xp: Option<f32>,
) {
  let what = format!("{input:?} -> {result:?}");
  let (Some(in_id), Some(out_id)) =
    (c.items.try_id(input), c.items.try_id(result))
  else {
    note(miss, line, &format!("{what}: item not registered"));
    return;
  };
  let Some(r) = c.cooking.find(CookingKind::Smelting, in_id) else {
    note(miss, line, &format!("{what}: no smelting recipe"));
    return;
  };
  check_eq(miss, line, &format!("{what} result"), out_id, r.result);
  if let Some(want) = xp {
    check_f32(miss, line, &format!("{what} xp"), want, r.xp);
  }
  check_eq(miss, line, &format!("{what} ticks"), 200u32, r.ticks);
}

/// Records a mismatch when `actual` exceeds the spec's whole-game count.
fn check_at_most(
  miss: &mut Vec<String>,
  line: u32,
  what: &str,
  bound: usize,
  actual: usize,
) {
  if actual > bound {
    let text = format!("{what}: at most {bound}, got {actual}");
    note(miss, line, &text);
  }
}

/// The snake_case form of an English name, as registry names use.
fn snake(name: &str) -> String {
  name.to_lowercase().replace(' ', "_").replace('\'', "")
}

/// Whether the catalog holds a block or an item called `name`, read as
/// an English display name or as a snake_case registry name.
fn held(c: &Content, name: &str) -> bool {
  let key = snake(name);
  c.items.by_name(&key).is_ok()
    || c.blocks.by_name(&key).is_ok()
    || c.items.all().iter().any(|d| d.display_name == name)
    || c.blocks.defs().iter().any(|d| d.display_name == name)
}

/// Records each of `names` that the catalog holds, although the
/// decision `why` leaves it outside v1 (no member, no row, R79).
fn check_absent(
  c: &Content,
  miss: &mut Vec<String>,
  line: u32,
  why: &str,
  names: &[String],
) {
  for name in names {
    if held(c, name) {
      let text = format!("{name}: outside v1 ({why}) but present");
      note(miss, line, &text);
    }
  }
}

/// Records each of `names` that the catalog lacks, for a row v1 keeps.
fn check_present(
  c: &Content,
  miss: &mut Vec<String>,
  line: u32,
  names: &[String],
) {
  for name in names {
    if !held(c, name) {
      let text = format!("{name}: in v1 but missing");
      note(miss, line, &text);
    }
  }
}

/// Owned copies of `names`, for `check_absent`.
fn names(names: &[&str]) -> Vec<String> {
  names.iter().map(|n| n.to_string()).collect()
}

/// The snake_case name `{stem}_{form}` for each stem.
fn forms(stems: &[&str], form: &str) -> Vec<String> {
  stems.iter().map(|s| format!("{s}_{form}")).collect()
}

/// Burn ticks that `fuel` gives when `station` takes it with `input`.
fn burn_of(
  c: &Content,
  station: CookingStation,
  fuel: ItemKind,
  input: ItemKind,
) -> Option<u32> {
  let mut f = Furnace::new(station);
  f.input = Some(stack(c, input, 1)?);
  f.fuel = Some(stack(c, fuel, 1)?);
  let tick = f.tick(c);
  assert_eq!(
    tick.lit,
    f.burn_total > 0,
    "a furnace is lit exactly when its fuel ignites"
  );
  Some(f.burn_total)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

/// Spec 6.2.1: durability, mining speed, and attack bonus per material.
#[test]
fn spec_6_2_1_tool_material_table() {
  let c = Content::get();
  let mut miss = Vec::new();
  // Line, material, durability, mining speed, attack damage bonus.
  let rows: [(u32, ToolMaterial, u16, f32, f32); 7] = [
    (2405, ToolMaterial::Wood, 59, 2.0, 0.0),
    (2406, ToolMaterial::Stone, 131, 4.0, 1.0),
    (2407, ToolMaterial::Copper, 190, 5.0, 1.0),
    (2408, ToolMaterial::Iron, 250, 6.0, 2.0),
    (2409, ToolMaterial::Diamond, 1561, 8.0, 3.0),
    (2410, ToolMaterial::Gold, 32, 12.0, 0.0),
    (2411, ToolMaterial::Netherite, 2031, 9.0, 4.0),
  ];
  let count = ToolMaterial::ALL.len();
  check_eq(&mut miss, 2401, "material count", 7, count);
  for (line, m, dur, speed, bonus) in rows {
    let name = m.name();
    let what = format!("{name} durability");
    check_eq(&mut miss, line, &what, dur, m.durability());
    let what = format!("{name} mining speed");
    check_f32(&mut miss, line, &what, speed, m.speed());
    let what = format!("{name} attack bonus");
    check_f32(&mut miss, line, &what, bonus, m.attack_bonus());
    for k in ToolKind::ALL {
      let what = format!("{name} {} item durability", k.name());
      match item_def(c, ItemKind::Tool(k, m)) {
        Some(def) => {
          check_eq(&mut miss, line, &what, dur, def.max_damage);
        }
        None => note(&mut miss, line, &format!("{what}: not registered")),
      }
    }
  }
  // L2403: no v1 member holds the last two columns, so they are not
  // checked (R82). Enchantability is omitted (R6): its only use,
  // enchanting, is out (section 1). Repair items have no v1 use: grid
  // repair is DEFER (7.2.4) and the anvil SHOULD (7.7, section 3.12).
  finish(&miss);
}

/// Spec 6.2.3: mining speed by block category, and durability per break.
#[test]
fn spec_6_2_3_mining_speed_rules() {
  let c = Content::get();
  let mut miss = Vec::new();
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
  let dirt = c.blocks.default_state(BlockKind::Dirt);
  let sand = c.blocks.default_state(BlockKind::Sand);
  let iron_ore = c.blocks.default_state(BlockKind::Ore(OreKind::Iron));
  let oak_log = c.blocks.default_state(BlockKind::Log(WoodType::Oak));
  let leaves = c.blocks.default_state(BlockKind::Leaves(LeafType::Oak));
  let wood_pick = Some((ToolKind::Pickaxe, ToolMaterial::Wood));
  let gold_pick = Some((ToolKind::Pickaxe, ToolMaterial::Gold));
  let dia_pick = Some((ToolKind::Pickaxe, ToolMaterial::Diamond));
  let iron_axe = Some((ToolKind::Axe, ToolMaterial::Iron));
  let stone_axe = Some((ToolKind::Axe, ToolMaterial::Stone));
  let dia_shovel = Some((ToolKind::Shovel, ToolMaterial::Diamond));
  let iron_shovel = Some((ToolKind::Shovel, ToolMaterial::Iron));
  let neth_hoe = Some((ToolKind::Hoe, ToolMaterial::Netherite));
  let copper_hoe = Some((ToolKind::Hoe, ToolMaterial::Copper));
  let hand = None;
  // Line, tool, block, expected speed, label.
  let cases = [
    (2428, wood_pick, stone, 2.0, "wood pickaxe on stone"),
    (2428, dia_pick, stone, 8.0, "diamond pickaxe on stone"),
    (2428, gold_pick, iron_ore, 12.0, "gold pickaxe on iron ore"),
    (2428, iron_axe, oak_log, 6.0, "iron axe on oak log"),
    (2428, dia_shovel, sand, 8.0, "diamond shovel on sand"),
    (2428, neth_hoe, leaves, 9.0, "netherite hoe on leaves"),
    (2428, dia_pick, oak_log, 1.0, "diamond pickaxe on oak log"),
    (2428, stone_axe, stone, 1.0, "stone axe on stone"),
    (2428, iron_shovel, stone, 1.0, "iron shovel on stone"),
    (2428, copper_hoe, dirt, 1.0, "copper hoe on dirt"),
    (2428, gold_pick, dirt, 1.0, "gold pickaxe on dirt"),
    (2427, hand, stone, 1.0, "empty hand on stone"),
    (2427, hand, dirt, 1.0, "empty hand on dirt"),
  ];
  for (line, tool, state, want, label) in cases {
    match mining(c, tool, state) {
      Some(ms) => check_f32(&mut miss, line, label, want, ms.speed),
      None => note(&mut miss, line, &format!("{label}: not registered")),
    }
  }
  // Harvest tier: gold is too weak for iron ore (L2416, L2428).
  if let Some(ms) = mining(c, wood_pick, stone) {
    let label = "wood pickaxe on stone drops";
    check_eq(&mut miss, 2428, label, true, ms.correct);
  }
  if let Some(ms) = mining(c, gold_pick, iron_ore) {
    let label = "gold pickaxe on iron ore drops";
    check_eq(&mut miss, 2428, label, false, ms.correct);
  }
  for m in ToolMaterial::ALL {
    for k in ToolKind::ALL {
      let want: u16 = if k == ToolKind::Sword { 2 } else { 1 };
      let label = format!("{} {} wear per block", m.name(), k.name());
      match tool_def(c, k, m) {
        Some(t) => {
          check_eq(&mut miss, 2429, &label, want, t.wear_per_block);
        }
        None => note(&mut miss, 2429, &format!("{label}: not registered")),
      }
    }
  }
  finish(&miss);
}

/// Spec 6.5.2: damage reduction by armor, toughness, and damage.
#[test]
fn spec_6_5_2_armor_formula() {
  let mut miss = Vec::new();
  // Line, total armor, toughness, incoming damage, damage after armor.
  let cases = [
    (2556, 0.0, 0.0, 10.0, 10.0),
    (2556, 20.0, 0.0, 10.0, 4.0),
    (2556, 20.0, 0.0, 100.0, 84.0),
    (2556, 30.0, 0.0, 2.0, 0.4),
    (2556, 20.0, 4.0, 6.0, 1.68),
    (2556, 20.0, 8.0, 10.0, 3.0),
    (2556, 10.0, 0.0, 1000.0, 920.0),
  ];
  for (line, armor, tough, dmg, want) in cases {
    let stats = ArmorStats {
      armor,
      toughness: tough,
      knockback_resistance: 0.0,
    };
    let label = format!("armor {armor} toughness {tough} damage {dmg}");
    check_f32(&mut miss, line, &label, want, stats.reduce(dmg));
  }
  // L2556: the separate protection cap (20 points, divisor 25) is step C
  // of 10.2.3 (L4682). It is built in ArmorStats::protection and
  // ArmorStats::protect (R335), and the tests of armor_stats.rs check it.
  finish(&miss);
}

/// Spec 6.5.3: armor defense, toughness, knockback, and durability.
#[test]
fn spec_6_5_3_armor_materials() {
  let c = Content::get();
  let mut miss = Vec::new();
  // Unit durability per piece, Helmet to Boots (L2559).
  let unit: [u16; 4] = [11, 16, 15, 13];
  for (i, p) in ArmorPiece::ALL.into_iter().enumerate() {
    let label = format!("{} unit durability", p.name());
    check_eq(&mut miss, 2559, &label, unit[i], p.unit_durability());
  }
  let rows: [ArmorRow; 8] = [
    (2563, ArmorMaterial::Leather, 5, [1, 3, 2, 1], 7, 0.0, 0.0),
    (2564, ArmorMaterial::Copper, 11, [2, 4, 3, 1], 10, 0.0, 0.0),
    (
      2565,
      ArmorMaterial::Chainmail,
      15,
      [2, 5, 4, 1],
      12,
      0.0,
      0.0,
    ),
    (2566, ArmorMaterial::Iron, 15, [2, 6, 5, 2], 15, 0.0, 0.0),
    (2567, ArmorMaterial::Golden, 7, [2, 5, 3, 1], 11, 0.0, 0.0),
    (2568, ArmorMaterial::Diamond, 33, [3, 8, 6, 3], 20, 2.0, 0.0),
    (
      2569,
      ArmorMaterial::TurtleShell,
      25,
      [2, 0, 0, 0],
      2,
      0.0,
      0.0,
    ),
    (
      2570,
      ArmorMaterial::Netherite,
      37,
      [3, 8, 6, 3],
      20,
      3.0,
      0.1,
    ),
  ];
  for (line, m, mult, def, total, tough, kb) in rows {
    let name = m.name();
    let label = format!("{name} multiplier");
    let made = m.def().durability_multiplier;
    check_eq(&mut miss, line, &label, mult, made);
    let mut sum: u8 = 0;
    for (i, p) in ArmorPiece::ALL.into_iter().enumerate() {
      let piece = p.name();
      let present = def[i] != 0;
      let label = format!("{name} {piece} present");
      check_eq(&mut miss, line, &label, present, m.has_piece(p));
      if !present {
        continue;
      }
      sum += def[i];
      let label = format!("{name} {piece} defense");
      check_eq(&mut miss, line, &label, def[i], m.defense(p));
      let want = unit[i] * mult;
      let label = format!("{name} {piece} durability");
      check_eq(&mut miss, 2559, &label, want, m.durability(p));
      match item_def(c, ItemKind::Armor(p, m)) {
        Some(d) => {
          check_eq(&mut miss, 2559, &label, want, d.max_damage);
        }
        None => note(&mut miss, 2559, &format!("{label}: not registered")),
      }
    }
    let label = format!("{name} total defense");
    check_eq(&mut miss, line, &label, total, sum);
    let label = format!("{name} toughness per piece");
    check_f32(&mut miss, line, &label, tough, m.toughness());
    let label = format!("{name} knockback per piece");
    check_f32(&mut miss, line, &label, kb, m.knockback_resistance());
  }
  // L2559: the Body (animal) unit durability 16 serves animal armor,
  // which is DEFER with the Body slot (6.5.1, 6.5.6): no fifth piece
  // and no animal armor item (R82).
  let pieces = ArmorPiece::ALL.len();
  check_eq(&mut miss, 2559, "armor pieces (no Body)", 4, pieces);
  let animal = names(&["Wolf Armor", "Leather Horse Armor"]);
  check_absent(c, &mut miss, 2559, "6.5.6 DEFER", &animal);
  // L2561: no v1 member holds the last three columns, so they are not
  // checked (R82): enchantability (R6), the repair item (grid repair
  // DEFER 7.2.4, anvil SHOULD 7.7), and the equip sound (audio is out,
  // section 1).
  finish(&miss);
}

/// Spec 6.8.3: nutrition, saturation, and the notes of the food table.
#[test]
fn spec_6_8_3_food_values() {
  let c = Content::get();
  let mut miss = Vec::new();
  // Food, nutrition, saturation modifier, saturation restored, always
  // edible. Row i of the table is spec line 2646 + i.
  let rows: [(FoodKind, u8, f32, f32, bool); 40] = [
    (FoodKind::Apple, 4, 0.3, 2.4, false),
    (FoodKind::BakedPotato, 5, 0.6, 6.0, false),
    (FoodKind::Beef, 3, 0.3, 1.8, false),
    (FoodKind::CookedBeef, 8, 0.8, 12.8, false),
    (FoodKind::Beetroot, 1, 0.6, 1.2, false),
    (FoodKind::BeetrootSoup, 6, 0.6, 7.2, false),
    (FoodKind::Bread, 5, 0.6, 6.0, false),
    (FoodKind::Carrot, 3, 0.6, 3.6, false),
    (FoodKind::Chicken, 2, 0.3, 1.2, false),
    (FoodKind::CookedChicken, 6, 0.6, 7.2, false),
    (FoodKind::ChorusFruit, 4, 0.3, 2.4, true),
    (FoodKind::Cod, 2, 0.1, 0.4, false),
    (FoodKind::CookedCod, 5, 0.6, 6.0, false),
    (FoodKind::Cookie, 2, 0.1, 0.4, false),
    (FoodKind::DriedKelp, 1, 0.3, 0.6, false),
    (FoodKind::EnchantedGoldenApple, 4, 1.2, 9.6, true),
    (FoodKind::GoldenApple, 4, 1.2, 9.6, true),
    (FoodKind::GoldenCarrot, 6, 1.2, 14.4, false),
    (FoodKind::HoneyBottle, 6, 0.1, 1.2, true),
    (FoodKind::MelonSlice, 2, 0.3, 1.2, false),
    (FoodKind::MushroomStew, 6, 0.6, 7.2, false),
    (FoodKind::Mutton, 2, 0.3, 1.2, false),
    (FoodKind::CookedMutton, 6, 0.8, 9.6, false),
    (FoodKind::PoisonousPotato, 2, 0.3, 1.2, false),
    (FoodKind::Porkchop, 3, 0.3, 1.8, false),
    (FoodKind::CookedPorkchop, 8, 0.8, 12.8, false),
    (FoodKind::Potato, 1, 0.3, 0.6, false),
    (FoodKind::Pufferfish, 1, 0.1, 0.2, false),
    (FoodKind::PumpkinPie, 8, 0.3, 4.8, false),
    (FoodKind::Rabbit, 3, 0.3, 1.8, false),
    (FoodKind::CookedRabbit, 5, 0.6, 6.0, false),
    (FoodKind::RabbitStew, 10, 0.6, 12.0, false),
    (FoodKind::RottenFlesh, 4, 0.1, 0.8, false),
    (FoodKind::Salmon, 2, 0.1, 0.4, false),
    (FoodKind::CookedSalmon, 6, 0.8, 9.6, false),
    (FoodKind::SpiderEye, 2, 0.8, 3.2, false),
    (FoodKind::SuspiciousStew, 6, 0.6, 7.2, true),
    (FoodKind::SweetBerries, 2, 0.1, 0.4, false),
    (FoodKind::GlowBerries, 2, 0.1, 0.4, false),
    (FoodKind::TropicalFish, 1, 0.1, 0.2, false),
  ];
  for (i, row) in rows.into_iter().enumerate() {
    let (kind, nut, sat, restored, always) = row;
    let line = 2646 + i as u32;
    let what = format!("{kind:?}");
    let Some(food) = food_of(c, kind) else {
      note(&mut miss, line, &format!("{what}: no food values"));
      continue;
    };
    let label = format!("{what} nutrition");
    check_eq(&mut miss, line, &label, nut, food.nutrition);
    let label = format!("{what} saturation modifier");
    check_f32(&mut miss, line, &label, sat, food.saturation_modifier);
    let made = 2.0 * f32::from(food.nutrition) * food.saturation_modifier;
    let label = format!("{what} saturation restored");
    check_f32(&mut miss, line, &label, restored, made);
    let label = format!("{what} always edible");
    check_eq(&mut miss, line, &label, always, food.always_edible);
  }
  // Effects in the notes (L2654, L2669, L2678, L2681).
  let effects = [
    (2654, FoodKind::Chicken, StatusEffect::Hunger, 0.3, 600),
    (
      2669,
      FoodKind::PoisonousPotato,
      StatusEffect::Poison,
      0.6,
      100,
    ),
    (2678, FoodKind::RottenFlesh, StatusEffect::Hunger, 0.8, 600),
    (2681, FoodKind::SpiderEye, StatusEffect::Poison, 1.0, 100),
  ];
  for (line, kind, effect, chance, ticks) in effects {
    match food_of(c, kind) {
      Some(food) if has_effect(food, effect, chance, ticks) => {}
      Some(_) => {
        let text = format!("{kind:?}: effect not as in the notes");
        note(&mut miss, line, &text);
      }
      None => note(&mut miss, line, &format!("{kind:?}: no food values")),
    }
  }
  // Eating time and what the eaten item leaves (L2651 to L2682).
  if let Some(food) = food_of(c, FoodKind::DriedKelp) {
    let label = "Dried Kelp eat ticks";
    check_eq(&mut miss, 2660, label, 16u32, food.eat_ticks);
  }
  if let Some(food) = food_of(c, FoodKind::HoneyBottle) {
    let label = "Honey Bottle eat ticks";
    check_eq(&mut miss, 2664, label, 40u32, food.eat_ticks);
    let label = "Honey Bottle clears poison";
    check_eq(&mut miss, 2664, label, true, food.clears_poison);
  }
  let leaves = [
    (2651, FoodKind::BeetrootSoup, ItemKind::Bowl),
    (2666, FoodKind::MushroomStew, ItemKind::Bowl),
    (2677, FoodKind::RabbitStew, ItemKind::Bowl),
    (2664, FoodKind::HoneyBottle, ItemKind::GlassBottle),
  ];
  for (line, kind, left) in leaves {
    if let Some(food) = food_of(c, kind) {
      let label = format!("{kind:?} leaves");
      check_eq(&mut miss, line, &label, Some(left), food.remainder);
    }
  }
  let stacks = [
    (2664, FoodKind::HoneyBottle, 16u8),
    (2666, FoodKind::MushroomStew, 1),
    (2677, FoodKind::RabbitStew, 1),
    (2682, FoodKind::SuspiciousStew, 1),
  ];
  for (line, kind, want) in stacks {
    if let Some(def) = item_def(c, ItemKind::Food(kind)) {
      let label = format!("{kind:?} stack size");
      check_eq(&mut miss, line, &label, want, def.max_stack);
    }
  }
  // L2656: the random teleport is DEFER (R30). The 1 s cooldown is the
  // 6.1.6 item cooldown: haiku_content data used by haiku_player's
  // eating (6.8.2), not a haiku_items rule, and the contract has no
  // member for it yet. Not checked here; R82 leaves it to those owners.
  finish(&miss);
}

/// Spec 7.2.1: grid sizes, recipe and cooking counts, and consume.
#[test]
fn spec_7_2_1_matching_rules() {
  let c = Content::get();
  let mut miss = Vec::new();
  let player = CraftingGrid::new(2).width;
  check_eq(&mut miss, 2805, "player grid width", 2u8, player);
  let table = CraftingGrid::new(3).width;
  check_eq(&mut miss, 2805, "crafting table width", 3u8, table);
  // L2806 counts the whole game's data files. v1 holds the scope's
  // subset, and its cooking table has one row per input group, so each
  // v1 count is checked as at most the spec count (R82).
  let mut shaped = 0usize;
  let mut shapeless = 0usize;
  let mut dyeing = 0usize;
  let mut copies = 0usize;
  let mut shields = 0usize;
  for r in c.recipes.all() {
    // No wildcard arm: transmuting, imbuing, and the other special recipes
    // are DEFER (7.2.4), so `Recipe` has no member for them, and a new one
    // stops this from compiling. Dyeing has its member since R565, the
    // copies of banners and the decoration of shields since R652.
    match r {
      Recipe::Shaped(s) => {
        shaped += 1;
        if s.width > 3 || s.height > 3 {
          note(&mut miss, 2807, "shaped pattern above 3 by 3");
        }
      }
      Recipe::Shapeless(s) => {
        shapeless += 1;
        if s.ingredients.is_empty() || s.ingredients.len() > 9 {
          note(&mut miss, 2808, "shapeless ingredients outside 1 to 9");
        }
      }
      Recipe::Dye(_) => dyeing += 1,
      Recipe::Arms(r) if r.copies() => copies += 1,
      Recipe::Arms(_) => shields += 1,
    }
  }
  check_eq(&mut miss, 2806, "banner duplication", 16, copies);
  check_eq(&mut miss, 2864, "shield decoration", 1, shields);
  check_at_most(&mut miss, 2806, "shaped recipes", 827, shaped);
  check_at_most(&mut miss, 2806, "shapeless recipes", 375, shapeless);
  // L2806 counts 6 dyeing recipes, and the elytra spec adds the Elytra's
  // ("New `recipe/elytra_dyed.json`"), so at most 7 (R565).
  check_at_most(&mut miss, 2806, "dyeing recipes", 7, dyeing);
  let mut smelting = 0usize;
  let mut blasting = 0usize;
  let mut smoking = 0usize;
  for r in c.cooking.all() {
    // No wildcard arm: campfire cooking is DEFER (7.4.4), so
    // `CookingKind` has no campfire member.
    match r.kind {
      CookingKind::Smelting => smelting += 1,
      CookingKind::Blasting => blasting += 1,
      CookingKind::Smoking => smoking += 1,
    }
  }
  check_at_most(&mut miss, 2806, "smelting recipes", 73, smelting);
  check_at_most(&mut miss, 2806, "blasting recipes", 25, blasting);
  // Every smoking input of L2941 is a v1 item with its own result.
  check_eq(&mut miss, 2806, "smoking recipes", 9, smoking);
  // The spec's parts (73 + 25 + 9 + 9) sum to 116, not its 107; the
  // bound takes the smaller figure (R82).
  let total = c.cooking.all().len();
  check_at_most(&mut miss, 2806, "cooking recipes total", 107, total);
  // The Smithing Table (7.5) is a v1 block now (L1747, L2833, R233), so it
  // is checked as present. The Stonecutter (7.3) is v1 since stage 1 of 7.3.
  // The Crafter of L2805 is a v1 block now (R244), so it is checked as
  // present; it uses the 3 by 3 grid checked above (L3281, inferred). The
  // Brewing Stand of L2806 is a v1 block now (R245), so it is checked as
  // present; its brewing (7.6) is built in R402.
  check_present(c, &mut miss, 2806, &names(&["Smithing Table"]));
  check_present(c, &mut miss, 2805, &names(&["Crafter"]));
  check_present(c, &mut miss, 2806, &names(&["Brewing Stand"]));
  let log = ItemKind::Block(BlockKind::Log(WoodType::Oak));
  let planks = ItemKind::Block(BlockKind::Planks(WoodType::Oak));
  match (stack(c, log, 3), c.items.try_id(planks)) {
    (Some(logs), Some(planks_id)) => {
      let mut grid = CraftingGrid::new(2);
      *grid.cell_mut(0) = Some(logs);
      match grid.find_match(c) {
        None => note(&mut miss, 2809, "three logs in a 2x2 grid: no match"),
        Some(m) => {
          let count = m.result.count;
          check_eq(&mut miss, 2809, "planks per craft", 4u8, count);
          let item = m.result.item;
          check_eq(&mut miss, 2809, "planks item", planks_id, item);
          let leftover = grid.consume(&m, c);
          let kept = leftover.len();
          check_eq(&mut miss, 2809, "logs leave no remainder", 0, kept);
          let left = grid.cell(0).map_or(0u8, |s| s.count);
          check_eq(&mut miss, 2809, "logs left after a craft", 2u8, left);
        }
      }
    }
    _ => note(&mut miss, 2809, "oak log or planks: not registered"),
  }
  finish(&miss);
}

/// Spec 7.4.2: fuel burn ticks, and the burn and cook behaviour.
#[test]
fn spec_7_4_2_fuel_burn_values() {
  let c = Content::get();
  let mut miss = Vec::new();
  let coal = ItemKind::Coal;
  let iron = ItemKind::RawIron;
  let lava = ItemKind::LavaBucket;
  // Blaze Rod (L2910) was absent under R79 and R197; R257 adds it.
  let blaze = ItemKind::BlazeRod;
  let potato = ItemKind::Food(FoodKind::Potato);
  let coal_block =
    ItemKind::Block(BlockKind::MineralBlock(MineralKind::Coal));
  let planks = ItemKind::Block(BlockKind::Planks(WoodType::Oak));
  let log = ItemKind::Block(BlockKind::Log(WoodType::Oak));
  let stripped = ItemKind::Block(BlockKind::StrippedLog(WoodType::Oak));
  let wood = ItemKind::Block(BlockKind::Wood(WoodType::Oak));
  let shelf = ItemKind::Block(BlockKind::Bookshelf);
  let chest = ItemKind::Block(BlockKind::Chest);
  let trapped = ItemKind::Block(BlockKind::TrappedChest);
  let table = ItemKind::Block(BlockKind::CraftingTable);
  let ladder = ItemKind::Block(BlockKind::Ladder);
  let fence = ItemKind::Block(BlockKind::Fence(WoodType::Oak));
  let gate = ItemKind::Block(BlockKind::FenceGate(WoodType::Oak));
  let stairs = ItemKind::Block(BlockKind::WoodStairs(WoodType::Oak));
  let roots = ItemKind::Block(BlockKind::MangroveRoots);
  let slab = ItemKind::Block(BlockKind::WoodSlab(WoodType::Oak));
  let sapling = ItemKind::Block(BlockKind::Sapling(WoodType::Oak));
  // The Mangrove Propagule is the Mangrove sapling (L1679).
  let propagule = ItemKind::Block(BlockKind::Sapling(WoodType::Mangrove));
  let dead = ItemKind::Block(BlockKind::DeadBush);
  let dry = ItemKind::Block(BlockKind::ShortDryGrass);
  let tall_dry = ItemKind::Block(BlockKind::TallDryGrass);
  let litter = ItemKind::Block(BlockKind::LeafLitter);
  let wood_tool = |k: ToolKind| ItemKind::Tool(k, ToolMaterial::Wood);
  let chest_boat = ItemKind::ChestBoat;
  // Line, label, item, burn ticks.
  let mut rows: Vec<(u32, String, ItemKind, u32)> = vec![
    (2907, "Lava Bucket".into(), lava, 20000),
    (2908, "Block of Coal".into(), coal_block, 16000),
    (2911, "Coal".into(), coal, 1600),
    (2911, "Charcoal".into(), ItemKind::Charcoal, 1600),
    (2914, "Wooden sword".into(), wood_tool(ToolKind::Sword), 200),
    (
      2914,
      "Wooden shovel".into(),
      wood_tool(ToolKind::Shovel),
      200,
    ),
    (
      2914,
      "Wooden pickaxe".into(),
      wood_tool(ToolKind::Pickaxe),
      200,
    ),
    (2914, "Wooden axe".into(), wood_tool(ToolKind::Axe), 200),
    (2914, "Wooden hoe".into(), wood_tool(ToolKind::Hoe), 200),
    (2915, "Oak planks".into(), planks, 300),
    (2915, "Oak log".into(), log, 300),
    (2915, "Oak stripped log".into(), stripped, 300),
    (2915, "Oak wood".into(), wood, 300),
    (2915, "Bookshelf".into(), shelf, 300),
    (2915, "Chest".into(), chest, 300),
    // R242: L2915 names chests, and the Trapped Chest is one of them.
    (2915, "Trapped chest".into(), trapped, 300),
    (2915, "Crafting table".into(), table, 300),
    (2915, "Ladder".into(), ladder, 300),
    (2915, "Oak fence".into(), fence, 300),
    (2915, "Oak fence gate".into(), gate, 300),
    (2915, "Oak stairs".into(), stairs, 300),
    (2912, "Oak boat".into(), ItemKind::Boat(WoodType::Oak), 1200),
    (2912, "Raft".into(), ItemKind::Boat(WoodType::Bamboo), 1200),
    // R568: the boats and the raft with a chest burn as the plain ones.
    (2912, "Oak chest boat".into(), chest_boat(WoodType::Oak), 1200),
    (2912, "Chest raft".into(), chest_boat(WoodType::Bamboo), 1200),
    (2916, "Bow".into(), ItemKind::Bow, 300),
    (2917, "Mangrove roots".into(), roots, 300),
    (2918, "Oak slab".into(), slab, 150),
    (2919, "Oak sapling".into(), sapling, 100),
    (2919, "Mangrove propagule".into(), propagule, 100),
    (2919, "Stick".into(), ItemKind::Stick, 100),
    (2919, "Dead bush".into(), dead, 100),
    (2919, "Short dry grass".into(), dry, 100),
    (2919, "Tall dry grass".into(), tall_dry, 100),
    (2919, "Leaf litter".into(), litter, 100),
    (2920, "Bowl".into(), ItemKind::Bowl, 100),
  ];
  // R301: the wooden buttons are v1 blocks (L2834), so they leave the
  // absent list below. L2920 burns each one for 100 ticks.
  for wood in WoodType::ALL {
    let kind = ItemKind::Block(BlockKind::WoodButton(wood));
    rows.push((2920, format!("{wood:?} button"), kind, 100));
  }
  // R302: the wooden pressure plates are v1 blocks (L2834), so they leave
  // the absent list below. L2915 burns each one for 300 ticks.
  for wood in WoodType::ALL {
    let kind = ItemKind::Block(BlockKind::WoodPressurePlate(wood));
    rows.push((2915, format!("{wood:?} pressure plate"), kind, 300));
  }
  // R372: the wooden doors are v1 blocks (L2914), so they leave the absent
  // list below. L2914 burns each one for 200 ticks. APPROX: all 13 woods.
  for wood in WoodType::ALL {
    let kind = ItemKind::Block(BlockKind::WoodDoor(wood));
    rows.push((2914, format!("{wood:?} door"), kind, 200));
  }
  // R373: the wooden trapdoors are v1 blocks (L2915), so they leave the
  // absent list below. L2915 burns each one for 300 ticks. APPROX: all 13
  // woods, as the pressure plates are.
  for wood in WoodType::ALL {
    let kind = ItemKind::Block(BlockKind::WoodTrapdoor(wood));
    rows.push((2915, format!("{wood:?} trapdoor"), kind, 300));
  }
  // R374: the signs are v1 blocks (L1667), so they leave the absent list
  // below. L2914 burns each sign for 200 ticks and L2913 each hanging sign
  // for 800 ticks. APPROX: all 13 woods, as the doors are.
  for wood in WoodType::ALL {
    let kind = ItemKind::Block(BlockKind::WoodSign(wood));
    rows.push((2914, format!("{wood:?} sign"), kind, 200));
  }
  for wood in WoodType::ALL {
    let kind = ItemKind::Block(BlockKind::WoodHangingSign(wood));
    rows.push((2913, format!("{wood:?} hanging sign"), kind, 800));
  }
  for col in DYES {
    let wool = ItemKind::Block(BlockKind::Wool(col));
    rows.push((2921, format!("{col:?} wool"), wool, 100));
    let carpet = ItemKind::Block(BlockKind::Carpet(col));
    rows.push((2922, format!("{col:?} carpet"), carpet, 67));
    let slab = ItemKind::Block(BlockKind::WoolSlab(col));
    rows.push((2923, format!("{col:?} wool slab"), slab, 50));
  }
  // Scaffolding burns 50 (L2924). It is a v1 block now (R230), so it
  // leaves the absent list below; Bamboo stays there.
  let scaffolding = ItemKind::Block(BlockKind::Scaffolding);
  rows.push((2924, "Scaffolding".into(), scaffolding, 50));
  // Composter burns 300 (L2915). It is a v1 block now (R231), so it leaves
  // the absent station list below.
  let composter = ItemKind::Block(BlockKind::Composter);
  rows.push((2915, "Composter".into(), composter, 300));
  // Bamboo planks, fence, fence gate, stairs, block, and mosaic (L2915).
  // The stripped block is APPROX: a stripped log form under the "stripped
  // logs" of L2915.
  let bamboo = [
    (BlockKind::Planks(WoodType::Bamboo), "Bamboo planks"),
    (BlockKind::Fence(WoodType::Bamboo), "Bamboo fence"),
    (BlockKind::FenceGate(WoodType::Bamboo), "Bamboo fence gate"),
    (BlockKind::WoodStairs(WoodType::Bamboo), "Bamboo stairs"),
    (BlockKind::Log(WoodType::Bamboo), "Block of Bamboo"),
    (BlockKind::StrippedLog(WoodType::Bamboo), "Stripped Bamboo Block"),
    (BlockKind::BambooMosaic, "Bamboo Mosaic"),
  ];
  for (kind, label) in bamboo {
    rows.push((2915, label.into(), ItemKind::Block(kind), 300));
  }
  // Bamboo slab and Bamboo Mosaic Slab burn 150 (L2918).
  let bamboo_slabs = [
    (BlockKind::WoodSlab(WoodType::Bamboo), "Bamboo slab"),
    (BlockKind::BambooMosaicSlab, "Bamboo Mosaic Slab"),
  ];
  for (kind, label) in bamboo_slabs {
    rows.push((2918, label.into(), ItemKind::Block(kind), 150));
  }
  for (line, label, kind, ticks) in rows {
    match item_def(c, kind) {
      Some(def) => {
        let what = format!("{label} fuel ticks");
        check_eq(&mut miss, line, &what, ticks, def.fuel_ticks);
      }
      None => note(&mut miss, line, &format!("{label}: not registered")),
    }
  }
  // Fuel rows with no v1 member are checked as absent; the ticks stay
  // for the value check once a SHOULD member is added (R79, R82).
  let tree: Vec<&str> = WOODS.iter().map(|w| w.name()).collect();
  let mut woods = tree.clone();
  woods.extend(["bamboo", "crimson", "warped"]);
  // The utility blocks of L1747 and L2833 that are v1 now (R233) leave this
  // list; they are checked as present after the loop below.
  // The Lectern leaves this list (R246): it is a v1 block, and L2915 gives
  // it 300 ticks, so it is checked as present below.
  // R306: the Daylight Detector is a v1 block (L2146, L2202) and burns 300
  // ticks (L2915), so it leaves this list and is checked as present below.
  let stations = names(&["End Crystal"]);
  // Dried Kelp Block (L2909) is a v1 block now (L1751; this task), so it
  // leaves this list: the R79 deferral covered the block, which is now
  // present. Its burn row (4001 ticks) is not added, so it is not checked.
  // The Blaze Rod (L2910) leaves this list: R257 adds it on the user's
  // request, so its burn is checked as present in the burns list below.
  let absent: Vec<AbsentFuel> = vec![
    // R554: the boats and the raft are built and checked as present
    // below. R568: so are the chest variants, which were listed here.
    (2914, "6.3.5 SHOULD, R79", names(&["Wooden Spear"]), 200),
    (2915, "R79", forms(&woods, "shelf"), 300),
    (2915, "R79", stations, 300),
    (2916, "R79", names(&["Fishing Rod", "Crossbow"]), 300),
    // Bamboo here is the stalk (L2046), not built.
    (2924, "R75, R79", names(&["Bamboo"]), 50),
  ];
  for (line, why, held_names, ticks) in absent {
    let why = format!("{why}; spec {ticks} ticks");
    check_absent(c, &mut miss, line, &why, &held_names);
  }
  // R233: these utility blocks are v1 now (L1747, L2833), so they are
  // checked as present here. L2915 burns each for 300 ticks (R572), which
  // the tests of haiku_content check.
  let utility = names(&[
    "Jukebox",
    "Loom",
    "Note Block",
    "Cartography Table",
    "Fletching Table",
  ]);
  check_present(c, &mut miss, 2915, &utility);
  // R246: the Lectern is a v1 block (L1747, L2833), and L2915 names it with
  // the 300-tick wooden blocks, so it is checked as present here.
  check_present(c, &mut miss, 2915, &names(&["Lectern"]));
  // R306: the Daylight Detector is a v1 block, and L2915 gives it 300 ticks.
  check_present(c, &mut miss, 2915, &names(&["Daylight Detector"]));
  // R301: the wooden buttons are v1 blocks (L2834, L2920), so they leave
  // the absent list above and are checked as present here.
  check_present(c, &mut miss, 2920, &forms(&woods, "button"));
  // R302: the wooden pressure plates are v1 blocks (L2834, L2915), so they
  // leave the absent list above and are checked as present here.
  check_present(c, &mut miss, 2915, &forms(&woods, "pressure_plate"));
  // R372: the wooden doors are v1 blocks (L2914), so they leave the absent
  // list above and are checked as present here.
  check_present(c, &mut miss, 2914, &forms(&woods, "door"));
  // R568: the boats and the raft with a chest are built (L2912), so they
  // leave the absent list above and are checked as present here.
  check_present(c, &mut miss, 2912, &forms(&tree, "chest_boat"));
  check_present(c, &mut miss, 2912, &names(&["Bamboo Chest Raft"]));
  let inert = [
    (ItemKind::Diamond, "Diamond"),
    (ItemKind::Food(FoodKind::Apple), "Apple"),
    (ItemKind::Block(BlockKind::Dirt), "Dirt"),
  ];
  for (kind, label) in inert {
    let what = format!("{label} burn value");
    match item_def(c, kind) {
      Some(def) => check_eq(&mut miss, 2926, &what, 0u32, def.fuel_ticks),
      None => note(&mut miss, 2926, &format!("{what}: not registered")),
    }
  }
  let burns = [
    (2898, CookingStation::Furnace, coal, iron, 1600),
    (2898, CookingStation::BlastFurnace, coal, iron, 800),
    (2898, CookingStation::Smoker, coal, potato, 800),
    (2907, CookingStation::Furnace, lava, iron, 20000),
    (2910, CookingStation::Furnace, blaze, iron, 2400),
  ];
  for (line, station, fuel, input, want) in burns {
    let label = format!("{station:?} burn ticks of {fuel:?}");
    match burn_of(c, station, fuel, input) {
      Some(got) => check_eq(&mut miss, line, &label, want, got),
      None => note(&mut miss, line, &format!("{label}: not registered")),
    }
  }
  // Coal in a standard furnace cooks 8 iron ingots (L2911).
  let mut f = Furnace::new(CookingStation::Furnace);
  f.input = stack(c, iron, 64);
  f.fuel = stack(c, coal, 1);
  let mut ticks = 0u32;
  loop {
    let t = f.tick(c);
    ticks += 1;
    if (!t.lit && f.fuel.is_none()) || ticks > 5000 {
      break;
    }
  }
  let cooked = f.output.as_ref().map_or(0u8, |s| s.count);
  check_eq(&mut miss, 2911, "iron cooked per coal", 8u8, cooked);
  finish(&miss);
}

/// Spec 7.4.3: the smelting recipes, their results, experience, time.
#[test]
fn spec_7_4_3_smelting_recipes() {
  let c = Content::get();
  let mut miss = Vec::new();
  let count = c
    .cooking
    .all()
    .iter()
    .filter(|r| r.kind == CookingKind::Smelting)
    .count();
  // The 73 are the whole game's data files; v1 has one row per input
  // group and leaves out the inputs below, so it holds at most 73
  // (R82). Each v1 input is checked one by one instead.
  check_at_most(&mut miss, 2928, "smelting recipe count", 73, count);
  // Ores, both surface and deepslate forms (L2932).
  let ores = [
    (OreKind::Iron, ItemKind::IronIngot, 0.7),
    (OreKind::Copper, ItemKind::CopperIngot, 0.7),
    (OreKind::Gold, ItemKind::GoldIngot, 1.0),
    (OreKind::Coal, ItemKind::Coal, 0.1),
    (OreKind::Lapis, ItemKind::LapisLazuli, 0.2),
    (OreKind::Redstone, ItemKind::Redstone, 0.7),
    (OreKind::Diamond, ItemKind::Diamond, 1.0),
    (OreKind::Emerald, ItemKind::Emerald, 1.0),
  ];
  for (ore, result, xp) in ores {
    let surface = ItemKind::Block(BlockKind::Ore(ore));
    let deep = ItemKind::Block(BlockKind::DeepslateOre(ore));
    smelt(c, &mut miss, 2932, surface, result, Some(xp));
    smelt(c, &mut miss, 2932, deep, result, Some(xp));
  }
  let raws = [
    (ItemKind::RawIron, ItemKind::IronIngot, 0.7),
    (ItemKind::RawCopper, ItemKind::CopperIngot, 0.7),
    (ItemKind::RawGold, ItemKind::GoldIngot, 1.0),
  ];
  for (raw, result, xp) in raws {
    smelt(c, &mut miss, 2932, raw, result, Some(xp));
  }
  // Nether Gold Ore (L1627) is a v1 block that smelts to Gold Ingot
  // (L2932). Nether Quartz Ore (L1636) and the Nether Quartz item were
  // absent under R75, and R255 lifts that. R400 adds the Quartz and the
  // Netherite Scrap rows (L2932) and the Wet Sponge row (L2935).
  let nether_gold = ItemKind::Block(BlockKind::NetherGoldOre);
  smelt(c, &mut miss, 2932, nether_gold, ItemKind::GoldIngot, Some(1.0));
  let quartz_ore = ItemKind::Block(BlockKind::NetherQuartzOre);
  smelt(c, &mut miss, 2932, quartz_ore, ItemKind::NetherQuartz, Some(0.2));
  let debris = ItemKind::Block(BlockKind::AncientDebris);
  smelt(c, &mut miss, 2932, debris, ItemKind::NetheriteScrap, Some(2.0));
  let wet = ItemKind::Block(BlockKind::WetSponge);
  let sponge = ItemKind::Block(BlockKind::Sponge);
  smelt(c, &mut miss, 2935, wet, sponge, Some(0.15));
  let held_blocks = names(&[
    "Nether Gold Ore",
    "Ancient Debris",
    "Nether Quartz Ore",
    "Nether Quartz",
  ]);
  check_present(c, &mut miss, 2932, &held_blocks);
  // The bare name "Quartz" (the smelting output, L2932) stays absent: the
  // v1 item is Nether Quartz (L1636), and no catalog member is "Quartz".
  let nether = names(&["Quartz"]);
  check_absent(c, &mut miss, 2932, "Nether, R75", &nether);
  // Gear to nuggets (L2933): copper, gold, and iron, with chainmail.
  let tools = [
    ToolKind::Pickaxe,
    ToolKind::Shovel,
    ToolKind::Axe,
    ToolKind::Hoe,
    ToolKind::Sword,
  ];
  for k in tools {
    let copper = ItemKind::Tool(k, ToolMaterial::Copper);
    let gold = ItemKind::Tool(k, ToolMaterial::Gold);
    let iron_tool = ItemKind::Tool(k, ToolMaterial::Iron);
    smelt(
      c,
      &mut miss,
      2933,
      copper,
      ItemKind::CopperNugget,
      Some(0.1),
    );
    smelt(c, &mut miss, 2933, gold, ItemKind::GoldNugget, Some(0.1));
    smelt(
      c,
      &mut miss,
      2933,
      iron_tool,
      ItemKind::IronNugget,
      Some(0.1),
    );
  }
  for p in ArmorPiece::ALL {
    let copper = ItemKind::Armor(p, ArmorMaterial::Copper);
    let gold = ItemKind::Armor(p, ArmorMaterial::Golden);
    let iron_armor = ItemKind::Armor(p, ArmorMaterial::Iron);
    let chain = ItemKind::Armor(p, ArmorMaterial::Chainmail);
    smelt(
      c,
      &mut miss,
      2933,
      copper,
      ItemKind::CopperNugget,
      Some(0.1),
    );
    smelt(c, &mut miss, 2933, gold, ItemKind::GoldNugget, Some(0.1));
    smelt(
      c,
      &mut miss,
      2933,
      iron_armor,
      ItemKind::IronNugget,
      Some(0.1),
    );
    smelt(c, &mut miss, 2933, chain, ItemKind::IronNugget, Some(0.1));
  }
  let spears = names(&["Copper Spear", "Golden Spear", "Iron Spear"]);
  check_absent(c, &mut miss, 2933, "6.3.5 SHOULD", &spears);
  let animal = names(&[
    "Copper Horse Armor",
    "Golden Horse Armor",
    "Iron Horse Armor",
    "Copper Nautilus Armor",
    "Golden Nautilus Armor",
    "Iron Nautilus Armor",
  ]);
  check_absent(c, &mut miss, 2933, "6.5.6 DEFER", &animal);
  // Food (L2934).
  let potato = ItemKind::Food(FoodKind::Potato);
  let baked = ItemKind::Food(FoodKind::BakedPotato);
  smelt(c, &mut miss, 2934, potato, baked, None);
  let cooked = [
    (FoodKind::Beef, FoodKind::CookedBeef),
    (FoodKind::Chicken, FoodKind::CookedChicken),
    (FoodKind::Cod, FoodKind::CookedCod),
    (FoodKind::Mutton, FoodKind::CookedMutton),
    (FoodKind::Porkchop, FoodKind::CookedPorkchop),
    (FoodKind::Rabbit, FoodKind::CookedRabbit),
    (FoodKind::Salmon, FoodKind::CookedSalmon),
  ];
  for (raw, done) in cooked {
    let input = ItemKind::Food(raw);
    let output = ItemKind::Food(done);
    smelt(c, &mut miss, 2934, input, output, Some(0.35));
  }
  let kelp = ItemKind::Block(BlockKind::Kelp);
  let dried = ItemKind::Food(FoodKind::DriedKelp);
  smelt(c, &mut miss, 2934, kelp, dried, Some(0.1));
  // Stone and blocks (L2935).
  let rock_pairs = [
    (RockKind::Cobblestone, RockKind::Stone),
    (RockKind::Stone, RockKind::SmoothStone),
    (RockKind::CobbledDeepslate, RockKind::Deepslate),
    (RockKind::Sandstone, RockKind::SmoothSandstone),
    (RockKind::QuartzBlock, RockKind::SmoothQuartz),
    (RockKind::RedSandstone, RockKind::SmoothRedSandstone),
    (RockKind::StoneBricks, RockKind::CrackedStoneBricks),
    (RockKind::DeepslateBricks, RockKind::CrackedDeepslateBricks),
    (RockKind::DeepslateTiles, RockKind::CrackedDeepslateTiles),
    (RockKind::Basalt, RockKind::SmoothBasalt),
    (RockKind::NetherBricks, RockKind::CrackedNetherBricks),
    (
      RockKind::PolishedBlackstoneBricks,
      RockKind::CrackedPolishedBlackstoneBricks,
    ),
  ];
  for (from, to) in rock_pairs {
    let input = ItemKind::Block(BlockKind::Rock(from));
    let output = ItemKind::Block(BlockKind::Rock(to));
    smelt(c, &mut miss, 2935, input, output, Some(0.1));
  }
  let sand = ItemKind::Block(BlockKind::Sand);
  let red_sand = ItemKind::Block(BlockKind::RedSand);
  let glass = ItemKind::Block(BlockKind::Glass);
  smelt(c, &mut miss, 2935, sand, glass, Some(0.1));
  smelt(c, &mut miss, 2935, red_sand, glass, Some(0.1));
  let clay = ItemKind::Block(BlockKind::Clay);
  let terracotta = ItemKind::Block(BlockKind::Terracotta);
  smelt(c, &mut miss, 2935, clay, terracotta, Some(0.35));
  for col in DYES {
    let input = ItemKind::Block(BlockKind::DyedTerracotta(col));
    let output = ItemKind::Block(BlockKind::GlazedTerracotta(col));
    smelt(c, &mut miss, 2935, input, output, Some(0.1));
  }
  let litter = ItemKind::Block(BlockKind::LeafLitter);
  for lt in LEAVES {
    let input = ItemKind::Block(BlockKind::Leaves(lt));
    smelt(c, &mut miss, 2935, input, litter, Some(0.1));
  }
  // Quartz Block (L1584), Basalt, and Smooth Basalt (L1582) are v1 blocks.
  let rock = names(&["Quartz Block", "Basalt", "Smooth Basalt"]);
  check_present(c, &mut miss, 2935, &rock);
  let quartz = names(&["Smooth Quartz Block"]);
  check_present(c, &mut miss, 2935, &quartz);
  // The brick blocks of L1581 and L1585 are v1 blocks. Nether Bricks and
  // Polished Blackstone Bricks smelt to their Cracked forms (L2935), which
  // the stone pairs above check.
  let bricks = names(&[
    "Nether Bricks",
    "Cracked Nether Bricks",
    "Polished Blackstone Bricks",
    "Cracked Polished Blackstone Bricks",
  ]);
  check_present(c, &mut miss, 2935, &bricks);
  // Sponge and Wet Sponge are v1 blocks now (L1751, L2310; this task), so
  // they are checked as present, not absent (R79 no longer applies). Their
  // furnace row (Wet Sponge gives Sponge, L2935) stays outside v1 because
  // it is the drying mechanic, so no smelting is checked here.
  for name in ["Sponge", "Wet Sponge"] {
    if !held(c, name) {
      note(&mut miss, 1751, &format!("{name} missing"));
    }
  }
  // Items (L2936).
  let clay_ball = ItemKind::ClayBall;
  smelt(c, &mut miss, 2936, clay_ball, ItemKind::Brick, Some(0.3));
  let charcoal = ItemKind::Charcoal;
  for w in WOODS {
    let input = ItemKind::Block(BlockKind::Log(w));
    smelt(c, &mut miss, 2936, input, charcoal, Some(0.15));
  }
  let cactus = ItemKind::Block(BlockKind::Cactus);
  let green = ItemKind::Dye(DyeColor::Green);
  smelt(c, &mut miss, 2936, cactus, green, Some(1.0));
  // Sea Pickle gives Lime Dye (0.1) (L2936). It was absent under R80 and is
  // a v1 block now (R238), so its smelting row is checked here, not absent.
  let pickle = ItemKind::Block(BlockKind::SeaPickle);
  let lime = ItemKind::Dye(DyeColor::Lime);
  smelt(c, &mut miss, 2936, pickle, lime, Some(0.1));
  // Netherrack (L1582) is a v1 block; Nether Brick stays absent.
  check_present(c, &mut miss, 2936, &names(&["Netherrack"]));
  let nether = names(&["Nether Brick"]);
  check_absent(c, &mut miss, 2936, "Nether, R75", &nether);
  // The Resin Clump is a v1 block now (R225), and the Resin Brick is an
  // item since R566, as the Resin trim material (L2620), so it is checked
  // as present, not absent (R75 no longer applies). Its smelting row
  // (L2936) stays a gap, so no smelting is checked here.
  check_present(c, &mut miss, 2936, &names(&["Resin Brick"]));
  // Chorus Fruit is a v1 food (R30), but Popped Chorus Fruit is an End
  // material (out, section 1), so the fruit has no smelting row (R82).
  let popped = names(&["Popped Chorus Fruit"]);
  check_absent(c, &mut miss, 2936, "End, R82", &popped);
  if let Some(id) = c.items.try_id(ItemKind::Food(FoodKind::ChorusFruit)) {
    if c.cooking.find(CookingKind::Smelting, id).is_some() {
      note(&mut miss, 2936, "Chorus Fruit: smelting row to no v1 item");
    }
  }
  // Furnace cook time is 200 ticks for smelting (L2930).
  let mut f = Furnace::new(CookingStation::Furnace);
  f.input = stack(c, ItemKind::RawIron, 1);
  let cook_ticks = f.cook_total(c);
  check_eq(&mut miss, 2930, "furnace cook ticks", 200u32, cook_ticks);
  finish(&miss);
}
