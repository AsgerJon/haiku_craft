//! StrongholdEntry: what one world remembers of one stronghold (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The levels of a stronghold, numbered 1 to 5 from the top (design 8.5).
pub const STRONGHOLD_LEVELS: u8 = 5;

/// The arenas of a level: first rank, second rank, champion (design 8.2).
pub const STRONGHOLD_ARENAS: u8 = 3;

/// The provision places of a stronghold: five staging halls, the camp and
/// the sanctuary (design 10.1).
pub const STRONGHOLD_PLACES: u8 = 7;

/// The bits of the credit mask that mean something: 5 levels by 3
/// arenas.
const CREDIT_BITS: u16 = (1 << (STRONGHOLD_LEVELS * STRONGHOLD_ARENAS)) - 1;

/// The bits of the paid mask that mean something: one per level.
const PAID_BITS: u8 = (1 << STRONGHOLD_LEVELS) - 1;

/// The provision chests of one place that the record tells apart: the
/// staging halls, the camp and the sanctuary each hold two (design 10.1:
/// "at least 2, so players need not queue"; R535).
pub const STRONGHOLD_CHESTS: u8 = 2;

/// The bits of the kit mask that mean something: one per place.
const KIT_BITS: u8 = (1 << STRONGHOLD_PLACES) - 1;

/// The bits of the chest mask that mean something: one per chest of each
/// place.
const CHEST_BITS: u16 = (1 << (STRONGHOLD_PLACES * STRONGHOLD_CHESTS)) - 1;

/// The chest bits of one place, before the shift to its place.
const PLACE_CHEST_BITS: u16 = (1 << STRONGHOLD_CHESTS) - 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of one stronghold in one world (design 4 Credit, 8.4, 10.2,
/// 12 and 13.2, R532, R535).
///
/// Everything is held as bit masks, so an entry is a few bytes and an
/// untouched stronghold is the all-zero entry. The chest mask holds the
/// chests whose kit was drawn and not yet renewed (two to a place), so
/// the zero entry means that every chest still holds its first, full
/// kit. A place counts as drawn when all its chests were drawn, which is
/// the kit mask that the first save form wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StrongholdEntry {
  /// Bit `(level - 1) * 3 + arena` is set when that encounter is won.
  credits: u16,
  /// Bit `level - 1` is set when the reward of that level was paid.
  paid: u8,
  /// Whether the portal of the deep hall was revealed.
  revealed: bool,
  /// Bit `place * 2 + slot` is set when the kit of that chest was drawn
  /// and not yet renewed (R535).
  chests: u16,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdEntry {
  /// The entry of a stronghold nobody has touched.
  pub fn new() -> StrongholdEntry {
    StrongholdEntry::default()
  }

  /// The entry with these raw masks, or `None` when a mask has a bit
  /// outside its domain. Used by the save codec.
  pub fn from_masks(
    credits: u16,
    paid: u8,
    revealed: bool,
    taken: u8,
  ) -> Option<StrongholdEntry> {
    let sound = credits & !CREDIT_BITS == 0
      && paid & !PAID_BITS == 0
      && taken & !KIT_BITS == 0;
    sound.then_some(StrongholdEntry {
      credits,
      paid,
      revealed,
      chests: StrongholdEntry::chests_of_places(taken),
    })
  }

  /// The raw masks: credits, paid, revealed and drawn places. A place is
  /// drawn when all its chests were.
  pub fn masks(&self) -> (u16, u8, bool, u8) {
    (
      self.credits,
      self.paid,
      self.revealed,
      StrongholdEntry::places_of_chests(self.chests),
    )
  }

  /// The raw chest mask: bit `place * 2 + slot` is set when that chest
  /// was drawn (R535).
  pub fn chest_mask(&self) -> u16 {
    self.chests
  }

  /// Whether the chest mask says more than the place mask does, so that
  /// a save must write it apart (R535).
  pub fn has_partial_chests(&self) -> bool {
    StrongholdEntry::chests_of_places(StrongholdEntry::places_of_chests(
      self.chests,
    )) != self.chests
  }

  /// This entry with the chest mask `mask`, or `None` when the mask has
  /// a bit outside its domain or disagrees with the places that this
  /// entry already holds as drawn. Used by the save codec (R535).
  pub fn with_chest_mask(self, mask: u16) -> Option<StrongholdEntry> {
    let sound = mask & !CHEST_BITS == 0
      && StrongholdEntry::places_of_chests(mask)
        == StrongholdEntry::places_of_chests(self.chests);
    sound.then_some(StrongholdEntry {
      chests: mask,
      ..self
    })
  }

  /// The chest mask of the places in `places`: every chest of a drawn
  /// place is drawn.
  fn chests_of_places(places: u8) -> u16 {
    (0..STRONGHOLD_PLACES)
      .filter(|p| places & (1 << p) != 0)
      .fold(0, |mask, p| {
        mask | StrongholdEntry::place_chest_bits(p)
      })
  }

  /// The places whose chests were all drawn.
  fn places_of_chests(chests: u16) -> u8 {
    (0..STRONGHOLD_PLACES)
      .filter(|&p| {
        let bits = StrongholdEntry::place_chest_bits(p);
        chests & bits == bits
      })
      .fold(0, |mask, p| mask | (1 << p))
  }

  /// The chest bits of `place`.
  fn place_chest_bits(place: u8) -> u16 {
    PLACE_CHEST_BITS << (place * STRONGHOLD_CHESTS)
  }

  /// Whether nothing was ever recorded: the entry of an untouched
  /// stronghold.
  pub fn is_untouched(&self) -> bool {
    *self == StrongholdEntry::default()
  }

  /// The bit of a credit.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5 or `arena` is not 0 to 2.
  fn credit_bit(level: u8, arena: u8) -> u16 {
    assert!(
      (1..=STRONGHOLD_LEVELS).contains(&level),
      "a stronghold level is 1 to 5, got {level}"
    );
    assert!(
      arena < STRONGHOLD_ARENAS,
      "an arena is 0 to 2, got {arena}"
    );
    1 << ((level - 1) * STRONGHOLD_ARENAS + arena)
  }

  /// The bit of a level's reward.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  fn paid_bit(level: u8) -> u8 {
    assert!(
      (1..=STRONGHOLD_LEVELS).contains(&level),
      "a stronghold level is 1 to 5, got {level}"
    );
    1 << (level - 1)
  }

  /// Checks a provision place.
  ///
  /// # Panics
  ///
  /// When `place` is not 0 to 6.
  fn check_place(place: u8) {
    assert!(
      place < STRONGHOLD_PLACES,
      "a provision place is 0 to 6, got {place}"
    );
  }

  /// The bit of one chest of a provision place.
  ///
  /// # Panics
  ///
  /// When `place` is not 0 to 6 or `slot` is not 0 or 1.
  fn chest_bit(place: u8, slot: u8) -> u16 {
    StrongholdEntry::check_place(place);
    assert!(
      slot < STRONGHOLD_CHESTS,
      "a provision chest is 0 or 1 of its place, got {slot}"
    );
    1 << (place * STRONGHOLD_CHESTS + slot)
  }

  /// Whether the encounter of `arena` (0 first rank, 1 second rank, 2
  /// champion) on `level` is won.
  pub fn has_credit(&self, level: u8, arena: u8) -> bool {
    self.credits & StrongholdEntry::credit_bit(level, arena) != 0
  }

  /// Whether the champion of `level` is beaten: the credit that opens
  /// the ward below it and the vault of its reward room (design 8.4, 12).
  pub fn has_champion_credit(&self, level: u8) -> bool {
    self.has_credit(level, STRONGHOLD_ARENAS - 1)
  }

  /// Grants a credit. Returns whether it was new.
  pub fn grant(&mut self, level: u8, arena: u8) -> bool {
    let bit = StrongholdEntry::credit_bit(level, arena);
    let new = self.credits & bit == 0;
    self.credits |= bit;
    new
  }

  /// Takes a credit away. Returns whether it was held.
  pub fn revoke(&mut self, level: u8, arena: u8) -> bool {
    let bit = StrongholdEntry::credit_bit(level, arena);
    let held = self.credits & bit != 0;
    self.credits &= !bit;
    held
  }

  /// Whether the reward of `level` was paid.
  pub fn paid(&self, level: u8) -> bool {
    self.paid & StrongholdEntry::paid_bit(level) != 0
  }

  /// Marks the reward of `level` paid. Returns whether it was new.
  pub fn pay(&mut self, level: u8) -> bool {
    let bit = StrongholdEntry::paid_bit(level);
    let new = self.paid & bit == 0;
    self.paid |= bit;
    new
  }

  /// Whether the portal of the deep hall is revealed (design 13.2).
  pub fn revealed(&self) -> bool {
    self.revealed
  }

  /// Marks the portal revealed for good. Returns whether it was new.
  pub fn reveal(&mut self) -> bool {
    let new = !self.revealed;
    self.revealed = true;
    new
  }

  /// Whether a fresh kit waits at `place` (0 to 4 the staging halls, 5
  /// the camp, 6 the sanctuary, design 10.2): at least one of its chests
  /// was not drawn since the last renewal.
  pub fn kit_due(&self, place: u8) -> bool {
    StrongholdEntry::check_place(place);
    let bits = StrongholdEntry::place_chest_bits(place);
    self.chests & bits != bits
  }

  /// Marks the kit of `place` drawn at every chest of it. Returns whether
  /// one was due.
  pub fn take_kit(&mut self, place: u8) -> bool {
    let was_due = self.kit_due(place);
    self.chests |= StrongholdEntry::place_chest_bits(place);
    was_due
  }

  /// Whether a fresh kit waits at chest `slot` (0 or 1) of `place`
  /// (design 10.1, 10.2; R535).
  pub fn chest_kit_due(&self, place: u8, slot: u8) -> bool {
    self.chests & StrongholdEntry::chest_bit(place, slot) == 0
  }

  /// Marks the kit of one chest drawn. Returns whether one was due there
  /// (R535).
  pub fn take_chest_kit(&mut self, place: u8, slot: u8) -> bool {
    let bit = StrongholdEntry::chest_bit(place, slot);
    let was_due = self.chests & bit == 0;
    self.chests |= bit;
    was_due
  }

  /// Makes a fresh kit due at every chest of every place. Returns whether
  /// any chest was changed.
  pub fn renew_kits(&mut self) -> bool {
    let changed = self.chests != 0;
    self.chests = 0;
    changed
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r532_an_untouched_entry_has_every_kit_due_and_nothing_else() {
    let e = StrongholdEntry::new();
    assert!(e.is_untouched());
    for place in 0..STRONGHOLD_PLACES {
      assert!(e.kit_due(place));
    }
    for level in 1..=STRONGHOLD_LEVELS {
      assert!(!e.paid(level));
      assert!(!e.has_champion_credit(level));
    }
    assert!(!e.revealed());
  }

  #[test]
  fn r532_each_of_the_fifteen_credits_is_its_own_bit() {
    let mut e = StrongholdEntry::new();
    for level in 1..=STRONGHOLD_LEVELS {
      for arena in 0..STRONGHOLD_ARENAS {
        assert!(e.grant(level, arena));
        assert!(!e.grant(level, arena), "a second grant is not new");
      }
    }
    assert_eq!(e.masks().0, CREDIT_BITS);
    assert!(e.revoke(3, 1));
    assert!(!e.revoke(3, 1));
    assert!(!e.has_credit(3, 1));
    assert!(e.has_credit(3, 0) && e.has_credit(3, 2));
    assert!(e.has_champion_credit(3));
  }

  #[test]
  fn r532_the_champion_credit_is_arena_two() {
    let mut e = StrongholdEntry::new();
    e.grant(4, 0);
    e.grant(4, 1);
    assert!(!e.has_champion_credit(4));
    e.grant(4, 2);
    assert!(e.has_champion_credit(4));
    assert!(!e.has_champion_credit(3));
  }

  #[test]
  fn r532_a_kit_is_due_until_drawn_and_again_after_a_renewal() {
    let mut e = StrongholdEntry::new();
    assert!(e.take_kit(2));
    assert!(!e.take_kit(2), "the second draw finds no fresh kit");
    assert!(!e.kit_due(2) && e.kit_due(3));
    assert!(e.renew_kits());
    assert!(!e.renew_kits());
    assert!(e.kit_due(2));
  }

  #[test]
  fn r532_masks_outside_their_domain_are_refused() {
    assert!(StrongholdEntry::from_masks(1 << 15, 0, false, 0).is_none());
    assert!(StrongholdEntry::from_masks(0, 1 << 5, false, 0).is_none());
    assert!(StrongholdEntry::from_masks(0, 0, false, 1 << 7).is_none());
    assert!(StrongholdEntry::from_masks(0x7FFF, 31, true, 127).is_some());
  }

  #[test]
  #[should_panic(expected = "level is 1 to 5")]
  fn r532_level_zero_is_refused() {
    StrongholdEntry::new().has_credit(0, 0);
  }

  #[test]
  #[should_panic(expected = "arena is 0 to 2")]
  fn r532_arena_three_is_refused() {
    StrongholdEntry::new().has_credit(1, 3);
  }

  #[test]
  #[should_panic(expected = "place is 0 to 6")]
  fn r532_place_seven_is_refused() {
    StrongholdEntry::new().kit_due(7);
  }

  #[test]
  fn r535_each_chest_of_a_place_is_drawn_alone_and_renewed_together() {
    let mut e = StrongholdEntry::new();
    assert!(e.chest_kit_due(3, 0) && e.chest_kit_due(3, 1));
    assert!(e.take_chest_kit(3, 0));
    assert!(!e.take_chest_kit(3, 0), "the same chest gives one kit");
    assert!(!e.chest_kit_due(3, 0) && e.chest_kit_due(3, 1));
    assert!(e.kit_due(3), "the place still has a chest with a kit");
    assert!(e.take_chest_kit(3, 1), "the other chest gives its own");
    assert!(!e.kit_due(3), "both drawn, the place is drawn");
    assert!(e.kit_due(2) && e.chest_kit_due(2, 1));
    assert!(e.renew_kits());
    assert!(e.chest_kit_due(3, 0) && e.chest_kit_due(3, 1));
    assert!(e.is_untouched());
  }

  #[test]
  fn r535_take_kit_draws_every_chest_of_the_place() {
    let mut e = StrongholdEntry::new();
    assert!(e.take_kit(5));
    assert!(!e.chest_kit_due(5, 0) && !e.chest_kit_due(5, 1));
    assert_eq!(e.masks().3, 1 << 5);
    assert!(!e.has_partial_chests());
  }

  #[test]
  fn r535_a_half_drawn_place_is_a_partial_mask_that_round_trips() {
    let mut e = StrongholdEntry::new();
    e.take_chest_kit(1, 1);
    assert!(e.has_partial_chests());
    assert_eq!(e.masks().3, 0, "the old mask sees no drawn place");
    let (c, p, r, t) = e.masks();
    let plain = StrongholdEntry::from_masks(c, p, r, t).expect("sound");
    assert!(plain.chest_kit_due(1, 1), "the old form forgets the chest");
    let back = plain.with_chest_mask(e.chest_mask()).expect("sound");
    assert_eq!(back, e);
    assert!(plain.with_chest_mask(1 << 14).is_none(), "outside the domain");
    assert!(plain.with_chest_mask(0b11).is_none(), "disagrees on place 0");
  }

  #[test]
  #[should_panic(expected = "chest is 0 or 1")]
  fn r535_a_third_chest_is_refused() {
    StrongholdEntry::new().chest_kit_due(0, 2);
  }
}
