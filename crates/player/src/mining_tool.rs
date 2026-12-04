//! MiningTool: the held item a break in progress remembers (the block
//! breaking spec, section 7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Enchantment, ItemId};
use haiku_items::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The held item a break in progress remembers: its kind and its set of
/// enchantments (the block breaking spec, section 7).
///
/// A break loses its progress when the held item changes to "a different
/// item or a different enchantment set" (rule 3 of that section). The
/// count and the durability are not part of the mark, so a tool that
/// wears, or a second tool of the same kind and enchantments, keeps the
/// progress. A bare hand is a mark of its own.
#[derive(Clone, Debug, Default)]
pub(crate) struct MiningTool {
  /// The item, or `None` for a bare hand.
  item: Option<ItemId>,
  /// The enchantments with their levels, in the stack's own order.
  enchants: Vec<(Enchantment, u8)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MiningTool {
  /// The mark of the held stack, `None` for a bare hand.
  pub(crate) fn of(held: Option<&ItemStack>) -> MiningTool {
    match held {
      Some(stack) => MiningTool {
        item: Some(stack.item),
        enchants: stack.enchants.clone(),
      },
      None => MiningTool::default(),
    }
  }

  /// Whether `other` is the same item with the same set of enchantments.
  /// The order of the enchantments does not count.
  pub(crate) fn same_as(&self, other: &MiningTool) -> bool {
    self.item == other.item
      && self.enchants.len() == other.enchants.len()
      && self.enchants.iter().all(|pair| other.enchants.contains(pair))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, ItemKind, ToolKind, ToolMaterial};

  /// One item of `kind`.
  fn stack(kind: ItemKind) -> ItemStack {
    let content = Content::get();
    ItemStack::new(content.items.id(kind), 1, content)
  }

  fn pickaxe(material: ToolMaterial) -> ItemStack {
    stack(ItemKind::Tool(ToolKind::Pickaxe, material))
  }

  #[test]
  fn a_bare_hand_is_its_own_mark() {
    let hand = MiningTool::of(None);
    assert!(hand.same_as(&MiningTool::of(None)));
    let pick = pickaxe(ToolMaterial::Iron);
    assert!(!hand.same_as(&MiningTool::of(Some(&pick))));
  }

  #[test]
  fn another_item_is_another_mark() {
    let iron = pickaxe(ToolMaterial::Iron);
    let stone = pickaxe(ToolMaterial::Stone);
    let a = MiningTool::of(Some(&iron));
    assert!(!a.same_as(&MiningTool::of(Some(&stone))));
  }

  #[test]
  fn wear_does_not_change_the_mark() {
    let fresh = pickaxe(ToolMaterial::Iron);
    let mut worn = pickaxe(ToolMaterial::Iron);
    worn.damage = 40;
    let a = MiningTool::of(Some(&fresh));
    assert!(a.same_as(&MiningTool::of(Some(&worn))));
  }

  #[test]
  fn the_set_of_enchantments_is_part_of_the_mark() {
    let plain = pickaxe(ToolMaterial::Iron);
    let mut fast = pickaxe(ToolMaterial::Iron);
    fast.enchants.push((Enchantment::Efficiency, 3));
    let mut faster = pickaxe(ToolMaterial::Iron);
    faster.enchants.push((Enchantment::Efficiency, 4));
    let a = MiningTool::of(Some(&plain));
    let b = MiningTool::of(Some(&fast));
    let c = MiningTool::of(Some(&faster));
    assert!(!a.same_as(&b), "an enchantment more");
    assert!(!b.same_as(&c), "another level");
    // The order of the pairs does not count.
    let mut one = pickaxe(ToolMaterial::Iron);
    one.enchants.push((Enchantment::Efficiency, 3));
    one.enchants.push((Enchantment::Unbreaking, 2));
    let mut other = pickaxe(ToolMaterial::Iron);
    other.enchants.push((Enchantment::Unbreaking, 2));
    other.enchants.push((Enchantment::Efficiency, 3));
    let d = MiningTool::of(Some(&one));
    assert!(d.same_as(&MiningTool::of(Some(&other))));
  }
}
