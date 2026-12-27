//! OfferState: one offer a villager holds, with its price, goods and
//! counters (villager document, section 3, Offer, and 10.2 to 10.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, DecodeContext, PriceMultiplier, Trade};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::shown_price::shown_price;
use crate::{ItemStack, TradeTerms};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The longest record of one offer in a save, in bytes: three item slots
/// and the counters. Our own limit; the names of the items are at most 256
/// bytes each.
const MAX_RECORD_BYTES: usize = 4096;

/// The experience of an offer whose record ends before it: the default of
/// a trade (L3129).
const DEFAULT_XP: u8 = 1;

/// The disk codes of the multipliers, by index; append-only.
const MULTIPLIERS: [PriceMultiplier; 2] =
  [PriceMultiplier::Ordinary, PriceMultiplier::Equipment];

/// Field name for an offer that wants or gives an empty slot.
const EMPTY_FIELD: &str = "empty slot in an offer";

/// Field name for an offer with no uses, or taken more often than its uses.
const USES_FIELD: &str = "uses of an offer";

/// Field name for a multiplier code no multiplier has.
const MULTIPLIER_FIELD: &str = "multiplier of an offer";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One concrete trade of a villager (villager document, section 3; R431,
/// R573): what it wants, what it gives, and its counters.
///
/// The goods and the base price were rolled when the offer was drawn and
/// never change. Only the taken count and the demand move.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferState {
  /// The first wanted item. Its count is the base price p (10.3).
  wants: ItemStack,
  /// The second wanted item, whose count never changes.
  also: Option<ItemStack>,
  /// The item given.
  gives: ItemStack,
  /// How many times the offer can be taken before it locks (Uses).
  max_uses: u8,
  /// How many times it was taken since the last restock.
  taken: u8,
  /// The demand D, which may be negative (10.5).
  demand: i32,
  /// The villager experience of one trade (6.3).
  xp: u8,
  /// The multiplier m of demand and reputation (10.3).
  multiplier: PriceMultiplier,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OfferState {
  /// A new offer from the pool entry `trade`, with the base price `price`
  /// and the goods `gives` after their random parts, never taken and with
  /// no demand.
  ///
  /// # Panics
  ///
  /// When `price` is 0 or above a stack of the wanted item.
  pub(crate) fn new(
    trade: &Trade,
    price: u8,
    gives: ItemStack,
    c: &Content,
  ) -> OfferState {
    OfferState {
      wants: ItemStack::of(trade.wants.0, price, c),
      also: trade.also.map(|(kind, count)| ItemStack::of(kind, count, c)),
      gives,
      max_uses: trade.max_uses,
      taken: 0,
      demand: 0,
      xp: trade.xp,
      multiplier: trade.multiplier,
    }
  }

  /// The first wanted item, with the base price as its count.
  pub fn wants(&self) -> &ItemStack {
    &self.wants
  }

  /// The second wanted item, if the offer has one.
  pub fn also(&self) -> Option<&ItemStack> {
    self.also.as_ref()
  }

  /// The item the villager gives.
  pub fn gives(&self) -> &ItemStack {
    &self.gives
  }

  /// How many times the offer can be taken before it locks.
  pub fn max_uses(&self) -> u8 {
    self.max_uses
  }

  /// The taken count: the uses since the last restock.
  pub fn uses(&self) -> u8 {
    self.taken
  }

  /// The demand: it grows when the offer sells more than half its uses,
  /// and falls when less (10.5).
  pub fn demand(&self) -> i32 {
    self.demand
  }

  /// The villager experience of one trade (6.3).
  pub fn xp(&self) -> u8 {
    self.xp
  }

  /// The multiplier of demand and reputation (10.3).
  pub fn multiplier(&self) -> PriceMultiplier {
    self.multiplier
  }

  /// Whether every use is spent, so the offer is locked until a restock
  /// (10.4).
  pub fn sold_out(&self) -> bool {
    self.taken >= self.max_uses
  }

  /// Counts one trade (10.4, step 2).
  ///
  /// # Panics
  ///
  /// When the offer is sold out, since a locked offer takes no use.
  pub(crate) fn record_use(&mut self) {
    assert!(!self.sold_out(), "a sold-out offer takes no use");
    self.taken += 1;
  }

  /// One restock (10.5): the demand becomes D + 2 x T - U for the taken
  /// count T and the uses U, and the taken count becomes 0.
  pub(crate) fn restock(&mut self) {
    let change = 2 * i32::from(self.taken) - i32::from(self.max_uses);
    self.demand = self.demand.saturating_add(change);
    self.taken = 0;
  }

  /// Makes up `missed` restocks of a period that ended (10.5): the taken
  /// count becomes 0 first, then the demand falls by U for each of them.
  pub(crate) fn make_up(&mut self, missed: u8) {
    self.taken = 0;
    let fall = i32::from(missed) * i32::from(self.max_uses);
    self.demand = self.demand.saturating_sub(fall);
  }

  /// What the player of `terms` pays: the first wanted item at the price
  /// shown (`shown_price`), then the second one, whose count never changes
  /// (10.3).
  pub fn payment(&self, terms: &TradeTerms, c: &Content) -> Vec<ItemStack> {
    let mut first = self.wants.clone();
    first.count = shown_price(
      self.wants.count,
      self.multiplier,
      self.demand,
      terms.reputation,
      terms.hero_level,
      self.wants.max_stack(c),
    );
    let mut all = vec![first];
    all.extend(self.also.clone());
    all
  }

  /// Writes the offer as one record with its length in front (R573): the
  /// wanted slots, the given slot and the uses, then the taken count, the
  /// demand, the experience and the multiplier. A later field goes to the
  /// end of the record.
  ///
  /// # Panics
  ///
  /// When an item is not registered.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    let mut record = BinWriter::new();
    ItemStack::encode_slot(&Some(self.wants.clone()), &mut record, c);
    record.bool(self.also.is_some());
    if self.also.is_some() {
      ItemStack::encode_slot(&self.also, &mut record, c);
    }
    ItemStack::encode_slot(&Some(self.gives.clone()), &mut record, c);
    record.u8(self.max_uses);
    record.u8(self.taken);
    record.i32(self.demand);
    record.u8(self.xp);
    let code = MULTIPLIERS
      .iter()
      .position(|&m| m == self.multiplier)
      .expect("every multiplier has a code");
    record.u8(u8::try_from(code).expect("two codes fit a byte"));
    w.bytes(&record.into_bytes());
  }

  /// Reads one offer that `encode` wrote. `Ok(None)` is an offer with an
  /// item the catalog lacks: the name goes to `ctx.unknown_items`, as for
  /// any slot, and the offer is dropped.
  ///
  /// A record that ends early lacks the fields a later form added. They
  /// take these defaults: never taken, no demand, 1 experience, and the
  /// multiplier 0.05.
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for an empty slot, for no uses, for a
  /// taken count above the uses, or for an unknown multiplier.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Option<OfferState>, CodecError> {
    let mut r = BinReader::new(r.bytes(MAX_RECORD_BYTES)?);
    let Some(wants) = named_slot(&mut r, ctx)? else {
      return Ok(None);
    };
    let also = if r.bool()? {
      let Some(second) = named_slot(&mut r, ctx)? else {
        return Ok(None);
      };
      Some(second)
    } else {
      None
    };
    let Some(gives) = named_slot(&mut r, ctx)? else {
      return Ok(None);
    };
    let max_uses = r.u8()?;
    let taken = if r.remaining() > 0 { r.u8()? } else { 0 };
    let demand = if r.remaining() > 0 { r.i32()? } else { 0 };
    let xp = if r.remaining() > 0 { r.u8()? } else { DEFAULT_XP };
    let code = if r.remaining() > 0 { r.u8()? } else { 0 };
    r.finish()?;
    if max_uses == 0 || taken > max_uses {
      return Err(CodecError::InvalidValue {
        what: USES_FIELD,
        value: u64::from(taken),
      });
    }
    let multiplier = *MULTIPLIERS.get(usize::from(code)).ok_or(
      CodecError::InvalidValue {
        what: MULTIPLIER_FIELD,
        value: u64::from(code),
      },
    )?;
    Ok(Some(OfferState {
      wants,
      also,
      gives,
      max_uses,
      taken,
      demand,
      xp,
      multiplier,
    }))
  }
}

/// Reads a slot that must hold a stack: `Ok(None)` only for an item the
/// catalog lacks, whose name `decode_slot` notes in `ctx`.
///
/// # Errors
///
/// Any error of `decode_slot`; `InvalidValue` for an empty slot.
fn named_slot(
  r: &mut BinReader<'_>,
  ctx: &mut DecodeContext,
) -> Result<Option<ItemStack>, CodecError> {
  let before = ctx.unknown_items.len();
  let stack = ItemStack::decode_slot(r, ctx)?;
  if stack.is_none() && ctx.unknown_items.len() == before {
    return Err(CodecError::InvalidValue {
      what: EMPTY_FIELD,
      value: 0,
    });
  }
  Ok(stack)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    Enchantment, FoodKind, ItemKind, Profession, TradeSwitches,
    VillagerType,
  };

  /// The terms of a stranger in the plains.
  fn stranger() -> TradeTerms {
    TradeTerms::new(VillagerType::Plains, TradeSwitches::default())
  }

  /// The offer of the Cleric's level 1 row `row`, whose goods are plain.
  fn cleric_offer(row: usize) -> OfferState {
    let c = Content::get();
    let trade = Profession::Cleric.trades(1, TradeSwitches::default())[row];
    let (kind, count) = trade.gives.item();
    let gives = ItemStack::of(kind, count, c);
    OfferState::new(&trade, trade.wants.1, gives, c)
  }

  /// The Cleric's first trade: 32 Rotten Flesh for 1 Emerald (L3172).
  fn rotten_flesh_offer() -> OfferState {
    cleric_offer(0)
  }

  /// A Librarian's book: 38 emeralds and a book for Unbreaking III.
  fn book_offer() -> OfferState {
    let c = Content::get();
    let trade = Profession::Librarian.trades(1, TradeSwitches::default())[2];
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c)
      .with_enchants(vec![(Enchantment::Unbreaking, 3)], c);
    OfferState::new(&trade, 38, book, c)
  }

  /// The record of `offer` in a save, with its length in front.
  fn bytes_of(offer: &OfferState) -> Vec<u8> {
    let mut w = BinWriter::new();
    offer.encode(&mut w, Content::get());
    w.into_bytes()
  }

  /// The offer read back from `bytes`, which it must use up.
  fn read(bytes: &[u8]) -> Result<Option<OfferState>, CodecError> {
    let mut ctx = DecodeContext::new(Content::get());
    let mut r = BinReader::new(bytes);
    let offer = OfferState::decode(&mut r, &mut ctx)?;
    r.finish()?;
    Ok(offer)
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
    let pay = rotten_flesh_offer().payment(&stranger(), c);
    let rotten = ItemKind::Food(FoodKind::RottenFlesh);
    assert_eq!(pay, vec![ItemStack::of(rotten, 32, c)]);
  }

  #[test]
  fn r431_demand_raises_the_price_by_the_multiplier() {
    // [L3135] 32 + floor(32 x 10 x 0.05) = 32 + 16 = 48.
    let mut offer = rotten_flesh_offer();
    offer.demand = 10;
    assert_eq!(offer.payment(&stranger(), Content::get())[0].count, 48);
  }

  #[test]
  fn r431_a_falling_demand_never_lowers_the_price_below_the_base() {
    // [L3135] The demand part is at least 0, so the base is the floor.
    let mut offer = rotten_flesh_offer();
    offer.demand = -40;
    assert_eq!(offer.payment(&stranger(), Content::get())[0].count, 32);
  }

  #[test]
  fn r431_a_price_is_capped_at_one_stack() {
    // [L3135] Limited to the item's stack size, 64 for the Emerald.
    let c = Content::get();
    let mut offer = book_offer();
    offer.demand = 10_000;
    let pay = offer.payment(&stranger(), c);
    assert_eq!(pay[0], ItemStack::of(ItemKind::Emerald, 64, c));
  }

  #[test]
  fn r573_only_the_first_wanted_item_changes_price() {
    // Villager document 10.3: a reputation of 125 at the multiplier 0.2
    // takes 25 off the emeralds. The book beside them stays 1.
    let c = Content::get();
    let mut terms = stranger();
    terms.reputation = 125;
    let pay = book_offer().payment(&terms, c);
    let want = vec![
      ItemStack::of(ItemKind::Emerald, 13, c),
      ItemStack::of(ItemKind::Book, 1, c),
    ];
    assert_eq!(pay, want);
  }

  #[test]
  fn r431_a_restock_moves_the_demand_by_uses_minus_unused() {
    // [L3135] Redstone trade, max 12: 4 used moves the demand by
    // 4 - (12 - 4) = -4; a full 12 used moves it by 12 - 0 = 12.
    let mut offer = cleric_offer(1);
    offer.taken = 4;
    offer.restock();
    assert_eq!(offer.demand(), -4);
    assert_eq!(offer.uses(), 0);
    let mut full = cleric_offer(1);
    full.taken = 12;
    full.restock();
    assert_eq!(full.demand(), 12);
  }

  #[test]
  fn r573_test_20_a_restock_after_12_6_and_0_trades() {
    // Villager document 14.2, test 20: 12 uses and demand 0.
    for (trades, demand) in [(12, 12), (6, 0), (0, -12)] {
      let mut offer = cleric_offer(1);
      assert_eq!((offer.max_uses(), offer.demand()), (12, 0));
      for _ in 0..trades {
        offer.record_use();
      }
      offer.restock();
      assert_eq!((offer.demand(), offer.uses()), (demand, 0), "{trades}");
    }
  }

  #[test]
  fn r573_two_missed_restocks_take_twice_the_uses_off_the_demand() {
    // Villager document 10.5: the taken count becomes 0 first, so the
    // trades of the old period do not raise the demand.
    let mut offer = cleric_offer(1);
    offer.taken = 9;
    offer.make_up(2);
    assert_eq!((offer.demand(), offer.uses()), (-24, 0));
  }

  #[test]
  #[should_panic(expected = "a sold-out offer takes no use")]
  fn r431_a_sold_out_offer_takes_no_use() {
    let mut offer = rotten_flesh_offer();
    offer.taken = offer.max_uses();
    offer.record_use();
  }

  #[test]
  fn r573_an_offer_round_trips_with_its_goods_and_counters() {
    let mut offer = book_offer();
    offer.taken = 5;
    offer.demand = -24;
    assert_eq!(read(&bytes_of(&offer)), Ok(Some(offer)));
    let plain = rotten_flesh_offer();
    assert_eq!(read(&bytes_of(&plain)), Ok(Some(plain)));
  }

  #[test]
  fn r573_a_short_record_takes_the_stated_defaults() {
    // The counters are the last 7 bytes: taken 1, demand 4, experience 1
    // and multiplier 1. A record that ends before them still loads.
    let mut offer = book_offer();
    offer.taken = 5;
    offer.demand = 30;
    let full = bytes_of(&offer);
    let body = &full[4..full.len() - 7];
    let mut w = BinWriter::new();
    w.bytes(body);
    let old = read(&w.into_bytes()).expect("reads").expect("an offer");
    assert_eq!((old.uses(), old.demand(), old.xp()), (0, 0, DEFAULT_XP));
    assert_eq!(old.multiplier(), PriceMultiplier::Ordinary);
    assert_eq!(old.gives(), offer.gives());
    assert_eq!(old.wants(), offer.wants());
    assert_eq!(old.also(), offer.also());
    assert_eq!(old.max_uses(), offer.max_uses());
  }

  #[test]
  fn r573_a_taken_count_above_the_uses_is_refused() {
    let mut offer = cleric_offer(1);
    offer.taken = 13;
    assert_eq!(
      read(&bytes_of(&offer)),
      Err(CodecError::InvalidValue {
        what: USES_FIELD,
        value: 13,
      })
    );
  }

  #[test]
  fn r573_an_offer_of_an_unknown_item_is_dropped_and_noted() {
    // The wanted item's name is the first name of the record: the length
    // of the record is 4 bytes, the slot tag 1 and the name's length 4.
    let mut bytes = bytes_of(&cleric_offer(1));
    assert_eq!(&bytes[9..16], b"emerald");
    bytes[9] = b'x';
    let mut ctx = DecodeContext::new(Content::get());
    let mut r = BinReader::new(&bytes);
    assert_eq!(OfferState::decode(&mut r, &mut ctx), Ok(None));
    assert_eq!(r.finish(), Ok(()), "the whole record is used up");
    assert_eq!(ctx.unknown_items, ["xmerald".to_string()]);
  }
}
