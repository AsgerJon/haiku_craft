//! AnvilPlan: what one anvil operation gives and costs (Spec 7.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, Content, ItemKind, ItemTag, ToolMaterial,
};

use crate::item_stack::ITEM_NAME_CHARS;
use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Durability one unit of repair material restores: a quarter of the
/// maximum (Spec 7.7.1, L2991).
const REPAIR_DIVISOR: u32 = 4;

/// Share of the maximum durability two combined items gain, in percent
/// (Spec 7.7.1, L2992).
const COMBINE_PERCENT: u32 = 12;

/// Cost of one unit of repair material (Spec 7.7.1, L2991).
const REPAIR_COST: u32 = 1;

/// Cost of combining two items of the same kind (Spec 7.7.1, L2992).
const COMBINE_COST: u32 = 2;

/// Cost of setting a different name, and of clearing one (Spec 7.7.1,
/// L2994).
const RENAME_COST: u32 = 1;

/// Cost at which an operation is too expensive (Spec 7.7.3, L3056). The
/// game is not creative in this build, so the limit always applies.
pub const TOO_EXPENSIVE: u32 = 40;

/// Cost of an enchantment merge into a stack of more than one item
/// (Spec 7.7.1, L2993).
const STACK_ENCHANT_COST: u32 = 40;

/// Divisor of the per-enchantment cost when the right item is an
/// enchanted book, rounded down and at least 1 (Spec 7.7.1, L2993).
const BOOK_DIVISOR: u32 = 2;

/// Cost of each enchantment that conflicts with one already on the target
/// (Spec 7.7.1, L2993).
const CONFLICT_COST: u32 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of one anvil operation: its cost in levels, the result
/// stack when one is offered, and how many units of the right slot it
/// uses (Spec 7.7.2, 7.7.3).
#[derive(Clone, Debug, PartialEq)]
pub struct AnvilPlan {
  cost: u32,
  result: Option<ItemStack>,
  right_used: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AnvilPlan {
  /// The cost in levels (Spec 7.7.2). Shown even when nothing is offered,
  /// so "Too Expensive!" can show at 40 or more (L5526).
  pub fn cost(&self) -> u32 {
    self.cost
  }

  /// The result stack, or `None` when the cost is 0, the operation
  /// changed nothing, or the cost is `TOO_EXPENSIVE` or more (Spec
  /// 7.7.3).
  pub fn result(&self) -> Option<&ItemStack> {
    self.result.as_ref()
  }

  /// Units of the right slot a take consumes: the repair material
  /// units used, or the whole right item when it is combined or is a
  /// book (Spec 7.7.3, L3058).
  pub fn right_used(&self) -> u8 {
    self.right_used
  }
}

/// Plans the anvil operation on `left` (the item worked on), `right` (the
/// right slot, when filled), and `name` (the name box, as it reads with
/// the item's own name when untouched; empty clears a name). Returns
/// `None` when nothing is offered at all: the left item takes no operation,
/// or the right item is no operand (Spec 7.7.3, L3057).
///
/// # Panics
///
/// When `name` is longer than `ITEM_NAME_CHARS` characters (L5526).
pub fn plan_anvil(
  left: &ItemStack,
  right: Option<&ItemStack>,
  name: &str,
  c: &Content,
) -> Option<AnvilPlan> {
  assert!(
    name.chars().count() <= ITEM_NAME_CHARS,
    "an anvil name holds at most {ITEM_NAME_CHARS} characters (L5526)"
  );
  // R535 (design 10.4): issued armour cannot be repaired, combined,
  // renamed or enchanted. The anvil answers that the work is too
  // expensive, whichever slot holds the piece.
  if left.is_issued_armour(c) || right.is_some_and(|r| r.is_issued_armour(c))
  {
    return Some(AnvilPlan {
      cost: TOO_EXPENSIVE,
      result: None,
      right_used: 0,
    });
  }
  let def = left.def(c);
  let damageable = def.max_damage > 0;
  let takes = left.takes_enchants(c) || def.kind == ItemKind::EnchantedBook;
  if !takes && !damageable {
    return None;
  }
  let max = u32::from(def.max_damage);
  let mut out = left.clone();
  let mut cost = left.prior_work;
  let mut right_used = 0u8;
  let mut operated = false;
  if let Some(r) = right {
    let rdef = r.def(c);
    cost = cost.saturating_add(r.prior_work);
    if damageable && repair_matches(def.kind, rdef.kind, c) {
      let units = repair(&mut out, r.count, max);
      if units > 0 {
        cost = cost.saturating_add(u32::from(units) * REPAIR_COST);
        right_used = units;
        operated = true;
      }
    } else if damageable && r.item == left.item {
      combine(&mut out, r, max);
      cost = cost.saturating_add(COMBINE_COST);
      right_used = r.count;
      operated = true;
    } else if rdef.kind != ItemKind::EnchantedBook {
      return None;
    }
    let (added, merged) = merge(&mut out, r, left, c);
    cost = cost.saturating_add(added);
    if merged {
      operated = true;
    }
    if rdef.kind == ItemKind::EnchantedBook {
      right_used = r.count;
    }
  }
  // APPROX: a blank box on an unnamed item is no change, so only clearing
  // an existing name costs the level (L2994 names the blank case only).
  // An unnamed item (`name` None) reads as a blank box, the spec's blank
  // case (L2994), so the "" default is intended and not a masked error.
  let renamed = name != left.name.as_deref().unwrap_or("");
  if renamed {
    cost = cost.saturating_add(RENAME_COST);
    out.name = if name.is_empty() {
      None
    } else {
      Some(name.to_string())
    };
  }
  let changed = out.damage != left.damage
    || out.enchants != left.enchants
    || out.name != left.name;
  if !changed {
    return None;
  }
  let pure_rename = renamed && !operated;
  if pure_rename && cost >= TOO_EXPENSIVE {
    cost = TOO_EXPENSIVE - 1;
  }
  let result = if cost == 0 || cost >= TOO_EXPENSIVE {
    None
  } else {
    if !pure_rename {
      let larger = left.prior_work.max(right.map_or(0, |r| r.prior_work));
      out.prior_work = larger.saturating_mul(2).saturating_add(1);
    }
    Some(out)
  };
  Some(AnvilPlan {
    cost,
    result,
    right_used,
  })
}

/// Whether `material` repairs an item of `kind` at an anvil (Spec 6.2.1
/// table, L2403; the armour table, L2561; Elytra, L2587; 7.7.1, L2991).
/// Spear, horse
/// armour, nautilus armour, mace, and the other repairable items are not
/// in the catalog, so they are gaps (R401).
fn repair_matches(kind: ItemKind, material: ItemKind, c: &Content) -> bool {
  let id = c.items.id(material);
  match kind {
    ItemKind::Tool(_, ToolMaterial::Wood) | ItemKind::Shield => {
      c.tags.item_has(ItemTag::Planks, id)
    }
    ItemKind::Tool(_, ToolMaterial::Stone) => {
      c.tags.item_has(ItemTag::StoneToolMaterials, id)
    }
    ItemKind::Tool(_, ToolMaterial::Copper)
    | ItemKind::Armor(_, ArmorMaterial::Copper) => {
      material == ItemKind::CopperIngot
    }
    ItemKind::Tool(_, ToolMaterial::Iron)
    | ItemKind::Armor(_, ArmorMaterial::Iron)
    | ItemKind::Armor(_, ArmorMaterial::Chainmail) => {
      material == ItemKind::IronIngot
    }
    ItemKind::Tool(_, ToolMaterial::Gold)
    | ItemKind::Armor(_, ArmorMaterial::Golden) => {
      material == ItemKind::GoldIngot
    }
    ItemKind::Tool(_, ToolMaterial::Diamond)
    | ItemKind::Armor(_, ArmorMaterial::Diamond) => {
      material == ItemKind::Diamond
    }
    ItemKind::Tool(_, ToolMaterial::Netherite)
    | ItemKind::Armor(_, ArmorMaterial::Netherite) => {
      material == ItemKind::NetheriteIngot
    }
    ItemKind::Armor(_, ArmorMaterial::Leather) => {
      material == ItemKind::Leather
    }
    ItemKind::Armor(_, ArmorMaterial::TurtleShell) => {
      material == ItemKind::TurtleScute
    }
    ItemKind::Elytra => material == ItemKind::PhantomMembrane,
    _ => false,
  }
}

/// Restores `out` by one quarter of `max` per unit of up to `count`
/// units, stopping at full durability, and returns the units used.
/// APPROX: the quarter rounds down, as the spec gives no rounding (L2991).
fn repair(out: &mut ItemStack, count: u8, max: u32) -> u8 {
  // Every durable item has at least 4 durability, so the quarter is at
  // least 1 and each unit restores something while the item is damaged.
  let per = (max / REPAIR_DIVISOR).max(1);
  let mut units = 0u8;
  while units < count && out.damage > 0 {
    let restored = per.min(u32::from(out.damage));
    out.damage = out.damage.saturating_sub(
      u16::try_from(restored).expect("the restore is at most the damage"),
    );
    units += 1;
  }
  units
}

/// Combines `out` with `r`: the remaining durability of both plus 12
/// percent of the maximum, capped at the maximum (Spec 7.7.1, L2992).
/// APPROX: the 12 percent rounds down, as the spec gives no rounding.
fn combine(out: &mut ItemStack, r: &ItemStack, max: u32) {
  let left_left = max.saturating_sub(u32::from(out.damage));
  let right_left = max.saturating_sub(u32::from(r.damage));
  let bonus = max * COMBINE_PERCENT / 100;
  let remaining = left_left.saturating_add(right_left).saturating_add(bonus);
  let remaining = remaining.min(max);
  let damage = max - remaining;
  out.damage = u16::try_from(damage).expect("damage is below the maximum");
}

/// Merges the enchantments of `r` into `out` (Spec 7.7.1, L2993) and
/// returns the cost added and whether any enchantment merged. An
/// enchantment is skipped when the target cannot take it (an enchanted
/// book takes any that does not conflict) or when it conflicts with one
/// on the target, which adds `CONFLICT_COST`.
fn merge(
  out: &mut ItemStack,
  r: &ItemStack,
  left: &ItemStack,
  c: &Content,
) -> (u32, bool) {
  let book = r.def(c).kind == ItemKind::EnchantedBook;
  let left_book = left.def(c).kind == ItemKind::EnchantedBook;
  let mut added = 0u32;
  let mut merged = false;
  for &(e, lvl) in &r.enchants {
    if !left_book && !e.applies_to(left.def(c).kind) {
      continue;
    }
    let clash = out
      .enchants
      .iter()
      .any(|&(x, _)| x != e && x.conflicts_with(e));
    if clash {
      added += CONFLICT_COST;
      continue;
    }
    let existing = out.level_of(e);
    let level = if existing == lvl {
      lvl.saturating_add(1).min(e.max_level())
    } else {
      existing.max(lvl)
    };
    match out.enchants.iter_mut().find(|(x, _)| *x == e) {
      Some(slot) => slot.1 = level,
      None => out.enchants.push((e, level)),
    }
    let per = u32::from(e.anvil_cost()) * u32::from(level);
    added += if book {
      (per / BOOK_DIVISOR).max(1)
    } else {
      per
    };
    merged = true;
  }
  if merged && left.count > 1 {
    added = STACK_ENCHANT_COST;
  }
  (added, merged)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Enchantment, ToolKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn iron_pickaxe(c: &Content) -> ItemStack {
    ItemStack::of(
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
      1,
      c,
    )
  }

  fn iron_sword(c: &Content) -> ItemStack {
    ItemStack::of(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 1, c)
  }

  fn damaged(mut s: ItemStack, damage: u16) -> ItemStack {
    s.damage = damage;
    s
  }

  #[test]
  fn r401_a_repair_material_restores_a_quarter_per_unit() {
    let c = content();
    let left = damaged(iron_pickaxe(c), 200);
    let material = ItemStack::of(ItemKind::IronIngot, 2, c);
    let plan = plan_anvil(&left, Some(&material), "", c).expect("planned");
    let result = plan.result().expect("a repair is offered");
    // Iron durability 250, a quarter is 62: 200 less 2 x 62 is 76.
    assert_eq!(result.damage, 76);
    assert_eq!(plan.right_used(), 2, "two units are consumed");
    assert_eq!(plan.cost(), 2, "one level a unit (L2991)");
  }

  #[test]
  fn r401_a_repair_stops_at_full_and_uses_only_the_units_needed() {
    let c = content();
    let left = damaged(iron_pickaxe(c), 10);
    let material = ItemStack::of(ItemKind::IronIngot, 3, c);
    let plan = plan_anvil(&left, Some(&material), "", c).expect("planned");
    assert_eq!(plan.result().expect("offered").damage, 0);
    assert_eq!(plan.right_used(), 1, "one unit restores the 10 lost");
    assert_eq!(plan.cost(), 1);
  }

  #[test]
  fn r401_a_repair_needs_its_own_material() {
    let c = content();
    let left = damaged(iron_pickaxe(c), 200);
    let wrong = ItemStack::of(ItemKind::GoldIngot, 2, c);
    assert_eq!(plan_anvil(&left, Some(&wrong), "", c), None);
  }

  #[test]
  fn r401_combining_adds_twelve_percent_and_costs_two() {
    let c = content();
    let a = damaged(iron_pickaxe(c), 100);
    let b = damaged(iron_pickaxe(c), 100);
    let plan = plan_anvil(&a, Some(&b), "", c).expect("planned");
    // Remaining 150 + 150 + 12 percent of 250 (30), capped at 250.
    assert_eq!(plan.result().expect("offered").damage, 0);
    assert_eq!(plan.cost(), 2, "combining costs 2 (L2992)");
    assert_eq!(plan.right_used(), 1, "the whole item is used");
  }

  #[test]
  fn r401_a_rename_sets_the_name_and_costs_one_level() {
    let c = content();
    let left = iron_sword(c);
    let plan = plan_anvil(&left, None, "Blade", c).expect("planned");
    let result = plan.result().expect("a rename is offered");
    assert_eq!(result.name.as_deref(), Some("Blade"));
    assert_eq!(plan.cost(), 1, "a different name costs 1 (L2994)");
    assert_eq!(result.prior_work, 0, "a pure rename keeps prior work");
  }

  #[test]
  fn r401_clearing_a_name_costs_one_and_removes_the_name() {
    let c = content();
    let mut left = iron_sword(c);
    left.name = Some("Old".to_string());
    let plan = plan_anvil(&left, None, "", c).expect("planned");
    assert_eq!(plan.result().expect("offered").name, None);
    assert_eq!(plan.cost(), 1, "a blank name also costs 1 (L2994)");
  }

  #[test]
  fn r401_the_same_name_changes_nothing() {
    let c = content();
    let mut left = iron_sword(c);
    left.name = Some("Old".to_string());
    assert_eq!(plan_anvil(&left, None, "Old", c), None);
  }

  #[test]
  fn r401_a_rename_keeps_prior_work_and_an_operation_doubles_it() {
    let c = content();
    let mut left = iron_sword(c);
    left.prior_work = 3;
    let renamed = plan_anvil(&left, None, "New", c).expect("planned");
    assert_eq!(renamed.cost(), 4, "prior 3 plus the rename 1");
    assert_eq!(renamed.result().expect("offered").prior_work, 3);
    let material = ItemStack::of(ItemKind::IronIngot, 1, c);
    let damaged_left = damaged(left, 100);
    let repaired =
      plan_anvil(&damaged_left, Some(&material), "", c).expect("planned");
    assert_eq!(repaired.cost(), 4, "prior 3 plus the repair 1");
    assert_eq!(
      repaired.result().expect("offered").prior_work,
      7,
      "2 x 3 + 1 (L3052)"
    );
  }

  #[test]
  fn r401_a_book_merges_at_half_cost_and_is_used_whole() {
    let c = content();
    let left = iron_sword(c);
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c)
      .with_enchants(vec![(Enchantment::Sharpness, 2)], c);
    let plan = plan_anvil(&left, Some(&book), "", c).expect("planned");
    let result = plan.result().expect("offered");
    assert_eq!(result.level_of(Enchantment::Sharpness), 2);
    // Sharpness anvil cost 1, level 2: 2, halved to 1 for a book.
    assert_eq!(plan.cost(), 1);
    assert_eq!(plan.right_used(), 1);
  }

  #[test]
  fn r401_a_matching_enchantment_gains_a_level_and_costs_its_final_level() {
    let c = content();
    let a = iron_sword(c)
      .with_enchants(vec![(Enchantment::Sharpness, 1)], c);
    let b = a.clone();
    let plan = plan_anvil(&a, Some(&b), "", c).expect("planned");
    let result = plan.result().expect("offered");
    assert_eq!(result.level_of(Enchantment::Sharpness), 2);
    // Combine 2, then Sharpness (anvil cost 1) at final level 2.
    assert_eq!(plan.cost(), 4);
  }

  #[test]
  fn r401_a_conflicting_enchantment_is_skipped_and_adds_one() {
    let c = content();
    let left = iron_sword(c)
      .with_enchants(vec![(Enchantment::Sharpness, 1)], c);
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c).with_enchants(
      vec![(Enchantment::Smite, 1), (Enchantment::Unbreaking, 1)],
      c,
    );
    let plan = plan_anvil(&left, Some(&book), "", c).expect("planned");
    let result = plan.result().expect("offered");
    assert_eq!(result.level_of(Enchantment::Smite), 0, "skipped");
    assert_eq!(result.level_of(Enchantment::Unbreaking), 1);
    // Smite conflicts (1), then Unbreaking anvil 2 at level 1, halved (1).
    assert_eq!(plan.cost(), 2);
  }

  #[test]
  fn r401_forty_is_too_expensive_and_a_rename_at_forty_is_39() {
    let c = content();
    let mut heavy = iron_sword(c);
    heavy.prior_work = 39;
    let repair_material = ItemStack::of(ItemKind::IronIngot, 1, c);
    let damaged_heavy = damaged(heavy.clone(), 100);
    let expensive =
      plan_anvil(&damaged_heavy, Some(&repair_material), "", c)
        .expect("planned");
    assert_eq!(expensive.cost(), 40);
    assert_eq!(expensive.result(), None, "40 or more is too expensive");
    let renamed = plan_anvil(&heavy, None, "Big", c).expect("planned");
    assert_eq!(renamed.cost(), 39, "a pure rename at 40 becomes 39");
    assert!(renamed.result().is_some());
  }

  #[test]
  fn r401_a_wrong_right_item_gives_no_plan() {
    let c = content();
    let left = damaged(iron_sword(c), 50);
    let coal = ItemStack::of(ItemKind::Coal, 1, c);
    assert_eq!(plan_anvil(&left, Some(&coal), "", c), None);
  }

  #[test]
  fn r401_an_item_that_takes_nothing_gives_no_plan() {
    let c = content();
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert_eq!(plan_anvil(&stick, None, "Name", c), None);
  }

  fn diamond_helmet(c: &Content) -> ItemStack {
    use haiku_content::{ArmorMaterial, ArmorPiece};
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    ItemStack::of(kind, 1, c)
  }

  #[test]
  fn r535_issued_armour_is_too_expensive_for_every_operation() {
    let c = content();
    let worn = damaged(diamond_helmet(c).with_issued(), 100);
    let ingot = ItemStack::of(ItemKind::Diamond, 4, c);
    let twin = worn.clone();
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c).with_enchants(
      vec![(Enchantment::Protection, 4)],
      c,
    );
    let cases = [
      (worn.clone(), Some(ingot), ""),
      (worn.clone(), Some(twin), ""),
      (worn.clone(), Some(book.clone()), ""),
      (worn.clone(), None, "Renamed"),
      (diamond_helmet(c), Some(worn.clone()), ""),
    ];
    for (left, right, name) in cases {
      let plan = plan_anvil(&left, right.as_ref(), name, c)
        .expect("the anvil answers");
      assert_eq!(plan.cost(), TOO_EXPENSIVE);
      assert!(plan.result().is_none());
      assert_eq!(plan.right_used(), 0);
    }
    // A free piece is worked as before, and an issued tool is too.
    let free = damaged(diamond_helmet(c), 100);
    let ingot = ItemStack::of(ItemKind::Diamond, 1, c);
    let plan = plan_anvil(&free, Some(&ingot), "", c).expect("planned");
    assert!(plan.result().is_some());
    let sword = damaged(iron_sword(c).with_issued(), 100);
    let iron = ItemStack::of(ItemKind::IronIngot, 1, c);
    let plan = plan_anvil(&sword, Some(&iron), "", c).expect("planned");
    assert!(plan.result().expect("a tool is repaired").issued);
  }
}
