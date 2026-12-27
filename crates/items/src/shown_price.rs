//! The price a villager shows to one player (villager document, 10.3).
//!
//! Function-only file: the whole formula in one pure function.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::PriceMultiplier;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The multipliers are counted in twentieths (`PriceMultiplier`), so that
/// each rounding down of the formula is exact.
const TWENTIETHS: i64 = 20;

/// The discount of Hero of the Village I, 0.3, in eightieths (10.3, H).
const HERO_FIRST: i64 = 24;

/// What each further level of the effect adds, 0.0625, in eightieths.
const HERO_STEP: i64 = 5;

/// The parts of a whole that the hero discount is counted in.
const EIGHTIETHS: i64 = 80;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The price shown for the first wanted item of an offer (villager
/// document, 10.3; R573):
///
/// `min(S, max(1, p + max(0, floor(p m D)) - floor(m R) - H))`
///
/// `base` is the base price p, `multiplier` m, `demand` D, `reputation` R
/// and `limit` S, the largest stack of the wanted item. `hero_level` is the
/// level of the Hero of the Village effect, 0 without it. Rounding is
/// downward everywhere, so a reputation part of -0.5 becomes -1.
///
/// # Panics
///
/// When `limit` is 0, which no item has.
pub fn shown_price(
  base: u8,
  multiplier: PriceMultiplier,
  demand: i32,
  reputation: i32,
  hero_level: u8,
  limit: u8,
) -> u8 {
  let p = i64::from(base);
  let m = multiplier.twentieths();
  let bought = (p * m * i64::from(demand)).div_euclid(TWENTIETHS).max(0);
  let liked = (m * i64::from(reputation)).div_euclid(TWENTIETHS);
  let price = p + bought - liked - hero_discount(p, hero_level);
  let price = price.clamp(1, i64::from(limit));
  u8::try_from(price).expect("a price is from 1 to one stack")
}

/// The hero part H of the price: 0 without the effect, and with it at
/// level h, p x (0.3 + 0.0625 x (h - 1)) rounded down, but at least 1.
fn hero_discount(p: i64, hero_level: u8) -> i64 {
  if hero_level == 0 {
    return 0;
  }
  let share = HERO_FIRST + HERO_STEP * (i64::from(hero_level) - 1);
  (p * share / EIGHTIETHS).max(1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::PriceMultiplier::{Equipment, Ordinary};

  /// The price of an offer paid in emeralds, whose stack is 64.
  fn price(
    base: u8,
    multiplier: PriceMultiplier,
    demand: i32,
    reputation: i32,
    hero_level: u8,
  ) -> u8 {
    shown_price(base, multiplier, demand, reputation, hero_level, 64)
  }

  #[test]
  fn r573_test_11_just_cured_at_the_low_multiplier() {
    assert_eq!(price(32, Ordinary, 0, 125, 0), 26);
  }

  #[test]
  fn r573_test_12_just_cured_at_the_high_multiplier() {
    assert_eq!(price(30, Equipment, 0, 125, 0), 5);
  }

  #[test]
  fn r573_test_13_cured_long_ago() {
    assert_eq!(price(30, Equipment, 0, 100, 0), 10);
  }

  #[test]
  fn r573_test_14_hit_once() {
    assert_eq!(price(30, Equipment, 0, -25, 0), 35);
  }

  #[test]
  fn r573_test_15_saw_one_killing() {
    assert_eq!(price(30, Equipment, 0, -125, 0), 55);
  }

  #[test]
  fn r573_test_16_hero_of_the_village_one() {
    assert_eq!(price(30, Equipment, 0, 0, 1), 21);
  }

  #[test]
  fn r573_test_17_hero_of_the_village_five() {
    assert_eq!(price(30, Equipment, 0, 0, 5), 14);
  }

  #[test]
  fn r573_test_18_a_price_of_one_stays_one() {
    assert_eq!(price(1, Ordinary, 0, 0, 1), 1);
  }

  #[test]
  fn r573_test_19_demand_raises_the_price() {
    assert_eq!(price(9, Ordinary, 12, 0, 0), 14);
  }

  #[test]
  fn r573_rounding_is_downward_for_a_bad_reputation() {
    // 0.05 x -10 is -0.5, which becomes -1, so the price rises by 1.
    assert_eq!(price(10, Ordinary, 0, -10, 0), 11);
    // 0.05 x 10 is 0.5, which becomes 0.
    assert_eq!(price(10, Ordinary, 0, 10, 0), 10);
  }

  #[test]
  fn r573_a_falling_demand_never_lowers_the_price() {
    assert_eq!(price(32, Ordinary, -400, 0, 0), 32);
  }

  #[test]
  fn r573_the_price_stays_between_one_and_the_stack() {
    assert_eq!(price(9, Equipment, i32::MAX, 0, 0), 64);
    assert_eq!(price(5, Equipment, 0, 150, 0), 1);
    // A lava bucket stacks to 1, so its price is always 1 (10.3, S).
    assert_eq!(shown_price(1, Ordinary, 500, -700, 0, 1), 1);
  }
}
