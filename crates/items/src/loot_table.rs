//! LootTable: the loot of a container, as pools of weighted picks and
//! guaranteed stacks (R191, R350).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::Rng;

use crate::item_stack::ItemStack;
use crate::loot_pool::LootPool;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A loot table: pools rolled in turn, then guaranteed stacks (R191,
/// R350).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LootTable {
  /// The pools, each rolled on its own in order (R350).
  pub pools: &'static [LootPool],
  /// The stacks that every roll gives, after its pools.
  pub guaranteed: &'static [(ItemKind, u8)],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LootTable {
  /// The stacks of one roll: the stacks of each pool in turn, then the
  /// guaranteed stacks. All pools draw from the same generator, so the
  /// seed fixes the whole roll.
  ///
  /// # Panics
  ///
  /// As `LootPool::roll` does for any pool, and when a guaranteed count
  /// is above the item's stack size.
  pub fn roll(&self, rng: &mut Rng, c: &Content) -> Vec<ItemStack> {
    let mut out = Vec::new();
    for pool in self.pools {
      out.extend(pool.roll(rng, c));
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
  use crate::loot_entry::LootEntry;

  const TWO: [LootEntry; 2] = [
    LootEntry {
      item: Some(ItemKind::Coal),
      weight: 3,
      min: 1,
      max: 4,
    },
    LootEntry {
      item: Some(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone)),
      weight: 1,
      min: 1,
      max: 1,
    },
  ];

  const TEST_TABLE: LootTable = LootTable {
    pools: &[LootPool {
      picks: (2, 8),
      entries: &TWO,
    }],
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

  const FIVE_PICKS_OF_ZERO_MIN: [LootEntry; 1] = [LootEntry {
    item: Some(ItemKind::Coal),
    weight: 1,
    min: 0,
    max: 2,
  }];

  const FIVE_PICKS: LootTable = LootTable {
    pools: &[LootPool {
      picks: (5, 5),
      entries: &FIVE_PICKS_OF_ZERO_MIN,
    }],
    guaranteed: &[],
  };

  #[test]
  fn r350_a_zero_minimum_entry_never_yields_a_zero_count_stack() {
    let c = Content::get();
    let mut short_rolls = 0_u32;
    for seed in 0..200_u64 {
      let stacks = FIVE_PICKS.roll(&mut Rng::new(seed), c);
      for stack in &stacks {
        assert!(stack.count >= 1, "seed {seed} gave a zero-count stack");
      }
      if stacks.len() < 5 {
        short_rolls += 1;
      }
    }
    // A zero roll is 1 in 3 per pick, so most of the 200 rolls skip one.
    assert!(short_rolls > 100, "only {short_rolls} rolls skipped a pick");
  }

  const NOTHING_OR_COAL: [LootEntry; 2] = [
    LootEntry::nothing(3),
    LootEntry {
      item: Some(ItemKind::Coal),
      weight: 1,
      min: 1,
      max: 1,
    },
  ];

  const ONE_OF_NOTHING_OR_COAL: LootTable = LootTable {
    pools: &[LootPool {
      picks: (1, 1),
      entries: &NOTHING_OR_COAL,
    }],
    guaranteed: &[],
  };

  #[test]
  fn r350_a_nothing_pick_yields_no_stack_at_about_its_weight() {
    let c = Content::get();
    let mut rng = Rng::new(350);
    let mut empty = 0_u32;
    for _ in 0..4000 {
      let stacks = ONE_OF_NOTHING_OR_COAL.roll(&mut rng, c);
      assert!(stacks.len() <= 1, "one pick gave {} stacks", stacks.len());
      if stacks.is_empty() {
        empty += 1;
      }
    }
    // Nothing has weight 3 of 4, so about 3000 of the 4000 rolls are
    // empty; the band 2800 to 3200 is more than seven standard deviations.
    assert!((2800..=3200).contains(&empty), "{empty} empty rolls");
  }

  const COAL_ONLY: [LootEntry; 1] = [LootEntry {
    item: Some(ItemKind::Coal),
    weight: 1,
    min: 1,
    max: 1,
  }];

  const AXE_ONLY: [LootEntry; 1] = [LootEntry {
    item: Some(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone)),
    weight: 1,
    min: 1,
    max: 1,
  }];

  const ONE_EACH_OF_TWO_POOLS: LootTable = LootTable {
    pools: &[
      LootPool {
        picks: (1, 1),
        entries: &COAL_ONLY,
      },
      LootPool {
        picks: (1, 1),
        entries: &AXE_ONLY,
      },
    ],
    guaranteed: &[],
  };

  #[test]
  fn r350_two_pools_each_roll_once() {
    let c = Content::get();
    for seed in 0..40_u64 {
      let stacks = ONE_EACH_OF_TWO_POOLS.roll(&mut Rng::new(seed), c);
      let expected = vec![
        ItemStack::of(ItemKind::Coal, 1, c),
        ItemStack::of(
          ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
          1,
          c,
        ),
      ];
      assert_eq!(stacks, expected, "seed {seed}");
    }
  }

  const COAL_OR_NOTHING: [LootEntry; 2] = [
    LootEntry::nothing(1),
    LootEntry {
      item: Some(ItemKind::Coal),
      weight: 1,
      min: 1,
      max: 1,
    },
  ];

  const AXE_OR_NOTHING: [LootEntry; 2] = [
    LootEntry::nothing(1),
    LootEntry {
      item: Some(ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone)),
      weight: 1,
      min: 1,
      max: 1,
    },
  ];

  const INDEPENDENT_POOLS: LootTable = LootTable {
    pools: &[
      LootPool {
        picks: (1, 1),
        entries: &COAL_OR_NOTHING,
      },
      LootPool {
        picks: (1, 1),
        entries: &AXE_OR_NOTHING,
      },
    ],
    guaranteed: &[],
  };

  #[test]
  fn r350_pools_roll_independently_of_each_other() {
    let c = Content::get();
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone);
    let mut rng = Rng::new(12);
    // Bit 0 is coal from the first pool, bit 1 the axe from the second.
    let mut seen = [false; 4];
    for _ in 0..400 {
      let stacks = INDEPENDENT_POOLS.roll(&mut rng, c);
      let has_coal = stacks.iter().any(|s| s.def(c).kind == ItemKind::Coal);
      let has_axe = stacks.iter().any(|s| s.def(c).kind == axe);
      seen[usize::from(has_coal) | (usize::from(has_axe) << 1)] = true;
    }
    assert!(seen.iter().all(|&s| s), "outcomes seen: {seen:?}");
  }

  #[test]
  #[should_panic(expected = "positive total weight")]
  fn r350_a_pool_without_weight_panics() {
    const ZERO: [LootEntry; 1] = [LootEntry::nothing(0)];
    const EMPTY: LootTable = LootTable {
      pools: &[LootPool {
        picks: (1, 1),
        entries: &ZERO,
      }],
      guaranteed: &[],
    };
    EMPTY.roll(&mut Rng::new(1), Content::get());
  }
}
