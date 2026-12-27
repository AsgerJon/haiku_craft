//! The food of a villager: what it is worth, and what a villager picks up
//! (villager document, 8.1 and 8.3; R575).
//!
//! Function-only file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{FoodKind, ItemKind, SeedKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The food points a villager needs to breed, and loses by it (villager
/// document, 8.4). One that holds fewer is given food by others (8.3).
pub const MEAL_POINTS: u8 = 12;

/// The food points from which a villager that is no farmer gives food away
/// (villager document, 8.3).
pub const PLENTY_POINTS: u32 = 24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The food points of one `item` for a villager, or `None` when it is no
/// food to it (villager document, 8.3; R575). Wheat is none: a farmer bakes
/// it first.
pub fn villager_food_points(item: ItemKind) -> Option<u8> {
  match item {
    ItemKind::Food(FoodKind::Bread) => Some(4),
    ItemKind::Food(
      FoodKind::Carrot | FoodKind::Potato | FoodKind::Beetroot,
    ) => Some(1),
    _ => None,
  }
}

/// Whether a villager picks up `item`, a `farmer` or another one (villager
/// document, 8.1; R575).
///
/// Torchflower seeds and pitcher pods are on its list too. The catalog has
/// neither, so they are a gap.
pub fn villager_takes(item: ItemKind, farmer: bool) -> bool {
  match item {
    ItemKind::Wheat
    | ItemKind::Seeds(SeedKind::Wheat | SeedKind::Beetroot) => true,
    ItemKind::BoneMeal => farmer,
    _ => villager_food_points(item).is_some(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r575_the_four_foods_have_the_points_of_the_table() {
    // Villager document 8.3.
    let points = |food| villager_food_points(ItemKind::Food(food));
    assert_eq!(points(FoodKind::Bread), Some(4));
    assert_eq!(points(FoodKind::Carrot), Some(1));
    assert_eq!(points(FoodKind::Potato), Some(1));
    assert_eq!(points(FoodKind::Beetroot), Some(1));
    assert_eq!(points(FoodKind::BakedPotato), None);
    assert_eq!(villager_food_points(ItemKind::Wheat), None);
  }

  #[test]
  fn r575_a_villager_picks_up_the_items_of_the_list_and_no_others() {
    // Villager document 8.1: bone meal is for farmers only.
    let mut taken = Vec::new();
    for kind in ItemKind::all_without_blocks() {
      let (farmer, other) =
        (villager_takes(kind, true), villager_takes(kind, false));
      assert_eq!(farmer != other, kind == ItemKind::BoneMeal, "{kind:?}");
      if other {
        taken.push(kind);
      }
    }
    assert_eq!(taken.len(), 7, "{taken:?}");
    for kind in [
      ItemKind::Food(FoodKind::Bread),
      ItemKind::Wheat,
      ItemKind::Food(FoodKind::Beetroot),
      ItemKind::Food(FoodKind::Carrot),
      ItemKind::Food(FoodKind::Potato),
      ItemKind::Seeds(SeedKind::Wheat),
      ItemKind::Seeds(SeedKind::Beetroot),
    ] {
      assert!(taken.contains(&kind), "{kind:?}");
    }
  }
}
