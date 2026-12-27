//! TradeVisit: the open trading screen of one villager (villager document,
//! section 10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::{EntityId, Rng};

use crate::{
  PlayerInventory, TradeDone, TradeError, TradeList, TradeTerms,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far one completed trade raises the business reputation of the player
/// with the villager (villager document, 9.1 and 10.4, step 3).
pub const BUSINESS_PER_TRADE: u32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One visit to a villager: its trades while the screen is open, the terms
/// that were fixed on opening, and what the player earned (R573).
#[derive(Clone, Debug, PartialEq)]
pub struct TradeVisit {
  /// The villager.
  pub trader: EntityId,
  /// Its trades. The game writes them back when the screen closes.
  pub list: TradeList,
  /// The terms the prices were fixed with.
  pub terms: TradeTerms,
  /// The business reputation the trades of this visit earned, 2 for each
  /// (10.4, step 3). The villager keeps it from the end of the visit on.
  pub business: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TradeVisit {
  /// A visit that has just begun.
  pub fn new(
    trader: EntityId,
    list: TradeList,
    terms: TradeTerms,
  ) -> TradeVisit {
    TradeVisit {
      trader,
      list,
      terms,
      business: 0,
    }
  }

  /// Completes the trade at offer `index` for `inv` at the prices of this
  /// visit, and counts its business reputation (10.4).
  ///
  /// # Errors
  ///
  /// As `TradeList::trade`. A refused trade changes nothing.
  pub fn buy(
    &mut self,
    index: usize,
    inv: &mut PlayerInventory,
    c: &Content,
    rng: &mut Rng,
  ) -> Result<TradeDone, TradeError> {
    let done = self.list.trade(index, &self.terms, inv, c, rng)?;
    self.business += BUSINESS_PER_TRADE;
    Ok(done)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ItemStack;
  use haiku_content::{
    ItemKind, Profession, TradeSwitches, VillagerType,
  };

  /// A visit to a new Cleric of the plains, whose two first offers are
  /// 32 rotten flesh for 1 emerald and 1 emerald for 2 redstone.
  fn cleric_visit() -> TradeVisit {
    let terms =
      TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
    let list = TradeList::new(
      Profession::Cleric,
      terms.home,
      terms.switches,
      Content::get(),
      &mut Rng::new(3),
    );
    TradeVisit::new(EntityId(7), list, terms)
  }

  #[test]
  fn r573_each_trade_earns_two_business_and_a_refused_one_none() {
    let c = Content::get();
    let mut visit = cleric_visit();
    let mut inv = PlayerInventory::new();
    let emeralds = ItemStack::of(ItemKind::Emerald, 2, c);
    assert!(inv.insert(emeralds, c).is_none());
    let mut rng = Rng::new(1);
    for want in [2, 4] {
      visit.buy(1, &mut inv, c, &mut rng).expect("an emerald is held");
      assert_eq!(visit.business, want);
    }
    let refused = visit.buy(1, &mut inv, c, &mut rng);
    assert_eq!(refused, Err(TradeError::NotPaid));
    assert_eq!(visit.business, 4);
  }

  #[test]
  fn r573_no_level_rises_during_the_visit() {
    // Villager document 6.3: ten trades of 1 experience reach the 10 of an
    // Apprentice. The level is due, and rises 40 ticks after the screen has
    // closed, in the villager's own tick (R574).
    let c = Content::get();
    let mut visit = cleric_visit();
    let mut inv = PlayerInventory::new();
    let emeralds = ItemStack::of(ItemKind::Emerald, 10, c);
    assert!(inv.insert(emeralds, c).is_none());
    let mut rng = Rng::new(1);
    for _ in 0..10 {
      visit.buy(1, &mut inv, c, &mut rng).expect("an emerald is held");
    }
    assert!(visit.list.rise_due());
    assert_eq!(visit.list.level(), 1, "not while the screen is open");
    assert_eq!(visit.list.offers().len(), 2);
    assert_eq!(visit.business, 20);
  }
}
