//! HorseFood: what a horse gets from each food it takes (Spec 8.5.3; R433).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, FoodKind, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The effect of one food on a horse (Spec 8.5.3; R433).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseFood {
  /// Health restored, in points (L3654 to L3660).
  pub heal: f32,
  /// Temper added, up to the maximum of 100 (L3654 to L3660).
  pub temper: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The effect of `food` on a horse, or None when the table does not
/// list it (Spec 8.5.3).
///
/// APPROX: the growth effect of each row (seconds of a baby's childhood)
/// is not built, since horses have no breeding (a gap, R433). The Red
/// Mushroom row is for zombie horses and is not built.
pub fn horse_food(food: ItemKind) -> Option<HorseFood> {
  let (heal, temper) = match food {
    // [L3654] Wheat: health 2, temper 3.
    ItemKind::Wheat => (2.0, 3),
    // [L3655] Sugar: health 1, temper 3.
    ItemKind::Sugar => (1.0, 3),
    // [L3656] Hay Bale: health 20, temper 3.
    ItemKind::Block(BlockKind::HayBale) => (20.0, 3),
    // [L3657] Apple: health 3, temper 3.
    ItemKind::Food(FoodKind::Apple) => (3.0, 3),
    // [L3659] Golden Carrot: health 4, temper 5.
    ItemKind::Food(FoodKind::GoldenCarrot) => (4.0, 5),
    // [L3660] Golden Apple: health 10, temper 10.
    ItemKind::Food(FoodKind::GoldenApple) => (10.0, 10),
    _ => return None,
  };
  Some(HorseFood { heal, temper })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r433_the_horse_table_matches_the_spec() {
    let wheat = HorseFood {
      heal: 2.0,
      temper: 3,
    };
    let apple = HorseFood {
      heal: 10.0,
      temper: 10,
    };
    let carrot = HorseFood {
      heal: 4.0,
      temper: 5,
    };
    assert_eq!(horse_food(ItemKind::Wheat), Some(wheat));
    assert_eq!(
      horse_food(ItemKind::Food(FoodKind::GoldenApple)),
      Some(apple)
    );
    assert_eq!(
      horse_food(ItemKind::Food(FoodKind::GoldenCarrot)),
      Some(carrot)
    );
  }

  #[test]
  fn r433_a_food_the_table_lacks_gives_nothing() {
    assert_eq!(horse_food(ItemKind::Bone), None);
    assert_eq!(horse_food(ItemKind::Food(FoodKind::Cod)), None);
  }
}
