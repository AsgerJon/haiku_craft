//! GrindPlan: the Grindstone's result and the experience it releases
//! (Spec 7.8, L3063 to L3067; R403).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, Enchantment, ItemKind};
use haiku_core::Rng;

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The durability a combination adds: 5 percent of the largest maximum
/// durability (Spec 7.8, L3064).
const COMBINE_PERCENT: u32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the Grindstone offers for its inputs: the result and the
/// experience base the take releases (Spec 7.8, L3066; R403).
#[derive(Clone, Debug, PartialEq)]
pub struct GrindPlan {
  result: ItemStack,
  xp_base: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GrindPlan {
  /// The item the result slot offers.
  pub fn result(&self) -> &ItemStack {
    &self.result
  }

  /// The experience before its random part: ceil(S / 2), where S is the
  /// summed minimum table cost of the removed enchantments (L3066).
  pub fn xp_base(&self) -> u32 {
    self.xp_base
  }
}

/// Plans the Grindstone's result for its two inputs (Spec 7.8; R403).
///
/// Two items combine when they are one damageable kind (L3064), and one
/// enchanted item alone loses its non-curse enchantments (L3065). Items
/// that cannot combine, and stacks of more than one, give no result
/// (L3067). A piece of issued armour gives no result either, alone or
/// with another piece (design 10.4; R535).
pub fn plan_grindstone(
  top: Option<&ItemStack>,
  bottom: Option<&ItemStack>,
  c: &Content,
) -> Option<GrindPlan> {
  // R535 (design 10.4): the grindstone refuses issued armour, alone or
  // beside another piece.
  if top.into_iter().chain(bottom).any(|s| s.is_issued_armour(c)) {
    return None;
  }
  match (top, bottom) {
    (None, None) => None,
    (Some(a), Some(b)) => combine(a, b, c),
    (Some(a), None) | (None, Some(a)) => strip(a, c),
  }
}

/// The experience a take releases: its base plus a random 0 to base
/// minus 1 (L3066). Zero when the base is zero.
pub fn grind_xp(base: u32, rng: &mut Rng) -> u32 {
  if base == 0 {
    return 0;
  }
  base + rng.below(base)
}

/// Two items of one damageable kind: the remaining durability of both
/// plus 5 percent of the maximum, capped at the maximum, with only the
/// curses of both kept (L3064).
fn combine(a: &ItemStack, b: &ItemStack, c: &Content) -> Option<GrindPlan> {
  let def = a.def(c);
  if a.count != 1 || b.count != 1 || a.item != b.item {
    return None;
  }
  if def.max_damage == 0 {
    return None;
  }
  let max = u32::from(def.max_damage);
  let left = max.saturating_sub(u32::from(a.damage));
  let right = max.saturating_sub(u32::from(b.damage));
  let bonus = max * COMBINE_PERCENT / 100;
  let sum = left.saturating_add(right).saturating_add(bonus);
  let remaining = sum.min(max);
  let (mut curses, cost_a) = strip_enchants(&a.enchants);
  let (other, cost_b) = strip_enchants(&b.enchants);
  merge_curses(&mut curses, other);
  let mut out = a.clone();
  out.damage = u16::try_from(max - remaining)
    .expect("damage is below the maximum");
  out.enchants = curses;
  let xp_base = half_up(cost_a.saturating_add(cost_b));
  Some(GrindPlan {
    result: out,
    xp_base,
  })
}

/// One enchanted item alone: its non-curse enchantments are removed
/// (L3065). An enchanted book left with no enchantment becomes a plain
/// book (inferred). An item with nothing to remove gives no result.
fn strip(a: &ItemStack, c: &Content) -> Option<GrindPlan> {
  if a.count != 1 {
    return None;
  }
  let (curses, cost) = strip_enchants(&a.enchants);
  if curses.len() == a.enchants.len() {
    return None;
  }
  let mut out = a.clone();
  let kind = a.def(c).kind;
  if kind == ItemKind::EnchantedBook && curses.is_empty() {
    out.item = ItemStack::of(ItemKind::Book, 1, c).item;
  }
  out.enchants = curses;
  Some(GrindPlan {
    result: out,
    xp_base: half_up(cost),
  })
}

/// Splits `list` into its curses and the summed minimum cost of its
/// other enchantments, which the Grindstone removes (L3065, L3066).
fn strip_enchants(
  list: &[(Enchantment, u8)],
) -> (Vec<(Enchantment, u8)>, u32) {
  let mut curses = Vec::new();
  let mut cost = 0u32;
  for &(e, level) in list {
    if e.is_curse() {
      curses.push((e, level));
    } else {
      cost = cost.saturating_add(e.min_cost(level));
    }
  }
  (curses, cost)
}

/// Adds the curses of `more` to `into`, keeping the higher level when
/// both hold the same curse (L3064).
fn merge_curses(
  into: &mut Vec<(Enchantment, u8)>,
  more: Vec<(Enchantment, u8)>,
) {
  for (e, level) in more {
    match into.iter_mut().find(|held| held.0 == e) {
      Some(held) => held.1 = held.1.max(level),
      None => into.push((e, level)),
    }
  }
}

/// Half of `cost`, rounded up (L3066).
fn half_up(cost: u32) -> u32 {
  cost.saturating_add(1) / 2
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{ToolKind, ToolMaterial};

  fn content() -> &'static Content {
    Content::get()
  }

  fn sword(c: &Content) -> ItemStack {
    ItemStack::of(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron), 1, c)
  }

  #[test]
  fn r403_the_grindstone_removes_the_enchantments_the_spec_names() {
    let c = content();
    let cursed = sword(c).with_enchants(
      vec![(Enchantment::Sharpness, 2), (Enchantment::CurseOfVanishing, 1)],
      c,
    );
    let plan = plan_grindstone(Some(&cursed), None, c).expect("a plan");
    assert_eq!(
      plan.result().enchants,
      vec![(Enchantment::CurseOfVanishing, 1)],
      "Sharpness goes and the curse stays (L3065)"
    );
    let half = Enchantment::Sharpness.min_cost(2).div_ceil(2);
    assert_eq!(plan.xp_base(), half, "ceil(S / 2) (L3066)");
  }

  #[test]
  fn r403_a_book_with_only_removable_enchantments_becomes_a_plain_book() {
    let c = content();
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c)
      .with_enchants(vec![(Enchantment::Sharpness, 1)], c);
    let plan = plan_grindstone(Some(&book), None, c).expect("a plan");
    assert_eq!(plan.result().item, ItemStack::of(ItemKind::Book, 1, c).item);
    assert!(plan.result().enchants.is_empty());
  }

  #[test]
  fn r403_two_damaged_items_combine_with_five_percent_of_the_maximum() {
    let c = content();
    let max = u32::from(sword(c).def(c).max_damage);
    let worn = u16::try_from(max / 2).expect("half the maximum fits");
    let mut a = sword(c);
    a.damage = worn;
    let mut b = sword(c);
    b.damage = worn;
    let plan = plan_grindstone(Some(&a), Some(&b), c).expect("a plan");
    let left = max - max / 2;
    let remaining = (2 * left + max * COMBINE_PERCENT / 100).min(max);
    assert_eq!(u32::from(plan.result().damage), max - remaining);
    assert!(plan.result().enchants.is_empty());
  }

  #[test]
  fn r403_a_stack_mixed_kinds_or_a_plain_item_give_no_result() {
    let c = content();
    let plain = sword(c);
    assert!(plan_grindstone(Some(&plain), None, c).is_none());
    let enchanted = sword(c)
      .with_enchants(vec![(Enchantment::Sharpness, 1)], c);
    let mut two = enchanted.clone();
    two.count = 2;
    assert!(plan_grindstone(Some(&two), None, c).is_none(), "L3067");
    let pick = ItemStack::of(
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
      1,
      c,
    );
    assert!(plan_grindstone(Some(&enchanted), Some(&pick), c).is_none());
    assert!(plan_grindstone(None, None, c).is_none());
  }

  #[test]
  fn r535_the_grindstone_gives_nothing_for_issued_armour() {
    use haiku_content::{ArmorMaterial, ArmorPiece};
    let c = content();
    let kind = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    let enchanted = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Protection, 1)], c)
      .with_issued();
    assert!(plan_grindstone(Some(&enchanted), None, c).is_none());
    let mut a = ItemStack::of(kind, 1, c).with_issued();
    a.damage = 10;
    let b = a.clone();
    assert!(plan_grindstone(Some(&a), Some(&b), c).is_none());
    let free = ItemStack::of(kind, 1, c);
    assert!(plan_grindstone(Some(&a), Some(&free), c).is_none());
    let both = plan_grindstone(Some(&free), Some(&free.clone()), c);
    assert!(both.is_some(), "two free pieces still combine");
  }
}
