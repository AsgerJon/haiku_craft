//! TradeList: a villager's profession, level, trade experience, and offers
//! (Spec 7.11.2, 7.11.3, 7.11.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, Profession, Trade, TOP_LEVEL};
use haiku_core::Rng;

use crate::{ItemStack, OfferState, PlayerInventory, TradeDone, TradeError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Trades drawn from the pool each time a level is reached: almost always
/// 2 (L3127). The Librarian's top level has up to 3 and only 2 rows, so
/// it draws 2 too.
pub const PICKS: usize = 2;

/// The total trade experience to reach each level from the one before:
/// 1 to 2 at 10, 2 to 3 at 70, 3 to 4 at 150, and 4 to 5 at 250 (L3126).
const LEVEL_XP: [u32; 4] = [10, 70, 150, 250];

/// The names of the five levels, from Novice to Master (L3122).
const LEVEL_NAMES: [&str; 5] =
  ["Novice", "Apprentice", "Journeyman", "Expert", "Master"];

/// Ticks in a day, which a restock counts a new day by (L3449).
pub const DAY_TICKS: u64 = 24_000;

/// Ticks after the last restock when a restock period ends, and the count
/// of restocks starts again (L3133).
const PERIOD_TICKS: u64 = 12_000;

/// Ticks that must pass after the last restock before the next, when one
/// has happened in the period (L3133).
const RESTOCK_GAP_TICKS: u64 = 2_400;

/// Restocks a villager makes in one period (L3133).
const MAX_RESTOCKS: u8 = 2;

/// Experience orbs a trade gives the player: 3 plus 0 to 3, so 3 to 6
/// (L3128).
const ORBS_LOW: i32 = 3;

/// The largest experience orb count a trade gives (L3128).
const ORBS_HIGH: i32 = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The trades of one villager with a profession: its level, the trade
/// experience, the offers drawn for each level, and its restocks
/// (Spec 7.11.2, 7.11.3).
///
/// APPROX: the list is held by the villager while the trading screen is
/// open and written back when it closes. Its profession comes from the
/// workstations near the villager when the screen first opens. The
/// villager's trades are not saved, so a reload draws them again (a gap).
#[derive(Clone, Debug, PartialEq)]
pub struct TradeList {
  profession: Profession,
  level: u8,
  xp: u32,
  offers: Vec<OfferState>,
  restocks: u8,
  last_restock: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The name of `level`, from Novice (1) to Master (5) (L3122).
///
/// # Panics
///
/// When `level` is outside 1 to 5.
pub fn level_name(level: u8) -> &'static str {
  assert!(
    (1..=TOP_LEVEL).contains(&level),
    "a level is 1 to {TOP_LEVEL}, not {level}"
  );
  LEVEL_NAMES[usize::from(level - 1)]
}

impl TradeList {
  /// A villager of `profession` at level 1, with the first two offers drawn
  /// from its pool (L3127).
  pub fn new(profession: Profession, rng: &mut Rng) -> TradeList {
    let mut list = TradeList {
      profession,
      level: 1,
      xp: 0,
      offers: Vec::new(),
      restocks: 0,
      last_restock: None,
    };
    list.draw(rng);
    list
  }

  /// The profession of this villager (L3104).
  pub fn profession(&self) -> Profession {
    self.profession
  }

  /// The level, from 1 to 5 (L3122).
  pub fn level(&self) -> u8 {
    self.level
  }

  /// The total trade experience (L3126).
  pub fn xp(&self) -> u32 {
    self.xp
  }

  /// The offers, in the order they were drawn: the first level's, then
  /// each later level's (L3127).
  pub fn offers(&self) -> &[OfferState] {
    &self.offers
  }

  /// The restocks made in the current period (L3133).
  pub fn restocks(&self) -> u8 {
    self.restocks
  }

  /// Completes the trade at offer `index` for `inv` (Spec 7.11.5).
  ///
  /// The payment is taken and the result put into the inventory, both
  /// or neither. The offer counts a use, the trade experience is added,
  /// and the villager levels up when its total reaches the next mark
  /// (L3126). A refused trade changes nothing.
  ///
  /// # Errors
  ///
  /// `NoOffer` for an index past the offers, `SoldOut` for a locked
  /// offer, `NotPaid` when a payment item is short, and `NoRoom` when
  /// the result does not fit after the payment is taken.
  ///
  /// # Panics
  ///
  /// When an item of a trade is not registered, which cannot happen.
  pub fn trade(
    &mut self,
    index: usize,
    inv: &mut PlayerInventory,
    c: &Content,
    rng: &mut Rng,
  ) -> Result<TradeDone, TradeError> {
    let offer = self.offers.get(index).ok_or(TradeError::NoOffer)?;
    if offer.sold_out() {
      return Err(TradeError::SoldOut);
    }
    let trade: Trade = offer.trade();
    let payment = offer.payment(c);
    let mut after = inv.clone();
    for (kind, count) in payment {
      let id = c.items.id(kind);
      if after.count(id) < u32::from(count) {
        return Err(TradeError::NotPaid);
      }
      after.remove(Some(id), u32::from(count));
    }
    let (kind, count) = trade.gives;
    if after.insert(ItemStack::of(kind, count, c), c).is_some() {
      return Err(TradeError::NoRoom);
    }
    *inv = after;
    self.offers[index].record_use();
    let orbs = rng.range_i32(ORBS_LOW, ORBS_HIGH);
    self.xp += u32::from(trade.xp);
    let levelled = self.level_up(rng);
    Ok(TradeDone {
      orbs: u32::try_from(orbs).expect("orbs are never negative"),
      levelled,
    })
  }

  /// Restocks the offers at tick `now`, if the rule allows it (L3133,
  /// L3135), and returns whether it happened.
  ///
  /// A restock needs at least one used trade. The first restock of a
  /// period is always allowed, and up to two happen per period, with more
  /// than 2,400 ticks since the last one. The period ends 12,000 ticks
  /// after the last restock, or when a new day starts (L3449), and then
  /// the count starts again. A restock moves each offer's demand and
  /// resets its uses.
  ///
  /// APPROX: the restock is checked when the screen opens, not each tick,
  /// and the restocks a villager missed while unloaded are not caught up
  /// (a gap).
  pub fn refresh(&mut self, now: u64) -> bool {
    if let Some(last) = self.last_restock {
      let elapsed = now.saturating_sub(last);
      let new_day = now / DAY_TICKS != last / DAY_TICKS;
      if elapsed >= PERIOD_TICKS || new_day {
        self.restocks = 0;
      }
    }
    let used = self.offers.iter().any(|offer| offer.uses() > 0);
    let spaced = match self.last_restock {
      None => true,
      Some(last) => now.saturating_sub(last) > RESTOCK_GAP_TICKS,
    };
    let allowed = used
      && (self.restocks == 0 || (self.restocks < MAX_RESTOCKS && spaced));
    if !allowed {
      return false;
    }
    for offer in &mut self.offers {
      offer.restock();
    }
    self.restocks += 1;
    self.last_restock = Some(now);
    true
  }

  /// Raises the level while the experience reaches the next mark, drawing
  /// each new level's offers (L3126, L3127). Returns whether it rose.
  fn level_up(&mut self, rng: &mut Rng) -> bool {
    let mut levelled = false;
    while self.level < TOP_LEVEL
      && self.xp >= LEVEL_XP[usize::from(self.level - 1)]
    {
      self.level += 1;
      self.draw(rng);
      levelled = true;
    }
    levelled
  }

  /// Draws `PICKS` trades for the current level from its pool, at random
  /// and without repeats. A pool with fewer rows gives all of them (L3127).
  fn draw(&mut self, rng: &mut Rng) {
    let mut pool: Vec<Trade> = self.profession.trades(self.level).to_vec();
    for _ in 0..PICKS {
      if pool.is_empty() {
        break;
      }
      let last = i32::try_from(pool.len() - 1).expect("a pool is small");
      let pick = rng.range_i32(0, last);
      let pick = usize::try_from(pick).expect("a pick is not negative");
      self.offers.push(OfferState::new(pool.swap_remove(pick)));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{FoodKind, ItemKind};

  /// A Cleric: its level-1 pool is two rows, so both are always drawn.
  fn cleric(seed: u64) -> TradeList {
    TradeList::new(Profession::Cleric, &mut Rng::new(seed))
  }

  /// The index of the offer whose payment begins with `kind`.
  fn index_paying(list: &TradeList, kind: ItemKind) -> usize {
    list
      .offers()
      .iter()
      .position(|o| o.trade().pay[0].0 == kind)
      .expect("the offer is drawn")
  }

  /// `count` of `kind` put into `inv`, with the item registry of `c`.
  fn stock(
    inv: &mut PlayerInventory,
    kind: ItemKind,
    count: u8,
    c: &Content,
  ) {
    let rest = inv.insert(ItemStack::of(kind, count, c), c);
    assert!(rest.is_none(), "the test stock fits");
  }

  fn rotten_flesh() -> ItemKind {
    ItemKind::Food(FoodKind::RottenFlesh)
  }

  #[test]
  fn r431_a_new_villager_draws_two_level_one_offers() {
    let list = TradeList::new(Profession::Armorer, &mut Rng::new(7));
    assert_eq!(list.level(), 1);
    assert_eq!(list.xp(), 0);
    assert_eq!(list.offers().len(), 2);
  }

  #[test]
  fn r431_the_draw_has_no_repeats() {
    for seed in 0..50 {
      let list = TradeList::new(Profession::Armorer, &mut Rng::new(seed));
      let (a, b) = (list.offers()[0].trade(), list.offers()[1].trade());
      assert_ne!(a, b, "seed {seed} drew one trade twice");
    }
  }

  #[test]
  fn r431_a_trade_needs_the_payment() {
    // [L3172] 32 Rotten Flesh for 1 Emerald: none held, so nothing moves.
    let c = Content::get();
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    let index = index_paying(&list, rotten_flesh());
    let before = inv.clone();
    let result = list.trade(index, &mut inv, c, &mut Rng::new(1));
    assert_eq!(result, Err(TradeError::NotPaid));
    assert_eq!(inv, before);
    assert_eq!(list.offers()[index].uses(), 0);
  }

  #[test]
  fn r431_a_trade_gives_the_output_items() {
    // [L3172] 32 Rotten Flesh become one Emerald; the offer counts a use.
    let c = Content::get();
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    stock(&mut inv, rotten_flesh(), 32, c);
    let index = index_paying(&list, rotten_flesh());
    let done = list.trade(index, &mut inv, c, &mut Rng::new(1));
    let done = done.expect("the payment is held");
    assert!((3..=6).contains(&done.orbs), "orbs {}", done.orbs);
    assert_eq!(inv.count(c.items.id(rotten_flesh())), 0);
    assert_eq!(inv.count(c.items.id(ItemKind::Emerald)), 1);
    assert_eq!(list.offers()[index].uses(), 1);
    assert_eq!(list.xp(), 2);
  }

  #[test]
  fn r431_a_sold_out_offer_is_not_taken() {
    // [L3133] A trade locks at its max uses, and takes nothing more.
    let c = Content::get();
    let mut list = cleric(3);
    let index = index_paying(&list, rotten_flesh());
    while !list.offers[index].sold_out() {
      list.offers[index].record_use();
    }
    let mut inv = PlayerInventory::new();
    stock(&mut inv, rotten_flesh(), 32, c);
    let before = inv.clone();
    let result = list.trade(index, &mut inv, c, &mut Rng::new(1));
    assert_eq!(result, Err(TradeError::SoldOut));
    assert_eq!(inv, before);
  }

  #[test]
  fn r431_a_missing_offer_index_is_refused() {
    let c = Content::get();
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    let result = list.trade(9, &mut inv, c, &mut Rng::new(1));
    assert_eq!(result, Err(TradeError::NoOffer));
  }

  #[test]
  fn r431_a_result_that_does_not_fit_refuses_the_trade() {
    // [L3172] Every storage slot is full. The payment of 32 takes part of
    // the 40 rotten flesh, and the slot stays held, so no room is left.
    let c = Content::get();
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    let storage: Vec<usize> = PlayerInventory::HOTBAR
      .chain(PlayerInventory::MAIN)
      .collect();
    for (n, &slot) in storage.iter().enumerate() {
      let stack = if n == 0 {
        ItemStack::of(rotten_flesh(), 40, c)
      } else {
        ItemStack::of(ItemKind::Stick, 64, c)
      };
      *inv.slot_mut(slot) = Some(stack);
    }
    let index = index_paying(&list, rotten_flesh());
    let before = inv.clone();
    let result = list.trade(index, &mut inv, c, &mut Rng::new(1));
    assert_eq!(result, Err(TradeError::NoRoom));
    assert_eq!(inv, before);
  }

  #[test]
  fn r431_the_level_rises_at_ten_experience() {
    // [L3126] Level 1 to 2 at 10 total experience. The redstone trade
    // gives 1 experience, so 9 before it is the mark.
    let c = Content::get();
    let mut list = cleric(3);
    list.xp = 9;
    let index = index_paying(&list, ItemKind::Emerald);
    let mut inv = PlayerInventory::new();
    stock(&mut inv, ItemKind::Emerald, 1, c);
    let done = list.trade(index, &mut inv, c, &mut Rng::new(1));
    assert!(done.expect("the emerald is held").levelled);
    assert_eq!(list.level(), 2);
    assert_eq!(list.offers().len(), 4, "two more offers for level 2");
  }

  #[test]
  fn r431_below_the_mark_the_level_holds() {
    // [L3126] Eight experience plus the redstone trade's one is nine.
    let c = Content::get();
    let mut list = cleric(3);
    list.xp = 8;
    let index = index_paying(&list, ItemKind::Emerald);
    let mut inv = PlayerInventory::new();
    stock(&mut inv, ItemKind::Emerald, 1, c);
    let done = list.trade(index, &mut inv, c, &mut Rng::new(1));
    assert!(!done.expect("the emerald is held").levelled);
    assert_eq!(list.level(), 1);
  }

  #[test]
  fn r431_a_restock_needs_a_used_trade() {
    let mut list = cleric(3);
    assert!(!list.refresh(0), "nothing was used");
    assert_eq!(list.restocks(), 0);
  }

  #[test]
  fn r431_a_restock_spacing_and_count_follow_the_spec() {
    // [L3133] The first restock of a period is free. The next needs more
    // than 2,400 ticks, at most two per period, and the period ends at
    // 12,000 ticks after the last restock.
    let mut list = cleric(3);
    list.offers[0].record_use();
    assert!(list.refresh(100), "the first restock");
    assert_eq!(list.restocks(), 1);
    list.offers[0].record_use();
    assert!(!list.refresh(100 + 2_400), "2,400 is not more than 2,400");
    assert!(list.refresh(100 + 2_401), "more than 2,400 later");
    assert_eq!(list.restocks(), 2);
    list.offers[0].record_use();
    assert!(!list.refresh(100 + 2_401 + 5_000), "two per period");
    assert!(
      list.refresh(100 + 2_401 + PERIOD_TICKS),
      "a new period after 12,000 ticks"
    );
    assert_eq!(list.restocks(), 1);
  }

  #[test]
  fn r431_a_new_day_starts_the_count_again() {
    // [L3133] A new day also starts the restock count again.
    let mut list = cleric(3);
    list.offers[0].record_use();
    assert!(list.refresh(DAY_TICKS - 10));
    list.offers[0].record_use();
    assert!(list.refresh(DAY_TICKS + 10_000), "a new day, far apart");
    assert_eq!(list.restocks(), 1);
  }

  #[test]
  fn r431_a_restock_moves_the_demand_and_resets_the_uses() {
    // [L3135] Four rotten flesh trades of a max of 16 move its demand by
    // 4 - (16 - 4) = -8.
    let c = Content::get();
    let mut list = cleric(3);
    let index = index_paying(&list, rotten_flesh());
    list.offers[index].record_use();
    list.offers[index].record_use();
    list.offers[index].record_use();
    list.offers[index].record_use();
    assert!(list.refresh(0));
    assert_eq!(list.offers()[index].demand(), -8);
    assert_eq!(list.offers()[index].uses(), 0);
    let pay = list.offers()[index].payment(c);
    assert_eq!(pay[0].1, 32, "a falling demand keeps the base count");
  }

  #[test]
  fn r431_the_level_names_run_novice_to_master() {
    assert_eq!(level_name(1), "Novice");
    assert_eq!(level_name(5), "Master");
  }

  #[test]
  #[should_panic(expected = "a level is 1 to 5, not 0")]
  fn r431_level_zero_has_no_name() {
    level_name(0);
  }
}
