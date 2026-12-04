//! HorseFood: what a horse gets from each food it takes (Spec 8.5.3; R433).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, FoodKind, ItemKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks in one second, so the spec's growth seconds become ticks (L4560;
/// R434).
const TICKS_PER_SECOND: i32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The effect of one food on a horse (Spec 8.5.3; R433; R434).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseFood {
  /// Health restored, in points (L3654 to L3660).
  pub heal: f32,
  /// Temper added, up to the maximum of 100 (L3654 to L3660).
  pub temper: i32,
  /// Growth effect in ticks, which cuts a baby's childhood: the spec's
  /// seconds times 20 (L3654 to L3660; L4560; R434).
  pub growth: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The effect of `food` on a horse, or None when the table does not
/// list it (Spec 8.5.3).
///
/// The Red Mushroom row is for zombie horses and is not built (a gap,
/// R433). Enchanted Golden Apple is a breeding food only (L3621), so the
/// table lacks it (R434).
pub fn horse_food(food: ItemKind) -> Option<HorseFood> {
  let (heal, temper, seconds) = match food {
    // [L3654] Wheat: health 2, temper 3, growth 20 seconds.
    ItemKind::Wheat => (2.0, 3, 20),
    // [L3655] Sugar: health 1, temper 3, growth 30 seconds.
    ItemKind::Sugar => (1.0, 3, 30),
    // [L3656] Hay Bale: health 20, temper 3, growth 180 seconds.
    ItemKind::Block(BlockKind::HayBale) => (20.0, 3, 180),
    // [L3657] Apple: health 3, temper 3, growth 60 seconds.
    ItemKind::Food(FoodKind::Apple) => (3.0, 3, 60),
    // [L3659] Golden Carrot: health 4, temper 5, growth 60 seconds.
    ItemKind::Food(FoodKind::GoldenCarrot) => (4.0, 5, 60),
    // [L3660] Golden Apple: health 10, temper 10, growth 240 seconds.
    ItemKind::Food(FoodKind::GoldenApple) => (10.0, 10, 240),
    _ => return None,
  };
  Some(HorseFood {
    heal,
    temper,
    growth: seconds * TICKS_PER_SECOND,
  })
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
      growth: 400,
    };
    let apple = HorseFood {
      heal: 10.0,
      temper: 10,
      growth: 4800,
    };
    let carrot = HorseFood {
      heal: 4.0,
      temper: 5,
      growth: 1200,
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

  #[test]
  fn r434_the_growth_column_is_in_ticks() {
    // [L3655] Sugar grows a baby 30 seconds, which is 600 ticks.
    let sugar = horse_food(ItemKind::Sugar).map(|f| f.growth);
    assert_eq!(sugar, Some(600));
    // [L3656] Hay Bale grows a baby 180 seconds, which is 3,600 ticks.
    let hay = horse_food(ItemKind::Block(BlockKind::HayBale));
    assert_eq!(hay.map(|f| f.growth), Some(3600));
    // [L3657] Apple grows a baby 60 seconds, which is 1,200 ticks.
    let apple = horse_food(ItemKind::Food(FoodKind::Apple));
    assert_eq!(apple.map(|f| f.growth), Some(1200));
  }

  #[test]
  fn r434_the_enchanted_golden_apple_is_not_a_feeding_food() {
    // [L3621] It breeds a horse but has no row in the feeding table.
    let enchanted = ItemKind::Food(FoodKind::EnchantedGoldenApple);
    assert_eq!(horse_food(enchanted), None);
  }
}
