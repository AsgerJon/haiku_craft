//! Trade pools of the villager professions, by level (Spec 7.11.5).
//!
//! Gaps, which are not built and so have no row (R431): the enchanted
//! gear and books (L3154, L3155, L3188, L3209, L3212), the Suspicious
//! Stew with a random effect (L3182), the colour variants of any colour
//! (the Terracotta at L3218, the Wool and Carpet at L3222 and L3223, the
//! Bed at L3224, and the Banner at L3168 and L3225), the items with no
//! catalog entry (Map, Compass, Clock, Writable Book, Crossbow, Tipped
//! Arrow, Item Frame, Painting, Boat, Saddle, Cod Bucket, Fishing Rod, and
//! the Leather Horse Armor), and the village-type trades (L3122, L3166).
//! The stone tools of L3229 are four rows, not the spec's random pick.
//! Villagers draw from these pools in `TradeList` (`haiku_items`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

pub(crate) mod crafts;
pub(crate) mod food;
pub(crate) mod library;
pub(crate) mod smiths;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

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
  use crate::Profession;

  #[test]
  fn r431_every_trade_has_a_payment_and_a_result() {
    for profession in Profession::ALL {
      for level in 1..=5 {
        for trade in profession.trades(level) {
          let who = format!("{profession:?} level {level}");
          assert!(!trade.pay.is_empty(), "{who} takes no payment");
          assert!(trade.pay.iter().all(|&(_, n)| n >= 1), "{who}");
          assert!(trade.gives.1 >= 1, "{who} gives nothing");
          assert!(trade.max_uses >= 1, "{who} has no uses");
        }
      }
    }
  }

  #[test]
  fn r431_the_first_level_of_each_profession_offers_trades() {
    for profession in Profession::ALL {
      assert!(!profession.trades(1).is_empty(), "{profession:?}");
    }
  }

  #[test]
  fn r431_the_pool_sizes_match_the_built_rows() {
    // Count assertions: the built rows per profession and level, in
    // level order. A row changes these counts (the gaps are above).
    let counts: Vec<[usize; 5]> = Profession::ALL
      .iter()
      .map(|p| {
        let mut row = [0; 5];
        for (i, slot) in row.iter_mut().enumerate() {
          *slot = p.trades(i as u8 + 1).len();
        }
        row
      })
      .collect();
    assert_eq!(counts[0], [5, 4, 5, 0, 0], "Armorer");
    assert_eq!(counts[1], [4, 3, 2, 1, 1], "Butcher");
    assert_eq!(counts[2], [1, 1, 0, 0, 0], "Cartographer");
    assert_eq!(counts[3], [2, 2, 2, 3, 2], "Cleric");
    assert_eq!(counts[4], [5, 3, 2, 1, 2], "Farmer");
    assert_eq!(counts[5], [3, 3, 1, 1, 1], "Fisherman");
    assert_eq!(counts[6], [3, 2, 1, 1, 1], "Fletcher");
    assert_eq!(counts[7], [3, 3, 2, 1, 1], "Leatherworker");
    assert_eq!(counts[8], [2, 2, 2, 0, 2], "Librarian");
    assert_eq!(counts[9], [2, 2, 7, 1, 2], "Mason");
    assert_eq!(counts[10], [5, 5, 5, 6, 0], "Shepherd");
    assert_eq!(counts[11], [5, 2, 2, 1, 0], "Toolsmith");
    assert_eq!(counts[12], [2, 2, 1, 1, 0], "Weaponsmith");
  }

  #[test]
  #[should_panic(expected = "a level is 1 to 5, not 6")]
  fn r431_a_level_past_five_is_refused() {
    Profession::Armorer.trades(6);
  }
}
