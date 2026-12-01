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

  /// The stack this option gives when picked, or `None` when it gives
  /// none: the nothing option, or a count that rolls 0 (R350).
  ///
  /// The count is drawn from `min` to `max`, both included. The nothing
  /// option draws no count.
  ///
  /// # Panics
  ///
  /// When `min` exceeds `max`, or the count is above the item's stack
  /// size (Spec 6.1.2).
  pub fn roll(&self, rng: &mut Rng, c: &Content) -> Option<ItemStack> {
    let item = self.item?;
    assert!(
      self.min <= self.max,
      "a loot entry needs counts {} <= {}",
      self.min,
      self.max
    );
    let count = rng.range_i32(i32::from(self.min), i32::from(self.max));
    let count = u8::try_from(count).expect("a count fits a byte");
    if count == 0 {
      return None;
    }
    Some(ItemStack::of(item, count, c))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{ToolKind, ToolMaterial};

  use super::*;

  #[test]
  fn r350_a_nothing_entry_gives_no_stack() {
    let c = Content::get();
    let nothing = LootEntry::nothing(3);
    for seed in 0..50_u64 {
      let stack = nothing.roll(&mut Rng::new(seed), c);
      assert_eq!(stack, None, "seed {seed} gave a stack");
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
      let stack = empty.roll(&mut Rng::new(seed), c);
      assert_eq!(stack, None, "seed {seed} gave a stack");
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
      match coal.roll(&mut Rng::new(seed), c) {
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
    let stack = entry.roll(&mut Rng::new(3), c).expect("one axe");
    assert_eq!(stack, ItemStack::of(axe, 1, c));
  }
}
