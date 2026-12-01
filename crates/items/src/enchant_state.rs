//! EnchantState: the enchanting table's item and Lapis slots, its shelf
//! count, its enchantment seed, and its three offers (Spec 7.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::mix64;

use crate::enchant_table::{plan_offer, MAX_SHELF_POWER, OFFER_SLOTS};
use crate::{ItemStack, OfferPlan};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt that moves the enchantment seed on each purchase. APPROX: the
/// spec says only that the seed changes (L3079); the mixing is our own
/// (R333).
const ADVANCE_SALT: u64 = 0x9E37_79B9_7F4A_7C15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The enchanting table's item and Lapis slots, its bookshelf count,
/// its enchantment seed, and its three offers (Spec 7.9.2, 7.9.3).
///
/// The offers are built by `refresh` from the item, the shelf count,
/// and the seed. A blank offer, or no item, is `None`. A purchase moves
/// the seed (`advance_seed`), so the next offers differ.
#[derive(Clone, Debug, PartialEq)]
pub struct EnchantState {
  item: Option<ItemStack>,
  lapis: Option<ItemStack>,
  shelves: u8,
  seed: u64,
  offers: [Option<OfferPlan>; OFFER_SLOTS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EnchantState {
  /// An empty table with `shelves` bookshelves counted, and `seed`.
  ///
  /// # Panics
  ///
  /// When `shelves` is above 15 (L3073).
  pub(crate) fn new(shelves: u8, seed: u64) -> EnchantState {
    assert!(
      shelves <= MAX_SHELF_POWER,
      "at most {MAX_SHELF_POWER} shelves, not {shelves}"
    );
    EnchantState {
      item: None,
      lapis: None,
      shelves,
      seed,
      offers: std::array::from_fn(|_| None),
    }
  }

  /// The stack in the item slot, if any.
  pub fn item(&self) -> Option<ItemStack> {
    self.item.clone()
  }

  /// The stack in the Lapis Lazuli slot, if any.
  pub fn lapis(&self) -> Option<ItemStack> {
    self.lapis.clone()
  }

  /// The enchantment seed the offers are drawn from (Spec 7.9.2).
  pub fn seed(&self) -> u64 {
    self.seed
  }

  /// Offer `slot`, 1 to 3, or `None` when it is blank or the slot is
  /// out of range.
  pub fn offer(&self, slot: u8) -> Option<OfferPlan> {
    let index = usize::from(slot).checked_sub(1)?;
    self.offers.get(index)?.clone()
  }

  /// Puts `item` in the item slot. The offers follow at `refresh`.
  pub(crate) fn set_item(&mut self, item: Option<ItemStack>) {
    self.item = item;
  }

  /// Puts `lapis` in the Lapis Lazuli slot.
  pub(crate) fn set_lapis(&mut self, lapis: Option<ItemStack>) {
    self.lapis = lapis;
  }

  /// Empties the item slot and clears the offers.
  pub(crate) fn take_item(&mut self) -> Option<ItemStack> {
    self.offers = std::array::from_fn(|_| None);
    self.item.take()
  }

  /// Empties the Lapis Lazuli slot.
  pub(crate) fn take_lapis(&mut self) -> Option<ItemStack> {
    self.lapis.take()
  }

  /// Rebuilds the three offers from the item (Spec 7.9.2).
  ///
  /// The offers are blank with no item, and with an item that cannot
  /// take an enchantment (`ItemStack::takes_enchants`). Otherwise each
  /// offer is `plan_offer` for its slot.
  pub(crate) fn refresh(&mut self, c: &Content) {
    let seed = self.seed;
    let shelves = self.shelves;
    let kind = self
      .item
      .as_ref()
      .filter(|stack| stack.takes_enchants(c))
      .map(|stack| stack.def(c).kind);
    for (index, offer) in self.offers.iter_mut().enumerate() {
      let slot = u8::try_from(index + 1).expect("an offer slot fits a u8");
      *offer = kind.and_then(|k| plan_offer(seed, slot, k, shelves));
    }
  }

  /// Moves the seed on, after a purchase (Spec 7.9.2, L3079).
  pub(crate) fn advance_seed(&mut self) {
    self.seed = mix64(self.seed ^ ADVANCE_SALT);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Enchantment, ItemKind, ToolKind, ToolMaterial};

  fn content() -> &'static Content {
    Content::get()
  }

  fn sword() -> ItemStack {
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    ItemStack::of(kind, 1, content())
  }

  #[test]
  fn r333_no_item_means_no_offers() {
    let mut state = EnchantState::new(15, 9);
    state.refresh(content());
    for slot in 1..=3 {
      assert_eq!(state.offer(slot), None, "offer {slot} with no item");
    }
  }

  #[test]
  fn r333_the_first_offer_is_shown_for_an_enchantable_item() {
    // [L3078] offer 1 is never blank (level at least 1).
    for seed in 0..50_u64 {
      let mut state = EnchantState::new(0, seed);
      state.set_item(Some(sword()));
      state.refresh(content());
      assert!(state.offer(1).is_some(), "seed {seed}");
    }
  }

  #[test]
  fn r333_offers_outside_one_to_three_are_none() {
    let mut state = EnchantState::new(15, 3);
    state.set_item(Some(sword()));
    state.refresh(content());
    assert_eq!(state.offer(0), None, "slot 0 is not an offer");
    assert_eq!(state.offer(4), None, "slot 4 is not an offer");
  }

  #[test]
  fn r333_an_enchanted_item_gets_no_offers() {
    let mut state = EnchantState::new(15, 3);
    let enchanted =
      sword().with_enchants(vec![(Enchantment::Sharpness, 1)], content());
    state.set_item(Some(enchanted));
    state.refresh(content());
    for slot in 1..=3 {
      assert_eq!(state.offer(slot), None, "offer {slot} on enchanted");
    }
  }

  #[test]
  fn r333_the_seed_moves_on_each_advance() {
    // [L3079] the seed changes when the player enchants; APPROX on the
    // mixing (ADVANCE_SALT).
    let mut state = EnchantState::new(15, 42);
    let first = state.seed();
    state.advance_seed();
    let second = state.seed();
    state.advance_seed();
    assert_ne!(first, second, "one advance moves the seed");
    assert_ne!(second, state.seed(), "a second advance moves it again");
  }

  #[test]
  #[should_panic(expected = "at most 15 shelves, not 16")]
  fn r333_more_than_15_shelves_is_refused() {
    EnchantState::new(16, 0);
  }
}
