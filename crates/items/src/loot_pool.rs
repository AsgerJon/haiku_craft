//! LootPool: one run of weighted picks from a loot table, rolled on its
//! own (R350).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::Rng;

use crate::item_stack::ItemStack;
use crate::loot_entry::LootEntry;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A loot pool: a number of weighted picks, rolled independently of the
/// table's other pools (R350).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootPool {
  /// The fewest and the most picks of one roll, both included. A pool of
  /// one pick, `(1, 1)`, is the spec's "1 of X or nothing" (R350).
  pub picks: (u8, u8),
  /// The options a pick draws from, by weight.
  pub entries: &'static [LootEntry],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LootPool {
  /// The stacks of one roll of the pool: a number of picks drawn from the
  /// picks range, each choosing an entry by weight, and the entry's stack
  /// when it gives one. A nothing pick, or a zero count, adds no stack.
  ///
  /// # Panics
  ///
  /// When the picks range is empty, the entries have no weight, or an
  /// entry panics as `LootEntry::roll` does.
  pub fn roll(&self, rng: &mut Rng, c: &Content) -> Vec<ItemStack> {
    let (lo, hi) = self.picks;
    assert!(lo <= hi, "a loot pool needs picks {lo} <= {hi}");
    let total: u32 = self.entries.iter().map(|e| e.weight).sum();
    assert!(total > 0, "a loot pool needs a positive total weight");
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
      if let Some(stack) = entry.roll(rng, c) {
        out.push(stack);
      }
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
