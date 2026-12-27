//! Villager: what only a villager has, from its biome type to its trades
//! and places, and the form of it in a save (villager document, section 4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Content, ContentCodec, DecodeContext, Job, MobKind, TradeSwitches,
  VillagerType,
};
use haiku_core::{BinReader, BinWriter, BlockPos, CodecError, Rng};
use haiku_items::{Container, ItemStack, TradeList};

use crate::entity::{decode_index, encode_index};
use cure::Cure;
use held_places::HeldPlaces;
use opinion::Opinion;
use optional::{read_optional, write_optional};
use villager_day::VillagerDay;

pub(crate) mod alarm;
pub(crate) mod cure;
pub(crate) mod held_places;
pub(crate) mod opinion;
pub(crate) mod opinion_kind;
mod optional;
mod setback;
pub(crate) mod threat_table;
pub(crate) mod villager_day;
pub(crate) mod wanted_site;
mod pantry;
mod standing;
mod access;
pub(crate) mod commute;
mod reaching;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The form of the villager's block in a save (structural, R574). A later
/// form appends its fields to the end of the block, and the reader gives
/// them their defaults for this one.
const FORM: u8 = 1;

/// The longest block of one villager, in bytes. Our own limit: eleven
/// offers of up to 4,096 bytes and the eight slots fit in it.
const MAX_BLOCK: usize = 65_536;

/// The slots of the hidden inventory (villager document, 4.1).
const PACK_SLOTS: usize = 8;

/// The most food points that can be left over from earlier meals. A
/// villager eats until it has 12 and the largest meal is worth 4, so 15
/// is the most (8.3, 8.4).
const MOST_FOOD: u8 = 15;

/// The byte of a biome type that is not known yet.
const NO_LAND: u8 = 255;

/// The key of the player in the list of opinions (structural). The game
/// has one player, as the stronghold record has (R532). The list has room
/// for more, so a second player would change no form.
const SOLE_PLAYER: u32 = 0;

/// Field name for a form this build does not know.
const FORM_FIELD: &str = "form of a villager";

/// Field name for more food points than a villager can have left.
const FOOD_FIELD: &str = "food points of a villager";

/// Field name for a list of more opinions than there are players.
const OPINIONS_FIELD: &str = "opinions of a villager";

/// Field name for an opinion of a player that does not exist.
const PLAYER_FIELD: &str = "player of an opinion";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of a villager beyond that of any creature (villager document,
/// 4.1; R574). A zombie villager keeps it too (13.4; R576).
///
/// Its age is `Mob::growth`, the wait after a birth `Mob::breed_cooldown`
/// and its health `Mob::health`. Every time is a `World::game_time`, which
/// never runs backwards, unlike the clock of the day.
#[derive(Clone, Debug, PartialEq)]
pub struct Villager {
  /// The biome type, fixed for life (4.3). `None` only for a villager of a
  /// save from before R574 until its first tick.
  land: Option<VillagerType>,
  /// Whether it can never take a profession (section 3, Nitwit).
  nitwit: bool,
  /// Its profession, level, experience, offers and restocks (6, 10),
  /// `Some` exactly while it has a profession.
  trades: Option<TradeList>,
  /// Whether it lies asleep in its bed (7, Rest).
  pub(crate) asleep: bool,
  /// Food points left over from earlier meals, 0 to 15 (8.3).
  pub(crate) food: u8,
  /// The hidden inventory of 8 slots, lost on its death (4.1, 4.2).
  pub(crate) pack: Container,
  /// The places it holds, as far as it knows (section 5).
  pub(crate) places: HeldPlaces,
  /// What it thinks of the player (9.1).
  pub(crate) opinion: Opinion,
  /// When its opinions last faded by the daily loss, or when it formed the
  /// first of them (9.1; R575). It says nothing while it has none.
  pub(crate) faded_at: u64,
  /// The last tick it was asleep, `None` before its first sleep (4.1).
  pub(crate) last_slept: Option<u64>,
  /// When it last noticed an iron golem, or stood near a call that brought
  /// one (4.1, 13.3).
  pub(crate) golem_seen: Option<u64>,
  /// The cure that runs, for a zombie villager (13.5).
  pub(crate) cure: Option<Cure>,
  /// When it could last reach one of its places (16.5).
  pub(crate) reached: Option<u64>,
  /// Since when it shows the sign of being stranded (16.5).
  pub(crate) sign_since: Option<u64>,
  /// Whether a boat carried it off, so that it shows no sign (16.5).
  pub(crate) carried: bool,
  /// What it is about at the moment (7). Not saved.
  pub(crate) day: VillagerDay,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Villager {
  /// Whether a creature of `kind` keeps this state: a villager, and a
  /// zombie villager, which gets all of it back with its cure (13.4, 13.5;
  /// R576). So a creature that has it is not always a villager: ask for its
  /// kind too.
  pub(crate) fn kept_by(kind: MobKind) -> bool {
    matches!(kind, MobKind::Villager | MobKind::ZombieVillager)
  }

  /// A villager with no biome type, no profession, no place and nothing to
  /// remember: the state before `settle`, and that of a villager from a
  /// save older than R574, which held none of this.
  pub(crate) fn unsettled() -> Villager {
    Villager {
      land: None,
      nitwit: false,
      trades: None,
      asleep: false,
      food: 0,
      pack: Container::new(PACK_SLOTS),
      places: HeldPlaces::default(),
      opinion: Opinion::default(),
      faded_at: 0,
      last_slept: None,
      golem_seen: None,
      cure: None,
      reached: None,
      sign_since: None,
      carried: false,
      day: VillagerDay::default(),
    }
  }

  /// Gives the villager its biome type, for life (4.3).
  ///
  /// # Panics
  ///
  /// When it has one already.
  pub(crate) fn settle(&mut self, land: VillagerType) {
    assert!(
      self.land.is_none(),
      "a villager of the {:?} does not change to the {land:?}",
      self.land
    );
    self.land = Some(land);
  }

  /// Gives a newborn the biome type `land` of a parent instead of that of
  /// the place where it was born (4.3, Birth; R575).
  pub(crate) fn take_after(&mut self, land: VillagerType) {
    self.land = Some(land);
  }

  /// The biome type (4.3), `None` for a villager of an older save that has
  /// not ticked yet.
  pub fn land(&self) -> Option<VillagerType> {
    self.land
  }

  /// The job (section 6). It follows from the trades and the nitwit mark,
  /// so it cannot disagree with them.
  pub fn job(&self) -> Job {
    match &self.trades {
      Some(list) => Job::Profession(list.profession()),
      None if self.nitwit => Job::Nitwit,
      None => Job::Unemployed,
    }
  }

  /// Whether it lies asleep in its bed (7).
  pub fn is_asleep(&self) -> bool {
    self.asleep
  }

  /// Whether it panics: it runs from a creature that it sees, or from what
  /// has hurt it (13.1; R576), or since another one has warned it (16.8;
  /// R577).
  pub fn is_panicking(&self) -> bool {
    self.day.alarm.is_panicking()
  }

  /// Whether it hides, since a bell rang a moment ago (13.2; R576), or in
  /// the shelter to which it has run (16.8; R577).
  pub fn is_hiding(&self) -> bool {
    self.day.alarm.is_hiding() || self.waits_out()
  }

  /// Whether it is in a shelter to which it has run, or on the last part of
  /// the way there, and does not trust the calm yet: it "stays inside until
  /// it has seen no threat for 200 ticks" (16.8; R577).
  pub(crate) fn waits_out(&self) -> bool {
    self.day.alarm.is_wary() && self.day.walk.flees_in()
  }

  /// Whether an offer of its is locked, and a visit to its job site at the
  /// game time `now` on day `day` would open it again (16.7; R577).
  pub(crate) fn needs_restock(&self, now: u64, day: u64) -> bool {
    self
      .trades
      .as_ref()
      .is_some_and(|list| list.needs_visit(now, day))
  }

  /// Whether it shows angry particles: it could have had a child and there
  /// was no bed for it (8.4; R575).
  pub fn is_angry(&self) -> bool {
    self.day.angry_ticks > 0
  }

  /// The places it holds, as far as it knows (section 5).
  pub fn places(&self) -> HeldPlaces {
    self.places
  }

  /// Its profession's trades, `None` without a profession (10).
  pub fn trades(&self) -> Option<&TradeList> {
    self.trades.as_ref()
  }

  /// Whether it has ever traded, which makes its profession and its offers
  /// permanent (6.2).
  pub fn has_traded(&self) -> bool {
    self.trades.as_ref().is_some_and(TradeList::has_traded)
  }

  /// Gives it the trades `list`, and with them the profession of the list:
  /// those of a new Novice, or its own as the trading screen or the job
  /// site changed them.
  ///
  /// # Panics
  ///
  /// For a nitwit, which has no profession (6.2), and for a list of
  /// another profession than its own.
  pub(crate) fn set_trades(&mut self, list: TradeList) {
    assert!(
      self.job().may_take(list.profession()),
      "a villager that is {:?} takes no trades of a {:?}",
      self.job(),
      list.profession()
    );
    self.trades = Some(list);
  }

  /// One visit to its job site at the game time `now` on day `day`: its
  /// offers are restocked as the clock allows (10.5). Returns whether they
  /// changed.
  pub(crate) fn restock(&mut self, now: u64, day: u64) -> bool {
    self.trades.as_mut().is_some_and(|list| list.refresh(now, day))
  }

  /// Raises its career level by one, with the offers of the new level, when
  /// its experience has earned one (6.3). Returns whether it rose.
  ///
  /// # Panics
  ///
  /// When it has trades and no biome type, which its first tick settles.
  pub(crate) fn rise(
    &mut self,
    switches: TradeSwitches,
    c: &Content,
    rng: &mut Rng,
  ) -> bool {
    let Some(list) = &mut self.trades else {
      return false;
    };
    let land = self.land.expect("a villager that trades is settled");
    list.rise(land, switches, c, rng)
  }

  /// Forgets the place at `at`, which it holds no longer (5.4). A villager
  /// that loses its job site and has never traded loses its profession and
  /// its offers with it; one that has traded keeps both for good (6.2).
  pub(crate) fn lose_place(&mut self, at: BlockPos) {
    let site = self.places.site == Some(at);
    self.places.lose(at);
    self.day.forget_way(at);
    if site && !self.has_traded() {
      self.trades = None;
    }
  }

  /// What is left of it when it turns into a zombie villager, or is cured
  /// (13.4, 13.5; R576): its biome type, its profession with its offers,
  /// level and experience, and what it thinks of the player. "The inventory
  /// and all claimed places are lost", so its places must have been released
  /// before.
  ///
  /// APPROX: the food points left over from earlier meals go with the
  /// inventory, and it has forgotten when it slept and when it saw an iron
  /// golem.
  pub(crate) fn carry_over(self) -> Villager {
    Villager {
      land: self.land,
      nitwit: self.nitwit,
      trades: self.trades,
      opinion: self.opinion,
      faded_at: self.faded_at,
      ..Villager::unsettled()
    }
  }

  /// Settles the job of a cured villager that has never traded: it goes on
  /// at the job site `site` of its profession, or loses the profession when
  /// it found none (13.5; R576).
  pub(crate) fn resume_job(&mut self, site: Option<BlockPos>) {
    self.places.site = site;
    if site.is_none() {
      self.trades = None;
    }
  }

  /// Writes the fields of the block, form 1 (R574).
  fn write_block(&self, w: &mut BinWriter, c: &Content) {
    w.u8(match self.land {
      Some(land) => encode_index(&VillagerType::ALL, &land),
      None => NO_LAND,
    });
    w.bool(self.nitwit);
    w.bool(self.asleep);
    w.u8(self.food);
    assert!(
      self.pack.len() == PACK_SLOTS,
      "a villager has {PACK_SLOTS} slots, not {}",
      self.pack.len()
    );
    for i in 0..PACK_SLOTS {
      ItemStack::encode_slot(&self.pack.slot(i).cloned(), w, c);
    }
    self.places.encode(w);
    write_optional(w, self.trades.as_ref(), |w, list| list.encode(w, c));
    // A list of opinions by player, which leaves out a blank one.
    w.u8(u8::from(!self.opinion.is_blank()));
    if !self.opinion.is_blank() {
      w.u32(SOLE_PLAYER);
      self.opinion.encode(w);
    }
    w.u64(self.faded_at);
    write_optional(w, self.last_slept, |w, tick| w.u64(tick));
    write_optional(w, self.golem_seen, |w, tick| w.u64(tick));
    write_optional(w, self.cure, |w, cure| cure.encode(w));
    write_optional(w, self.reached, |w, tick| w.u64(tick));
    write_optional(w, self.sign_since, |w, tick| w.u64(tick));
    w.bool(self.carried);
  }

  /// Reads the fields that `write_block` wrote.
  ///
  /// A value outside its range is an error. A state that contradicts
  /// itself, such as a sleeper without a bed, is not: the villager puts it
  /// right in its own tick, and a refused record would lose the entities
  /// of its whole chunk.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data or a value outside its range.
  fn read_block(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Villager, CodecError> {
    let land = match r.u8()? {
      NO_LAND => None,
      index => Some(decode_index(&VillagerType::ALL, index)?),
    };
    let nitwit = r.bool()?;
    let asleep = r.bool()?;
    let food = r.u8()?;
    if food > MOST_FOOD {
      return Err(CodecError::InvalidValue {
        what: FOOD_FIELD,
        value: u64::from(food),
      });
    }
    let mut slots = Vec::with_capacity(PACK_SLOTS);
    for _ in 0..PACK_SLOTS {
      slots.push(ItemStack::decode_slot(r, ctx)?);
    }
    let pack = Container::from_slots(slots);
    let places = HeldPlaces::decode(r)?;
    let trades = read_optional(r, |r| TradeList::decode(r, ctx))?;
    let opinion = read_opinions(r)?;
    let faded_at = r.u64()?;
    let last_slept = read_optional(r, |r| r.u64())?;
    let golem_seen = read_optional(r, |r| r.u64())?;
    let cure = read_optional(r, Cure::decode)?;
    let reached = read_optional(r, |r| r.u64())?;
    let sign_since = read_optional(r, |r| r.u64())?;
    let carried = r.bool()?;
    Ok(Villager {
      land,
      nitwit,
      trades,
      asleep,
      food,
      pack,
      places,
      opinion,
      faded_at,
      last_slept,
      golem_seen,
      cure,
      reached,
      sign_since,
      carried,
      day: VillagerDay::default(),
    })
  }
}

/// The villager's part of its record (R574): the form, the length of the
/// block, and the block. The length lets a reader check that it took all of
/// it.
impl ContentCodec for Villager {
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    let mut block = BinWriter::new();
    self.write_block(&mut block, content);
    w.u8(FORM);
    w.bytes(&block.into_bytes());
  }

  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Villager, CodecError> {
    let form = r.u8()?;
    if form != FORM {
      return Err(CodecError::InvalidValue {
        what: FORM_FIELD,
        value: u64::from(form),
      });
    }
    let mut block = BinReader::new(r.bytes(MAX_BLOCK)?);
    let villager = Villager::read_block(&mut block, ctx)?;
    block.finish()?;
    Ok(villager)
  }
}

/// Reads the list of opinions, which holds none or that of the one player.
///
/// # Errors
///
/// `CodecError` for truncated data, a longer list, another player, or a
/// counter above its maximum.
fn read_opinions(r: &mut BinReader<'_>) -> Result<Opinion, CodecError> {
  let count = r.u8()?;
  if count == 0 {
    return Ok(Opinion::default());
  }
  if count > 1 {
    return Err(CodecError::InvalidValue {
      what: OPINIONS_FIELD,
      value: u64::from(count),
    });
  }
  let player = r.u32()?;
  if player != SOLE_PLAYER {
    return Err(CodecError::InvalidValue {
      what: PLAYER_FIELD,
      value: u64::from(player),
    });
  }
  Opinion::decode(r)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::wanted_site::WantedSite;
  use super::*;
  use haiku_content::{FoodKind, ItemKind, Profession, TradeSwitches};
  use haiku_core::Rng;
  use haiku_items::{PlayerInventory, TradeTerms};

  /// The trades of a new Novice cleric of the plains (R574). Its first
  /// pool has two rows, so both are always drawn.
  pub(crate) fn cleric_trades() -> TradeList {
    TradeList::new(
      Profession::Cleric,
      VillagerType::Plains,
      TradeSwitches::default(),
      Content::get(),
      &mut Rng::new(2),
    )
  }

  /// `cleric_trades` after one completed trade (R574).
  pub(crate) fn traded_cleric() -> TradeList {
    let c = Content::get();
    let mut list = cleric_trades();
    let redstone = list
      .offers()
      .iter()
      .position(|o| o.gives().def(c).kind == ItemKind::Redstone)
      .expect("the first pool of a cleric holds redstone");
    let mut inv = PlayerInventory::new();
    let emerald = ItemStack::of(ItemKind::Emerald, 1, c);
    assert!(inv.insert(emerald, c).is_none());
    let terms =
      TradeTerms::new(VillagerType::Plains, TradeSwitches::default());
    list
      .trade(redstone, &terms, &mut inv, c, &mut Rng::new(1))
      .expect("the emerald pays for the redstone");
    list
  }

  /// A nitwit of the biome type `land`, which nothing makes yet (R574).
  pub(crate) fn nitwit(land: VillagerType) -> Villager {
    let mut villager = Villager::unsettled();
    villager.settle(land);
    villager.nitwit = true;
    villager
  }

  /// A villager with every saved field away from its default (R574).
  pub(crate) fn full_villager() -> Villager {
    let c = Content::get();
    let mut villager = Villager::unsettled();
    villager.settle(VillagerType::Swamp);
    villager.nitwit = true;
    villager.trades = Some(traded_cleric());
    villager.asleep = true;
    villager.food = MOST_FOOD;
    let bread = ItemKind::Food(FoodKind::Bread);
    *villager.pack.slot_mut(7) = Some(ItemStack::of(bread, 3, c));
    villager.places = HeldPlaces {
      bed: Some(BlockPos::new(1, 64, 2)),
      site: Some(BlockPos::new(3, 65, 4)),
      bell: Some(BlockPos::new(-5, 66, -6)),
      wanted: Some(WantedSite {
        at: BlockPos::new(7, -8, 9),
        since: 1_234,
      }),
    };
    let counters = [20, 1, 2, 199, 100];
    villager.opinion = Opinion::decode(&mut BinReader::new(&counters))
      .expect("each counter is in its range");
    villager.faded_at = 24_001;
    villager.last_slept = Some(23_000);
    villager.golem_seen = Some(22_000);
    villager.cure = Some(Cure {
      ticks: 6_000,
      by_player: true,
    });
    villager.reached = Some(21_000);
    villager.sign_since = Some(20_000);
    villager.carried = true;
    villager
  }

  /// The bytes of `villager` in a save.
  fn bytes_of(villager: &Villager) -> Vec<u8> {
    let mut w = BinWriter::new();
    villager.encode(&mut w, Content::get());
    w.into_bytes()
  }

  /// What `bytes` read as, with every byte used.
  fn read(bytes: &[u8]) -> Result<Villager, CodecError> {
    let mut r = BinReader::new(bytes);
    let mut ctx = DecodeContext::new(Content::get());
    let villager = Villager::decode(&mut r, &mut ctx)?;
    r.finish()?;
    Ok(villager)
  }

  #[test]
  fn r574_every_field_of_a_villager_survives_a_save() {
    // Villager document 4.1: "All of this must survive saving and
    // loading."
    let full = full_villager();
    assert_eq!(read(&bytes_of(&full)), Ok(full));
    let blank = Villager::unsettled();
    assert_eq!(read(&bytes_of(&blank)), Ok(blank));
  }

  #[test]
  fn r574_the_block_of_a_new_villager_has_32_bytes() {
    // The form, the length, then the block: the layout is fixed, so an
    // accidental change of it shows here.
    let bytes = bytes_of(&Villager::unsettled());
    let mut want = vec![1, 0, 0, 0, 32, NO_LAND];
    want.resize(37, 0);
    assert_eq!(bytes, want);
  }

  #[test]
  fn r574_a_value_outside_its_range_is_refused() {
    // The offsets are those of the bytes of a new villager: the form, the
    // length to byte 4, then the land, the nitwit flag, the sleep flag and
    // the food; the opinions stand behind eight empty slots, four places
    // and the trades.
    let good = bytes_of(&Villager::unsettled());
    for (at, value) in [
      (0, 2),
      (4, 31),
      (5, 7),
      (6, 2),
      (8, MOST_FOOD + 1),
      (22, 2),
      (36, 2),
    ] {
      let mut bad = good.clone();
      bad[at] = value;
      assert!(read(&bad).is_err(), "byte {at} as {value}");
    }
    assert!(read(&good[..good.len() - 1]).is_err(), "cut short");
  }

  #[test]
  fn r574_an_opinion_of_another_player_is_refused() {
    let mut villager = Villager::unsettled();
    villager.opinion =
      Opinion::decode(&mut BinReader::new(&[0, 0, 4, 0, 0]))
        .expect("each counter is in its range");
    let good = bytes_of(&villager);
    assert_eq!(read(&good), Ok(villager));
    // The count of the list is byte 22, and the player follows it.
    assert_eq!(good[22], 1);
    let mut bad = good;
    bad[26] = 1;
    assert!(read(&bad).is_err());
  }

  #[test]
  fn r574_the_job_follows_from_the_trades_and_the_nitwit_mark() {
    let mut villager = Villager::unsettled();
    assert_eq!(villager.job(), Job::Unemployed);
    villager.nitwit = true;
    assert_eq!(villager.job(), Job::Nitwit);
    villager.nitwit = false;
    villager.set_trades(cleric_trades());
    assert_eq!(villager.job(), Job::Profession(Profession::Cleric));
  }

  #[test]
  fn r574_a_lost_job_site_takes_the_job_before_the_first_trade_only() {
    // Villager document 6.2, for tests 2 and 3 of section 14.1.
    let site = BlockPos::new(3, 64, 3);
    let bed = BlockPos::new(5, 64, 3);
    let mut villager = Villager::unsettled();
    villager.places.site = Some(site);
    villager.places.bed = Some(bed);
    let mut trader = villager.clone();
    villager.set_trades(cleric_trades());
    trader.set_trades(traded_cleric());
    for who in [&mut villager, &mut trader] {
      who.lose_place(bed);
      assert!(who.trades().is_some(), "a bed gives no job");
      who.lose_place(site);
      assert_eq!(who.places(), HeldPlaces::default());
    }
    assert_eq!(villager.job(), Job::Unemployed);
    assert_eq!(villager.trades(), None);
    assert_eq!(trader.trades(), Some(&traded_cleric()), "kept for good");
  }

  #[test]
  #[should_panic(expected = "takes no trades")]
  fn r574_a_nitwit_takes_no_trades() {
    let mut villager = Villager::unsettled();
    villager.nitwit = true;
    villager.set_trades(cleric_trades());
  }
}
