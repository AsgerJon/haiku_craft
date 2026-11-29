//! LootTable: the loot of a container, as weighted picks and guaranteed
//! stacks (R191).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::Rng;

use crate::item_stack::ItemStack;
use crate::loot_entry::LootEntry;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A loot table: a run of weighted picks, then guaranteed stacks (R191).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootTable {
  /// The fewest and the most picks of one roll, both included.
  pub picks: (u8, u8),
  /// The entries a pick draws from, by weight.
  pub entries: &'static [LootEntry],
  /// The stacks that every roll gives, after its picks.
  pub guaranteed: &'static [(ItemKind, u8)],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LootTable {
  /// The stacks of one roll: a number of picks drawn from the picks range,
  /// each choosing an entry by weight and a count within its range, then the
  /// guaranteed stacks.
  ///
  /// # Panics
  ///
  /// When the picks range is empty, the entries have no weight, a count does
  /// not fit a byte, or a count is above the item's stack size.
  pub fn roll(&self, rng: &mut Rng, c: &Content) -> Vec<ItemStack> {
    let (lo, hi) = self.picks;
    assert!(lo <= hi, "a loot table needs picks {lo} <= {hi}");
    let total: u32 = self.entries.iter().map(|e| e.weight).sum();
    assert!(total > 0, "a loot table needs a positive total weight");
    let picks = rng.range_i32(i32::from(lo), i32::from(hi));
    let mut out = Vec::new();
    for _ in 0..picks {
      let mut mark = rng.below(total);
      let mut chosen = None;
      for entry in self.entries {
        if mark < entry.weight {
          chosen = Some(entry);
          break;
        }
        mark -= entry.weight;
      }
      let entry = chosen.expect("the marks cover the total weight");
      let count = rng.range_i32(i32::from(entry.min), i32::from(entry.max));
      let count = u8::try_from(count).expect("a count fits a byte");
      out.push(ItemStack::of(entry.item, count, c));
    }
    for &(item, count) in self.guaranteed {
      out.push(ItemStack::of(item, count, c));
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{FoodKind, ToolKind, ToolMaterial};

  use super::*;

  const TWO: [LootEntry; 2] = [
    LootEntry {
      item: ItemKind::Coal,
      weight: 3,
      min: 1,
      max: 4,
    },
    LootEntry {
      item: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
      weight: 1,
      min: 1,
      max: 1,
    },
  ];

  const TEST_TABLE: LootTable = LootTable {
    picks: (2, 8),
    entries: &TWO,
    guaranteed: &[(ItemKind::Food(FoodKind::GoldenApple), 1)],
  };

  #[test]
  fn a_roll_gives_its_picks_and_then_the_guaranteed_stacks() {
    let c = Content::get();
    for seed in 0..40_u64 {
      let stacks = TEST_TABLE.roll(&mut Rng::new(seed), c);
      // Picks are 2 to 8, each one stack, plus the one guaranteed stack.
      assert!(
        (3..=9).contains(&stacks.len()),
        "seed {seed} gave {} stacks",
        stacks.len()
      );
      let last = stacks.last().expect("a guaranteed stack");
      assert_eq!(
        *last,
        ItemStack::of(ItemKind::Food(FoodKind::GoldenApple), 1, c)
      );
    }
  }

  #[test]
  fn the_same_seed_gives_the_same_loot() {
    let c = Content::get();
    let first = TEST_TABLE.roll(&mut Rng::new(7), c);
    let second = TEST_TABLE.roll(&mut Rng::new(7), c);
    assert_eq!(first, second);
  }

  #[test]
  fn heavier_entries_come_out_more_often() {
    let c = Content::get();
    let coal = ItemStack::of(ItemKind::Coal, 1, c);
    let axe = ItemStack::of(
      ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
      1,
      c,
    );
    let mut rng = Rng::new(99);
    let (mut coal_picks, mut axe_picks) = (0_u32, 0_u32);
    for _ in 0..2000 {
      for stack in TEST_TABLE.roll(&mut rng, c) {
        if stack.def(c).kind == coal.def(c).kind {
          coal_picks += 1;
        } else if stack.def(c).kind == axe.def(c).kind {
          axe_picks += 1;
        }
      }
    }
    // The weights are 3 to 1, so coal should come out about three times as
    // often; a factor of two is far outside the noise over 2000 rolls.
    assert!(
      coal_picks > 2 * axe_picks,
      "coal {coal_picks}, axe {axe_picks}"
    );
  }
}
