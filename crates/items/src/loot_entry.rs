//! LootEntry: one weighted option of a loot pool, with its count range,
//! or the nothing option (R191, R350).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::Rng;

use crate::item_stack::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One option a loot pool can pick: an item with its count range, or
/// nothing (R191, R350).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootEntry {
  /// The item picked, or `None` for the nothing option, which yields no
  /// stack (R350). The count fields are unused by the nothing option.
  pub item: Option<ItemKind>,
  /// The weight of the pick. Its chance is the weight over the pool's
  /// total weight.
  pub weight: u32,
  /// The fewest items in one pick, included. A count of 0 yields no
  /// stack, so a range from 0 gives nothing on a zero roll (R350).
  pub min: u8,
  /// The most items in one pick, included.
  pub max: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LootEntry {
  /// The nothing option of a pool: it yields no stack, with `weight` as
  /// its chance over the pool's total weight (R350).
  pub const fn nothing(weight: u32) -> LootEntry {
    LootEntry {
      item: None,
      weight,
      min: 0,
      max: 0,
    }
  }

  /// The stacks this option gives when picked, none for the nothing option
  /// and for a count that rolls 0 (R350).
  ///
  /// The count is drawn from `min` to `max`, both included. The nothing
  /// option draws no count. A count above the item's stack size (Spec
  /// 6.1.2) comes as several stacks, all full but the last: a draw of 2 to
  /// 6 suspicious stews gives as many stacks of one (R596).
  ///
  /// # Panics
  ///
  /// When `min` exceeds `max`.
  pub fn roll(&self, rng: &mut Rng, c: &Content) -> Vec<ItemStack> {
    let Some(item) = self.item else {
      return Vec::new();
    };
    assert!(
      self.min <= self.max,
      "a loot entry needs counts {} <= {}",
      self.min,
      self.max
    );
    let count = rng.range_i32(i32::from(self.min), i32::from(self.max));
    let mut left = u8::try_from(count).expect("a count fits a byte");
    let most = c.items.def(c.items.id(item)).max_stack;
    let mut stacks = Vec::new();
    while left > 0 {
      let taken = left.min(most);
      stacks.push(ItemStack::of(item, taken, c));
      left -= taken;
    }
    stacks
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{FoodKind, ToolKind, ToolMaterial};

  use super::*;

  #[test]
  fn r350_a_nothing_entry_gives_no_stack() {
    let c = Content::get();
    let nothing = LootEntry::nothing(3);
    for seed in 0..50_u64 {
      let stacks = nothing.roll(&mut Rng::new(seed), c);
      assert!(stacks.is_empty(), "seed {seed} gave a stack");
    }
  }

  #[test]
  fn r350_a_zero_maximum_entry_gives_no_stack() {
    let c = Content::get();
    let empty = LootEntry {
      item: Some(ItemKind::Coal),
      weight: 1,
      min: 0,
      max: 0,
    };
    for seed in 0..50_u64 {
      let stacks = empty.roll(&mut Rng::new(seed), c);
      assert!(stacks.is_empty(), "seed {seed} gave a stack");
    }
  }

  #[test]
  fn r350_a_zero_minimum_entry_gives_a_stack_only_for_a_nonzero_count() {
    let c = Content::get();
    let coal = LootEntry {
      item: Some(ItemKind::Coal),
      weight: 1,
      min: 0,
      max: 2,
    };
    let (mut some, mut none) = (0_u32, 0_u32);
    for seed in 0..200_u64 {
      match coal.roll(&mut Rng::new(seed), c).first() {
        Some(stack) => {
          assert!(stack.count >= 1, "seed {seed} gave count 0");
          some += 1;
        }
        None => none += 1,
      }
    }
    // A zero roll is 1 in 3, so both outcomes occur over 200 seeds.
    assert!(some > 0 && none > 0, "some {some}, none {none}");
  }

  #[test]
  fn r350_an_item_entry_keeps_its_item_in_the_stack() {
    let c = Content::get();
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone);
    let entry = LootEntry {
      item: Some(axe),
      weight: 1,
      min: 1,
      max: 1,
    };
    let stacks = entry.roll(&mut Rng::new(3), c);
    assert_eq!(stacks, [ItemStack::of(axe, 1, c)]);
  }

  #[test]
  fn r596_a_count_above_the_stack_size_comes_in_several_stacks() {
    let c = Content::get();
    let kind = ItemKind::Food(FoodKind::SuspiciousStew);
    let stews = LootEntry {
      item: Some(kind),
      weight: 1,
      min: 2,
      max: 6,
    };
    let mut seen = [false; 7];
    for seed in 0..200_u64 {
      let stacks = stews.roll(&mut Rng::new(seed), c);
      let one = ItemStack::of(kind, 1, c);
      assert!(stacks.iter().all(|stack| *stack == one), "seed {seed}");
      seen[stacks.len()] = true;
    }
    let wanted = [false, false, true, true, true, true, true];
    assert_eq!(seen, wanted, "2 to 6 stews");
    let eggs = LootEntry {
      item: Some(ItemKind::Egg),
      weight: 1,
      min: 40,
      max: 40,
    };
    let counts: Vec<u8> = eggs
      .roll(&mut Rng::new(1), c)
      .iter()
      .map(|stack| stack.count)
      .collect();
    assert_eq!(counts, [16, 16, 8], "eggs stack to 16");
  }
}
