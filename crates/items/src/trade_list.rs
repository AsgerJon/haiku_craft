//! TradeList: a villager's profession, career level, experience, offers and
//! restocks (villager document, 6.3 and 10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, ContentCodec, DecodeContext, Profession, TradeSwitches,
  VillagerType, TOP_LEVEL,
};
use haiku_core::{BinReader, BinWriter, CodecError, Rng};

use crate::trade_draw::draw_offers;
use crate::{
  ItemStack, OfferState, PlayerInventory, RestockClock, TradeDone,
  TradeError, TradeTerms,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The total villager experience that each level above the first needs:
/// 10, 70, 150 and 250 (6.3).
const LEVEL_XP: [u32; 4] = [10, 70, 150, 250];

/// The names of the five levels, from Novice to Master (6.3).
const LEVEL_NAMES: [&str; 5] =
  ["Novice", "Apprentice", "Journeyman", "Expert", "Master"];

/// Ticks from the closing of the trading screen to each rise of the level
/// (6.3). The villager waits them in its own tick (R574).
pub const RISE_DELAY_TICKS: u32 = 40;

/// The least experience a trade gives the player (10.4, step 4).
const ORBS_LOW: u32 = 3;

/// How many outcomes that experience has, 3 to 6.
const ORBS_SPREAD: u32 = 4;

/// The experience added when the trade makes the villager rise a level
/// (10.4, step 4).
const ORBS_LEVEL: u32 = 5;

/// The first byte of the trades of a villager in a save (R573). A form that
/// cannot be told from this one by its length takes another number.
const FORM: u8 = 1;

/// Field name for a form this build does not know.
const FORM_FIELD: &str = "form of a villager's trades";

/// Field name for a profession code no profession has.
const PROFESSION_FIELD: &str = "profession of a villager";

/// Field name for a career level outside 1 to 5.
const LEVEL_FIELD: &str = "career level of a villager";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The trades of one villager with a profession: its career level, its
/// experience, the offers it has, and its restocks (villager document, 6.3
/// and 10; R431, R573).
///
/// APPROX: the list is held by the menu while the trading screen is open
/// and written back when it closes. The villager draws it when it takes the
/// profession of a job site (R574).
#[derive(Clone, Debug, PartialEq)]
pub struct TradeList {
  profession: Profession,
  level: u8,
  xp: u32,
  offers: Vec<OfferState>,
  clock: RestockClock,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The name of `level`, from Novice (1) to Master (5) (6.3).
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

/// The career level that `xp` villager experience earns, 1 to 5 (6.3).
pub fn career_level(xp: u32) -> u8 {
  let passed = LEVEL_XP.iter().filter(|&&mark| xp >= mark).count();
  1 + u8::try_from(passed).expect("there are four marks")
}

impl TradeList {
  /// The trades of a new Novice of `profession`, a villager of the biome
  /// type `home`, with the offers of level 1 drawn by the switches of the
  /// world (10.1).
  pub fn new(
    profession: Profession,
    home: VillagerType,
    switches: TradeSwitches,
    c: &Content,
    rng: &mut Rng,
  ) -> TradeList {
    TradeList {
      profession,
      level: 1,
      xp: 0,
      offers: draw_offers(profession, 1, home, switches, c, rng),
      clock: RestockClock::new(),
    }
  }

  /// The profession of this villager.
  pub fn profession(&self) -> Profession {
    self.profession
  }

  /// The career level, from 1 to 5 (6.3).
  pub fn level(&self) -> u8 {
    self.level
  }

  /// The total villager experience (6.3).
  pub fn xp(&self) -> u32 {
    self.xp
  }

  /// Whether the villager has ever traded, which makes its profession and
  /// its offers permanent (6.2). Every trade gives experience.
  pub fn has_traded(&self) -> bool {
    self.xp > 0
  }

  /// The offers, in the order they were drawn: the first level's, then
  /// each later level's below them (6.3).
  pub fn offers(&self) -> &[OfferState] {
    &self.offers
  }

  /// The restocks made in the current period (10.5).
  pub fn restocks(&self) -> u8 {
    self.clock.made()
  }

  /// Completes the trade at offer `index` for `inv` at the price of `terms`
  /// (10.4).
  ///
  /// The wanted items are taken and the given ones put into the inventory,
  /// both or neither. The offer counts the trade, and the villager gains
  /// its experience. The player gets 3 to 6 experience, and 5 more when
  /// the villager earns a level with it. The level itself rises later
  /// (`rise`). A refused trade changes nothing.
  ///
  /// # Errors
  ///
  /// `NoOffer` for an index past the offers, `SoldOut` for a locked
  /// offer, `NotPaid` when a wanted item is short, and `NoRoom` when
  /// the result does not fit after the payment is taken.
  pub fn trade(
    &mut self,
    index: usize,
    terms: &TradeTerms,
    inv: &mut PlayerInventory,
    c: &Content,
    rng: &mut Rng,
  ) -> Result<TradeDone, TradeError> {
    let offer = self.offers.get(index).ok_or(TradeError::NoOffer)?;
    if offer.sold_out() {
      return Err(TradeError::SoldOut);
    }
    let mut after = inv.clone();
    for wanted in offer.payment(terms, c) {
      if !take_payment(&mut after, &wanted, c) {
        return Err(TradeError::NotPaid);
      }
    }
    if after.insert(offer.gives().clone(), c).is_some() {
      return Err(TradeError::NoRoom);
    }
    let gained = u32::from(offer.xp());
    *inv = after;
    self.offers[index].record_use();
    let before = career_level(self.xp);
    self.xp = self.xp.saturating_add(gained);
    let levelled = career_level(self.xp) > before;
    let mut orbs = ORBS_LOW + rng.below(ORBS_SPREAD);
    if levelled {
      orbs += ORBS_LEVEL;
    }
    Ok(TradeDone { orbs, levelled })
  }

  /// Whether the experience has earned a level that the villager does not
  /// have yet (6.3).
  pub fn rise_due(&self) -> bool {
    self.level < career_level(self.xp)
  }

  /// Raises the level by one, when a level is due, and adds the offers of
  /// the new level below the old ones (6.3, 10.1). The old offers stay as
  /// they are. Returns whether the level rose.
  pub fn rise(
    &mut self,
    home: VillagerType,
    switches: TradeSwitches,
    c: &Content,
    rng: &mut Rng,
  ) -> bool {
    if !self.rise_due() {
      return false;
    }
    self.level += 1;
    let drawn =
      draw_offers(self.profession, self.level, home, switches, c, rng);
    self.offers.extend(drawn);
    true
  }

  /// One visit of the villager to its job site at game time `now` on day
  /// `day`: makes up the restocks that the last period lacked, or restocks,
  /// as the clock allows (10.5, `RestockClock::look`). Returns whether the
  /// offers changed.
  ///
  /// The villager calls it while it works at its job site (R574).
  pub fn refresh(&mut self, now: u64, day: u64) -> bool {
    let taken = self.offers.iter().any(|offer| offer.uses() > 0);
    let step = self.clock.look(now, day, taken);
    if step.missed > 0 {
      for offer in &mut self.offers {
        offer.make_up(step.missed);
      }
    }
    if step.restock {
      for offer in &mut self.offers {
        offer.restock();
      }
    }
    step.missed > 0 || step.restock
  }

  /// Whether an offer is locked and a visit of the villager to its job site
  /// at the game time `now` on day `day` would open it again: "a villager
  /// with a locked offer and a restock left (10.5) goes to its job site
  /// before anything else" (16.7; R577). It changes nothing.
  pub fn needs_visit(&self, now: u64, day: u64) -> bool {
    if !self.offers.iter().any(OfferState::sold_out) {
      return false;
    }
    let mut clock = self.clock;
    let step = clock.look(now, day, true);
    step.missed > 0 || step.restock
  }
}

/// The trades in a save (R573): the form, the profession by its index in
/// `Profession::ALL`, the level, the experience, the restock clock, and the
/// offers, each a record of its own length (`OfferState::encode`).
///
/// It is a part of the villager's own record (R574). A villager was not
/// saved with its trades before that (R431), so an older save holds none.
impl ContentCodec for TradeList {
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    w.u8(FORM);
    let code = Profession::ALL
      .iter()
      .position(|&p| p == self.profession)
      .expect("every profession is listed");
    w.u8(u8::try_from(code).expect("thirteen professions fit a byte"));
    w.u8(self.level);
    w.u32(self.xp);
    self.clock.encode(w);
    let count = u8::try_from(self.offers.len())
      .expect("a villager has at most eleven offers");
    w.u8(count);
    for offer in &self.offers {
      offer.encode(w, content);
    }
  }

  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<TradeList, CodecError> {
    let form = r.u8()?;
    if form != FORM {
      return Err(CodecError::InvalidValue {
        what: FORM_FIELD,
        value: u64::from(form),
      });
    }
    let code = r.u8()?;
    let profession = *Profession::ALL.get(usize::from(code)).ok_or(
      CodecError::InvalidValue {
        what: PROFESSION_FIELD,
        value: u64::from(code),
      },
    )?;
    let level = r.u8()?;
    if !(1..=TOP_LEVEL).contains(&level) {
      return Err(CodecError::InvalidValue {
        what: LEVEL_FIELD,
        value: u64::from(level),
      });
    }
    let xp = r.u32()?;
    let clock = RestockClock::decode(r)?;
    let mut offers = Vec::new();
    for _ in 0..r.u8()? {
      // An offer of an item the catalog lacks is dropped, as a slot is.
      offers.extend(OfferState::decode(r, ctx)?);
    }
    Ok(TradeList {
      profession,
      level,
      xp,
      offers,
      clock,
    })
  }
}

/// Takes the items `wanted` out of `inv`, and returns whether all of them
/// were there. After `false` the inventory may have lost a part, so the
/// caller works on a copy.
///
/// The hotbar, the main slots and the off-hand pay, never the armour that
/// is worn: an armorer wants pieces of armour (12.2). A stack pays when it
/// is the wanted item at any wear, without an enchantment, a dye or a trim,
/// since the document speaks of plain pieces (12.2). APPROX: an armour piece
/// that a kit issued does not pay, as no station takes it either (R535).
fn take_payment(
  inv: &mut PlayerInventory,
  wanted: &ItemStack,
  c: &Content,
) -> bool {
  let mut due = wanted.count;
  let slots = PlayerInventory::HOTBAR
    .chain(PlayerInventory::MAIN)
    .chain([PlayerInventory::OFFHAND]);
  for i in slots {
    let cell = inv.slot_mut(i);
    let Some(stack) = cell else {
      continue;
    };
    let pays = stack.item == wanted.item
      && stack.enchants.is_empty()
      && stack.dyed.is_none()
      && stack.trim.is_none()
      && !stack.is_issued_armour(c);
    if !pays {
      continue;
    }
    let part = stack.count.min(due);
    due -= part;
    stack.count -= part;
    if stack.count == 0 {
      *cell = None;
    }
    if due == 0 {
      return true;
    }
  }
  false
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, Enchantment, FoodKind, ItemKind,
  };

  /// The terms of a stranger in the plains with the default switches.
  fn stranger() -> TradeTerms {
    TradeTerms::new(VillagerType::Plains, TradeSwitches::default())
  }

  /// A new villager of `profession` in the plains.
  fn novice(profession: Profession, seed: u64) -> TradeList {
    let terms = stranger();
    TradeList::new(
      profession,
      terms.home,
      terms.switches,
      Content::get(),
      &mut Rng::new(seed),
    )
  }

  /// A Cleric: its level-1 pool is two rows, so both are always drawn.
  fn cleric(seed: u64) -> TradeList {
    novice(Profession::Cleric, seed)
  }

  /// A villager of `profession` and `home` with the experience `xp`, risen
  /// to the level it earns with the switches `switches`.
  fn career(
    profession: Profession,
    home: VillagerType,
    switches: TradeSwitches,
    xp: u32,
  ) -> TradeList {
    let c = Content::get();
    let mut rng = Rng::new(11);
    let mut list = TradeList::new(profession, home, switches, c, &mut rng);
    list.xp = xp;
    while list.rise(home, switches, c, &mut rng) {}
    list
  }

  /// The index of the offer whose payment begins with `kind`.
  fn index_paying(list: &TradeList, kind: ItemKind) -> usize {
    let c = Content::get();
    list
      .offers()
      .iter()
      .position(|o| o.wants().def(c).kind == kind)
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

  /// Trades offer `index` of `list` once, as a stranger.
  fn trade(
    list: &mut TradeList,
    index: usize,
    inv: &mut PlayerInventory,
  ) -> Result<TradeDone, TradeError> {
    let mut rng = Rng::new(1);
    list.trade(index, &stranger(), inv, Content::get(), &mut rng)
  }

  #[test]
  fn r431_a_new_villager_draws_two_level_one_offers() {
    let list = novice(Profession::Farmer, 7);
    assert_eq!(list.level(), 1);
    assert_eq!(list.xp(), 0);
    assert!(!list.has_traded());
    assert_eq!(list.offers().len(), 2);
  }

  #[test]
  fn r431_the_draw_has_no_repeats() {
    for seed in 0..50 {
      let list = novice(Profession::Farmer, seed);
      let offers = list.offers();
      assert_ne!(offers[0], offers[1], "seed {seed} drew one trade twice");
    }
  }

  #[test]
  fn r431_a_trade_needs_the_payment() {
    // [L3172] 32 Rotten Flesh for 1 Emerald: none held, so nothing moves.
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    let index = index_paying(&list, rotten_flesh());
    let before = inv.clone();
    let result = trade(&mut list, index, &mut inv);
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
    let done = trade(&mut list, index, &mut inv);
    let done = done.expect("the payment is held");
    assert!((3..=6).contains(&done.orbs), "orbs {}", done.orbs);
    assert_eq!(inv.count(c.items.id(rotten_flesh())), 0);
    assert_eq!(inv.count(c.items.id(ItemKind::Emerald)), 1);
    assert_eq!(list.offers()[index].uses(), 1);
    assert_eq!(list.xp(), 2);
    assert!(list.has_traded());
  }

  #[test]
  fn r573_a_reputation_lowers_what_the_trade_takes() {
    // Villager document 10.3: 32 - floor(0.05 x 125) = 26 rotten flesh.
    let c = Content::get();
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    stock(&mut inv, rotten_flesh(), 32, c);
    let index = index_paying(&list, rotten_flesh());
    let mut terms = stranger();
    terms.reputation = 125;
    let done = list.trade(index, &terms, &mut inv, c, &mut Rng::new(1));
    assert!(done.is_ok());
    assert_eq!(inv.count(c.items.id(rotten_flesh())), 6);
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
    let result = trade(&mut list, index, &mut inv);
    assert_eq!(result, Err(TradeError::SoldOut));
    assert_eq!(inv, before);
  }

  #[test]
  fn r431_a_missing_offer_index_is_refused() {
    let mut list = cleric(3);
    let mut inv = PlayerInventory::new();
    let result = trade(&mut list, 9, &mut inv);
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
    let result = trade(&mut list, index, &mut inv);
    assert_eq!(result, Err(TradeError::NoRoom));
    assert_eq!(inv, before);
  }

  #[test]
  fn r573_the_taiga_swap_takes_a_worn_piece_and_no_enchanted_one() {
    // Villager document 12.2: "It accepts pieces of any wear." The boots
    // on the feet and an enchanted pair are not the plain piece it wants.
    let c = Content::get();
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond);
    let boots_id = c.items.id(boots);
    let mut inv = PlayerInventory::new();
    *inv.worn_mut(ArmorPiece::Boots) = Some(ItemStack::of(boots, 1, c));
    let magic = ItemStack::of(boots, 1, c)
      .with_enchants(vec![(Enchantment::Protection, 1)], c);
    *inv.slot_mut(0) = Some(magic.clone());
    let wanted = ItemStack::of(boots, 1, c);
    assert!(!take_payment(&mut inv, &wanted, c));
    assert_eq!(inv.count(boots_id), 2, "nothing was taken");
    let mut used = ItemStack::of(boots, 1, c);
    used.damage = 100;
    *inv.slot_mut(20) = Some(used);
    assert!(take_payment(&mut inv, &wanted, c));
    assert!(inv.slot(20).is_none(), "the worn pair pays");
    assert_eq!(inv.slot(0), Some(&magic));
    assert_eq!(inv.count(boots_id), 2);
  }

  #[test]
  fn r573_issued_armour_does_not_pay() {
    let c = Content::get();
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond);
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(3) = Some(ItemStack::of(boots, 1, c).with_issued());
    let wanted = ItemStack::of(boots, 1, c);
    assert!(!take_payment(&mut inv, &wanted, c));
  }

  #[test]
  fn r566_a_trimmed_piece_does_not_pay() {
    let c = Content::get();
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond);
    let trim = haiku_content::ArmorTrim {
      pattern: haiku_content::TrimPattern::Coast,
      material: haiku_content::TrimMaterial::Gold,
    };
    let mut inv = PlayerInventory::new();
    *inv.slot_mut(3) = Some(ItemStack::of(boots, 1, c).with_trim(trim, c));
    let wanted = ItemStack::of(boots, 1, c);
    assert!(!take_payment(&mut inv, &wanted, c));
  }

  #[test]
  fn r573_a_payment_is_gathered_from_several_slots() {
    let c = Content::get();
    let mut inv = PlayerInventory::new();
    for slot in [2, 30, PlayerInventory::OFFHAND] {
      *inv.slot_mut(slot) = Some(ItemStack::of(ItemKind::Coal, 6, c));
    }
    let wanted = ItemStack::of(ItemKind::Coal, 15, c);
    assert!(take_payment(&mut inv, &wanted, c));
    assert!(inv.slot(2).is_none() && inv.slot(30).is_none());
    let rest = inv.slot(PlayerInventory::OFFHAND).map(|s| s.count);
    assert_eq!(rest, Some(3));
  }

  #[test]
  fn r573_the_career_levels_need_10_70_150_and_250_experience() {
    // Villager document 6.3.
    for (xp, level) in [
      (0, 1),
      (9, 1),
      (10, 2),
      (69, 2),
      (70, 3),
      (149, 3),
      (150, 4),
      (249, 4),
      (250, 5),
      (9_999, 5),
    ] {
      assert_eq!(career_level(xp), level, "{xp} experience");
    }
  }

  #[test]
  fn r431_the_level_rises_at_ten_experience() {
    // Villager document 6.3 and 10.4: the redstone trade gives 1
    // experience, so 9 before it is the mark. The trade pays 5 experience
    // more, and the level rises afterwards.
    let c = Content::get();
    let mut list = cleric(3);
    list.xp = 9;
    let index = index_paying(&list, ItemKind::Emerald);
    let mut inv = PlayerInventory::new();
    stock(&mut inv, ItemKind::Emerald, 1, c);
    let done = trade(&mut list, index, &mut inv);
    let done = done.expect("the emerald is held");
    assert!(done.levelled);
    assert!((8..=11).contains(&done.orbs), "orbs {}", done.orbs);
    assert_eq!(list.level(), 1, "the level waits for the screen to close");
    let old = list.offers().to_vec();
    let terms = stranger();
    let mut rng = Rng::new(5);
    assert!(list.rise(terms.home, terms.switches, c, &mut rng));
    assert_eq!(list.level(), 2);
    assert_eq!(list.offers().len(), 4, "two more offers for level 2");
    assert_eq!(list.offers()[..2], old[..], "the old offers stay");
    assert!(!list.rise(terms.home, terms.switches, c, &mut rng));
    assert_eq!(list.offers().len(), 4, "no further level is due");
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
    let done = trade(&mut list, index, &mut inv);
    assert!(!done.expect("the emerald is held").levelled);
    assert!(!list.rise_due());
  }

  #[test]
  fn r573_test_23_the_type_and_not_the_place_picks_the_special_book() {
    // Villager document 14.3, test 23. A jungle librarian keeps its type
    // wherever it goes, so nothing but `home` can reach the drawing.
    let c = Content::get();
    let switches = TradeSwitches::default();
    let home = VillagerType::Jungle;
    let list = career(Profession::Librarian, home, switches, 250);
    assert_eq!(list.level(), 5);
    let special = list.offers().last().expect("a Master has offers");
    assert_eq!(special.gives().enchants, [(Enchantment::Unbreaking, 3)]);
    assert_eq!(special.also(), Some(&ItemStack::of(ItemKind::Book, 1, c)));
  }

  #[test]
  fn r573_test_24_a_switch_changes_no_offer_that_exists() {
    // Villager document 14.3, test 24, and section 2. The list is the
    // whole of what a villager keeps, and no method of it but `rise` takes
    // the switches; a Master rises no more.
    let c = Content::get();
    let home = VillagerType::Jungle;
    let full = TradeSwitches::default();
    let mut list = career(Profession::Librarian, home, full, 250);
    let before = list.offers().to_vec();
    let mut rng = Rng::new(2);
    for rebalance in [false, true] {
      let flipped = TradeSwitches {
        rebalance,
        reduced_master_books: true,
      };
      assert!(!list.rise(home, flipped, c, &mut rng));
      assert_eq!(list.offers(), before);
    }
    // An Expert that rises after the flip draws only its new level by it.
    let mut list = career(Profession::Librarian, home, full, 150);
    let before = list.offers().to_vec();
    list.xp = 250;
    let reduced = TradeSwitches {
      rebalance: true,
      reduced_master_books: true,
    };
    assert!(list.rise(home, reduced, c, &mut rng));
    assert_eq!(list.offers()[..before.len()], before[..]);
    let special = list.offers().last().expect("a Master has offers");
    assert_eq!(special.gives().enchants, [(Enchantment::Unbreaking, 2)]);
  }

  #[test]
  fn r431_a_restock_needs_a_used_trade() {
    let mut list = cleric(3);
    assert!(!list.refresh(0, 0), "nothing was used");
    assert_eq!(list.restocks(), 0);
  }

  #[test]
  fn r431_a_restock_spacing_and_count_follow_the_spec() {
    // Villager document 10.5. The first restock of a period is free. The
    // next needs 2,400 ticks (R431 had more than 2,400), at most two per
    // period, and the period ends 12,000 ticks after the last restock.
    let mut list = cleric(3);
    list.offers[0].record_use();
    assert!(list.refresh(100, 0), "the first restock");
    assert_eq!(list.restocks(), 1);
    list.offers[0].record_use();
    assert!(!list.refresh(100 + 2_399, 0), "too early");
    assert!(list.refresh(100 + 2_400, 0), "2,400 ticks later");
    assert_eq!(list.restocks(), 2);
    list.offers[0].record_use();
    assert!(!list.refresh(100 + 2_400 + 5_000, 0), "two per period");
    assert!(list.refresh(100 + 2_400 + 12_000, 0), "a new period");
    assert_eq!(list.restocks(), 1);
  }

  #[test]
  fn r431_a_new_day_starts_the_count_again() {
    // Villager document 10.5: a new day begins a period, and the one
    // restock the old period lacked is made up first. It empties the taken
    // counts and takes the uses off the demand once.
    let mut list = cleric(3);
    list.offers[0].record_use();
    assert!(list.refresh(23_990, 0));
    let uses = i32::from(list.offers()[0].max_uses());
    assert_eq!(list.offers()[0].demand(), 2 - uses);
    list.offers[0].record_use();
    assert!(list.refresh(34_000, 1), "the missing restock is made up");
    assert_eq!(list.offers()[0].uses(), 0);
    assert_eq!(list.offers()[0].demand(), 2 - 2 * uses);
    assert_eq!(list.restocks(), 0, "the new period has none yet");
  }

  #[test]
  fn r573_a_new_villager_soon_has_a_demand_of_minus_two_uses() {
    // Villager document 10.5, last point. So two sold-out rounds pass
    // before the price rises.
    let mut list = cleric(3);
    assert!(!list.refresh(1_000, 0));
    assert!(list.refresh(24_500, 1));
    for offer in list.offers() {
      assert_eq!(offer.demand(), -2 * i32::from(offer.max_uses()));
    }
  }

  #[test]
  fn r431_a_restock_moves_the_demand_and_resets_the_uses() {
    // [L3135] Four rotten flesh trades of a max of 16 move its demand by
    // 4 - (16 - 4) = -8.
    let mut list = cleric(3);
    let index = index_paying(&list, rotten_flesh());
    for _ in 0..4 {
      list.offers[index].record_use();
    }
    assert!(list.refresh(0, 0));
    assert_eq!(list.offers()[index].demand(), -8);
    assert_eq!(list.offers()[index].uses(), 0);
    let pay = list.offers()[index].payment(&stranger(), Content::get());
    assert_eq!(pay[0].count, 32, "a falling demand keeps the base count");
  }

  #[test]
  fn r577_a_locked_offer_calls_for_a_visit_while_a_restock_is_left() {
    // Villager document 16.7 and 10.5.
    let sell_out = |list: &mut TradeList| {
      while !list.offers[0].sold_out() {
        list.offers[0].record_use();
      }
    };
    let mut list = cleric(3);
    assert!(!list.needs_visit(100, 0), "nothing is locked");
    sell_out(&mut list);
    let before = list.clone();
    assert!(list.needs_visit(100, 0));
    assert_eq!(list, before, "it only looks");
    assert!(list.refresh(100, 0));
    assert!(!list.needs_visit(100, 0));
    sell_out(&mut list);
    assert!(!list.needs_visit(2_499, 0), "the second one waits");
    assert!(list.needs_visit(2_500, 0));
    assert!(list.refresh(2_500, 0));
    sell_out(&mut list);
    assert!(!list.needs_visit(9_000, 0), "a third is refused");
    assert!(list.needs_visit(9_000, 1), "the next day");
  }

  #[test]
  fn r573_the_trades_round_trip_in_a_save() {
    // An enchanted armorer, a librarian with books and a fletcher with a
    // tipped arrow, each a Master with counters that moved.
    let c = Content::get();
    let switches = TradeSwitches::default();
    for profession in [
      Profession::Armorer,
      Profession::Librarian,
      Profession::Fletcher,
      Profession::Farmer,
    ] {
      let home = VillagerType::Savanna;
      let mut list = career(profession, home, switches, 260);
      list.offers[0].record_use();
      list.refresh(500, 0);
      list.offers[1].record_use();
      let mut w = BinWriter::new();
      list.encode(&mut w, c);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(c);
      let back = TradeList::decode(&mut r, &mut ctx).expect("decodes");
      assert_eq!(r.finish(), Ok(()));
      assert!(ctx.unknown_items.is_empty());
      assert_eq!(back, list, "{profession:?}");
    }
  }

  #[test]
  fn r573_bad_trades_in_a_save_are_refused() {
    let c = Content::get();
    let mut w = BinWriter::new();
    cleric(3).encode(&mut w, c);
    let good = w.into_bytes();
    // The form, the profession and the level are the first three bytes.
    for (at, value, what) in [
      (0, 2, FORM_FIELD),
      (1, 13, PROFESSION_FIELD),
      (2, 0, LEVEL_FIELD),
      (2, 6, LEVEL_FIELD),
    ] {
      let mut bytes = good.clone();
      bytes[at] = value;
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(c);
      assert_eq!(
        TradeList::decode(&mut r, &mut ctx),
        Err(CodecError::InvalidValue {
          what,
          value: u64::from(value),
        })
      );
    }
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
