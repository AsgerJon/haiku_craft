//! LootTables: the loot of the structures' chests (Spec 3.14, R191).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{FoodKind, ItemKind, ToolKind, ToolMaterial};

use crate::loot_entry::LootEntry;
use crate::loot_table::LootTable;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The igloo chest: 2 to 8 picks from the igloo's list, then one Golden
/// Apple (L1372).
pub const IGLOO_CHEST: LootTable = LootTable {
  picks: (2, 8),
  entries: &IGLOO_PICKS,
  guaranteed: &[(ItemKind::Food(FoodKind::GoldenApple), 1)],
};

/// The igloo's picks, with their weights and count ranges (L1372). Apple
/// is 1 to 3 and Coal 1 to 4; Wheat is 2 to 3. The other picks name no
/// count range, so each gives one (APPROX, R191).
const IGLOO_PICKS: [LootEntry; 7] = [
  LootEntry {
    item: ItemKind::Food(FoodKind::Apple),
    weight: 15,
    min: 1,
    max: 3,
  },
  LootEntry {
    item: ItemKind::Coal,
    weight: 15,
    min: 1,
    max: 4,
  },
  LootEntry {
    item: ItemKind::GoldNugget,
    weight: 10,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
    weight: 2,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: ItemKind::Food(FoodKind::RottenFlesh),
    weight: 10,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: ItemKind::Emerald,
    weight: 1,
    min: 1,
    max: 1,
  },
  LootEntry {
    item: ItemKind::Wheat,
    weight: 10,
    min: 2,
    max: 3,
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;
  use haiku_core::Rng;

  use super::*;

  #[test]
  fn the_igloo_chest_holds_a_golden_apple_and_only_listed_items() {
    let c = Content::get();
    let golden = ItemKind::Food(FoodKind::GoldenApple);
    let listed: Vec<ItemKind> =
      IGLOO_PICKS.iter().map(|e| e.item).chain([golden]).collect();
    for seed in 0..200_u64 {
      let stacks = IGLOO_CHEST.roll(&mut Rng::new(seed), c);
      assert!(
        stacks.iter().any(|s| s.def(c).kind == golden),
        "seed {seed} has no golden apple"
      );
      for stack in &stacks {
        assert!(
          listed.contains(&stack.def(c).kind),
          "seed {seed} has an unlisted item"
        );
      }
    }
  }
}
