//! OfferState: one offer a villager holds, with its uses and demand (Spec
//! 7.11.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind, PriceMultiplier, Trade};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An offer of a villager: its trade, the uses since the last restock,
/// and its demand (L3133, L3135).
///
/// A new offer has no uses and no demand. Each use counts toward the
/// trade's maximum (L3133), and a restock moves the demand (L3135).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OfferState {
  trade: Trade,
  uses: u8,
  demand: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OfferState {
  /// A new offer of `trade`, with no uses and no demand (L3133).
  pub fn new(trade: Trade) -> OfferState {
    OfferState {
      trade,
      uses: 0,
      demand: 0,
    }
  }

  /// The trade this offer gives (L3148).
  pub fn trade(&self) -> Trade {
    self.trade
  }

  /// The uses since the last restock (L3133).
  pub fn uses(&self) -> u8 {
    self.uses
  }

  /// The demand: it grows when the trade sells more than half its uses,
  /// and falls when less (L3135).
  pub fn demand(&self) -> i32 {
    self.demand
  }

  /// Whether every use is spent, so the trade is locked until a restock
  /// (L3133).
  pub fn sold_out(&self) -> bool {
    self.uses >= self.trade.max_uses
  }

  /// Counts one use of the trade (L3133).
  ///
  /// # Panics
  ///
  /// When the offer is sold out, since a locked trade takes no use.
  pub(crate) fn record_use(&mut self) {
    assert!(!self.sold_out(), "a sold-out offer takes no use");
    self.uses += 1;
  }

  /// Restocks the offer (L3133, L3135): the demand changes by the uses
  /// minus the unused uses (uses minus (max uses minus uses)), and the
  /// uses reset to 0. Returns that change of demand.
  pub(crate) fn restock(&mut self) -> i32 {
    let max = i32::from(self.trade.max_uses);
    let used = i32::from(self.uses);
    let change = used - (max - used);
    self.demand += change;
    self.uses = 0;
    change
  }

  /// The payment at the current price (L3135). The first payment item
  /// takes the demand-based price, and the others keep their counts.
  ///
  /// APPROX: the reputation discount and the Hero of the Village
  /// adjustment (L3137, L3142) are not built, since gossip is not, so the
  /// special adjustment is 0.
  pub fn payment(&self, c: &Content) -> Vec<(ItemKind, u8)> {
    self
      .trade
      .pay
      .iter()
      .enumerate()
      .map(|(index, &(kind, count))| {
        if index == 0 {
          let limit = stack_limit(kind, c);
          let price =
            first_price(count, self.demand, self.trade.multiplier, limit);
          (kind, price)
        } else {
          (kind, count)
        }
      })
      .collect()
  }
}

/// The price of a first payment item (L3135): the base count, plus the
/// demand part `max(0, floor(base x demand x multiplier))`, kept between
/// 1 and the item's stack size.
fn first_price(
  base: u8,
  demand: i32,
  multiplier: PriceMultiplier,
  limit: u8,
) -> u8 {
  let demand_part =
    (f64::from(base) * f64::from(demand) * multiplier.value())
      .floor()
      .max(0.0);
  (f64::from(base) + demand_part).clamp(1.0, f64::from(limit)) as u8
}

/// The stack size of `kind`, which caps a price (L3135).
fn stack_limit(kind: ItemKind, c: &Content) -> u8 {
  ItemStack::of(kind, 1, c).max_stack(c)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Profession;

  /// The Cleric's first trade: 32 Rotten Flesh for 1 Emerald (L3172).
  fn rotten_flesh_offer() -> OfferState {
    OfferState::new(Profession::Cleric.trades(1)[0])
  }

  #[test]
  fn r431_a_new_offer_is_unused_with_no_demand() {
    let offer = rotten_flesh_offer();
    assert_eq!(offer.uses(), 0);
    assert_eq!(offer.demand(), 0);
    assert!(!offer.sold_out());
  }

  #[test]
  fn r431_the_price_is_the_base_count_at_no_demand() {
    // [L3135] With no demand the first item costs its listed count.
    let c = Content::get();
    let offer = rotten_flesh_offer();
    let pay = offer.payment(c);
    assert_eq!(
      pay,
      vec![(ItemKind::Food(haiku_content::FoodKind::RottenFlesh), 32)]
    );
  }

  #[test]
  fn r431_demand_raises_the_price_by_the_multiplier() {
    // [L3135] 32 + floor(32 x 10 x 0.05) = 32 + 16 = 48.
    let c = Content::get();
    let mut offer = rotten_flesh_offer();
    offer.demand = 10;
    let pay = offer.payment(c);
    assert_eq!(pay[0].1, 48);
  }

  #[test]
  fn r431_a_falling_demand_never_lowers_the_price_below_the_base() {
    // [L3135] The demand part is at least 0, so the base is the floor.
    let c = Content::get();
    let mut offer = rotten_flesh_offer();
    offer.demand = -40;
    assert_eq!(offer.payment(c)[0].1, 32);
  }

  #[test]
  fn r431_a_price_is_capped_at_one_stack() {
    // [L3135] Limited to the item's stack size, 64 for the Emerald.
    let c = Content::get();
    let mut offer = OfferState::new(Profession::Librarian.trades(1)[1]);
    offer.demand = 10_000;
    let pay = offer.payment(c);
    assert_eq!(pay[0], (ItemKind::Emerald, 64));
  }

  #[test]
  fn r431_a_restock_moves_the_demand_by_uses_minus_unused() {
    // [L3135] Redstone trade, max 12: 4 used moves the demand by
    // 4 - (12 - 4) = -4; a full 12 used moves it by 12 - 0 = 12.
    let redstone = Profession::Cleric.trades(1)[1];
    let mut offer = OfferState::new(redstone);
    offer.uses = 4;
    assert_eq!(offer.restock(), -4);
    assert_eq!(offer.demand(), -4);
    assert_eq!(offer.uses(), 0);
    let mut full = OfferState::new(redstone);
    full.uses = 12;
    assert_eq!(full.restock(), 12);
    assert_eq!(full.demand(), 12);
  }

  #[test]
  #[should_panic(expected = "a sold-out offer takes no use")]
  fn r431_a_sold_out_offer_takes_no_use() {
    let mut offer = rotten_flesh_offer();
    offer.uses = offer.trade().max_uses;
    offer.record_use();
  }
}
