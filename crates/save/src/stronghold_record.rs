//! StrongholdRecord: what the world remembers of its strongholds
//! (design 4, 8.4, 10.2, 12 and 13.2, R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;

use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::record_change::RecordChange;
use crate::shrine_sinking::ShrineSinking;
use crate::stronghold_entry::StrongholdEntry;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of stronghold sites of a world, so the site index runs 0
/// to 127 (design 5).
pub const STRONGHOLD_SITES: u32 = 128;

/// The form of the save record: entries keyed by a player key and a site
/// index. Form 1 is the only one written.
const FORM: u8 = 1;

/// The tag of the tail that follows the entries when some entry holds a
/// chest mask that its place mask does not say (R535). Without such an
/// entry no tail is written, so a save of the first form is unchanged.
const TAIL_CHESTS: u8 = 1;

/// The tag of the tail that says a shrine is sinking (R549). It follows
/// the entries, and the chest tail when there is one. A record with no
/// sinking writes no such tail, so its bytes are those of the older form.
const TAIL_SINKING: u8 = 2;

/// The player key that every entry carries in form 1: the one player of
/// the world. The game has a single player, so "per player" in the
/// design means per world (R532).
const SOLE_PLAYER: u32 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The record of every stronghold of one world, keyed by site index
/// (R532).
///
/// Credits, paid rewards, the revealed portal and the kits due outlive
/// chunks and dimensions, so the record belongs to the `LevelData` and
/// is saved with it. Every change is also noted in a change list that
/// the session drains once per tick.
///
/// Per player, later: the save form already writes a player key in front
/// of every entry (always 0, the sole player). To serve several players,
/// the in-memory key grows from the site index to (player key, site
/// index) and the decoder, which today refuses a key other than 0,
/// accepts the others. No byte of an existing save changes meaning.
///
/// A sinking of a shrine that a save was made in the middle of rides in
/// a tail of its own (R549).
#[derive(Clone, Debug, Default)]
pub struct StrongholdRecord {
  /// The entries of the strongholds that were ever touched, by site.
  entries: BTreeMap<u32, StrongholdEntry>,
  /// The changes since the last drain. Not saved and not compared.
  changes: Vec<RecordChange>,
  /// The sinking of a shrine that was under way when the session last
  /// wrote it here, if any (R549). The session holds the sinking that
  /// runs; this is what a save carries of it.
  ///
  /// APPROX: one value for the whole record, not one for each entry.
  /// The session runs one sinking at a time (R538), and a forced one
  /// may belong to a stronghold that has no entry. The data version is
  /// not raised for it, so a build from before R549 refuses a level
  /// that was saved in the middle of a sinking (its tail tag 2).
  sinking: Option<ShrineSinking>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PartialEq for StrongholdRecord {
  /// Two records are equal when they hold the same entries and the same
  /// sinking (R549); the list of undrained changes is a message queue,
  /// not state.
  fn eq(&self, other: &StrongholdRecord) -> bool {
    self.entries == other.entries && self.sinking == other.sinking
  }
}

impl StrongholdRecord {
  /// The record of a world whose strongholds nobody has touched.
  pub fn new() -> StrongholdRecord {
    StrongholdRecord::default()
  }

  /// Checks a site index.
  ///
  /// # Panics
  ///
  /// When `site` is not below 128.
  fn check(site: u32) {
    assert!(
      site < STRONGHOLD_SITES,
      "a stronghold site is 0 to 127, got {site}"
    );
  }

  /// The entry of `site`, which is the untouched entry when the record
  /// holds none.
  pub fn entry(&self, site: u32) -> StrongholdEntry {
    StrongholdRecord::check(site);
    match self.entries.get(&site) {
      Some(entry) => *entry,
      None => StrongholdEntry::new(),
    }
  }

  /// Runs `f` on the entry of `site`; `f` says whether it changed
  /// anything and the change to note. An entry that is untouched again
  /// afterwards is dropped, so the record stays small.
  fn edit(
    &mut self,
    site: u32,
    f: impl FnOnce(&mut StrongholdEntry) -> Option<RecordChange>,
  ) -> bool {
    StrongholdRecord::check(site);
    let mut entry = self.entry(site);
    let change = f(&mut entry);
    if entry.is_untouched() {
      self.entries.remove(&site);
    } else {
      self.entries.insert(site, entry);
    }
    match change {
      Some(change) => {
        self.changes.push(change);
        true
      }
      None => false,
    }
  }

  /// Whether the encounter of `arena` (0 first rank, 1 second rank, 2
  /// champion) on `level` (1 to 5) of `site` is won.
  pub fn has_credit(&self, site: u32, level: u8, arena: u8) -> bool {
    self.entry(site).has_credit(level, arena)
  }

  /// Whether the champion of `level` of `site` is beaten.
  pub fn has_champion_credit(&self, site: u32, level: u8) -> bool {
    self.entry(site).has_champion_credit(level)
  }

  /// Grants a credit. Returns whether it was new; only a new credit is
  /// noted in the change list.
  pub fn grant(&mut self, site: u32, level: u8, arena: u8) -> bool {
    self.edit(site, |e| {
      e.grant(level, arena).then_some(RecordChange::Granted {
        site,
        level,
        arena,
      })
    })
  }

  /// Takes a credit away. Returns whether it was held.
  pub fn revoke(&mut self, site: u32, level: u8, arena: u8) -> bool {
    self.edit(site, |e| {
      e.revoke(level, arena).then_some(RecordChange::Revoked {
        site,
        level,
        arena,
      })
    })
  }

  /// Whether the reward of `level` of `site` was paid.
  pub fn paid(&self, site: u32, level: u8) -> bool {
    self.entry(site).paid(level)
  }

  /// Marks the reward of `level` paid. Returns whether it was new.
  pub fn pay(&mut self, site: u32, level: u8) -> bool {
    self.edit(site, |e| {
      e.pay(level).then_some(RecordChange::Paid { site, level })
    })
  }

  /// Whether the portal of `site` is revealed.
  pub fn revealed(&self, site: u32) -> bool {
    self.entry(site).revealed()
  }

  /// Reveals the portal of `site` for good. Returns whether it was new.
  pub fn reveal(&mut self, site: u32) -> bool {
    self.edit(site, |e| {
      e.reveal().then_some(RecordChange::Revealed { site })
    })
  }

  /// Whether a fresh kit waits at `place` (0 to 6) of `site`.
  pub fn kit_due(&self, site: u32, place: u8) -> bool {
    self.entry(site).kit_due(place)
  }

  /// Draws the kit of `place`. Returns whether a fresh kit was due.
  pub fn take_kit(&mut self, site: u32, place: u8) -> bool {
    self.edit(site, |e| {
      e.take_kit(place)
        .then_some(RecordChange::KitTaken { site, place })
    })
  }

  /// Whether a fresh kit waits at chest `slot` (0 or 1) of `place` of
  /// `site` (design 10.1, 10.2; R535).
  pub fn chest_kit_due(&self, site: u32, place: u8, slot: u8) -> bool {
    self.entry(site).chest_kit_due(place, slot)
  }

  /// Draws the kit of one chest. Returns whether a fresh kit was due
  /// there. The change noted is the draw at the chest's place (R535).
  pub fn take_chest_kit(&mut self, site: u32, place: u8, slot: u8) -> bool {
    self.edit(site, |e| {
      e.take_chest_kit(place, slot)
        .then_some(RecordChange::KitTaken { site, place })
    })
  }

  /// Makes a fresh kit due at every place of `site` (design 10.2).
  /// Returns whether any place changed.
  pub fn renew_kits(&mut self, site: u32) -> bool {
    self.edit(site, |e| {
      e.renew_kits().then_some(RecordChange::KitsRenewed { site })
    })
  }

  /// Clears everything the record holds about `site`. Returns whether
  /// there was anything to clear.
  pub fn reset(&mut self, site: u32) -> bool {
    StrongholdRecord::check(site);
    if self.entries.remove(&site).is_none() {
      return false;
    }
    self.changes.push(RecordChange::Reset { site });
    true
  }

  /// The sinking of a shrine that was under way when the record was
  /// last written, if any (design 13.2; R549).
  pub fn sinking(&self) -> Option<ShrineSinking> {
    self.sinking
  }

  /// Notes the sinking that is under way, or that none is (R549). It is
  /// no change of the change list: the session that runs the sinking
  /// calls this when it saves.
  ///
  /// # Panics
  ///
  /// When the site of `sinking` is not below 128.
  pub fn set_sinking(&mut self, sinking: Option<ShrineSinking>) {
    if let Some(kept) = sinking {
      StrongholdRecord::check(kept.site);
    }
    self.sinking = sinking;
  }

  /// The sites that hold something, lowest first.
  pub fn touched_sites(&self) -> Vec<u32> {
    self.entries.keys().copied().collect()
  }

  /// The changes made since the last drain, oldest first.
  pub fn pending_changes(&self) -> &[RecordChange] {
    &self.changes
  }

  /// Takes the changes made since the last drain, oldest first.
  pub fn drain_changes(&mut self) -> Vec<RecordChange> {
    std::mem::take(&mut self.changes)
  }
}

impl Codec for StrongholdRecord {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(FORM);
    let count = u32::try_from(self.entries.len())
      .expect("a record holds at most 128 entries");
    w.u32(count);
    for (&site, entry) in &self.entries {
      let (credits, paid, revealed, taken) = entry.masks();
      w.u32(SOLE_PLAYER);
      w.u32(site);
      w.u16(credits);
      w.u8(paid);
      w.bool(revealed);
      w.u8(taken);
    }
    let partial: Vec<(u32, u16)> = self
      .entries
      .iter()
      .filter(|(_, entry)| entry.has_partial_chests())
      .map(|(&site, entry)| (site, entry.chest_mask()))
      .collect();
    if !partial.is_empty() {
      w.u8(TAIL_CHESTS);
      let n = u32::try_from(partial.len())
        .expect("a record holds at most 128 entries");
      w.u32(n);
      for (site, mask) in partial {
        w.u32(site);
        w.u16(mask);
      }
    }
    // R549: the sinking under way, after the chest tail. A record with
    // none writes nothing, so its bytes are those of the older form.
    if let Some(kept) = self.sinking {
      w.u8(TAIL_SINKING);
      w.u32(kept.site);
      w.u64(kept.start);
      w.bool(kept.forced);
    }
  }

  fn decode(r: &mut BinReader<'_>) -> Result<StrongholdRecord, CodecError> {
    let form = r.u8()?;
    if form != FORM {
      return Err(CodecError::InvalidValue {
        what: "stronghold record form",
        value: u64::from(form),
      });
    }
    let count = r.u32()?;
    if count > STRONGHOLD_SITES {
      return Err(CodecError::InvalidValue {
        what: "stronghold record count",
        value: u64::from(count),
      });
    }
    let mut record = StrongholdRecord::new();
    for _ in 0..count {
      let player = r.u32()?;
      if player != SOLE_PLAYER {
        return Err(CodecError::InvalidValue {
          what: "stronghold record player key",
          value: u64::from(player),
        });
      }
      let site = r.u32()?;
      if site >= STRONGHOLD_SITES {
        return Err(CodecError::InvalidValue {
          what: "stronghold site",
          value: u64::from(site),
        });
      }
      let (credits, paid) = (r.u16()?, r.u8()?);
      let (revealed, taken) = (r.bool()?, r.u8()?);
      let entry = StrongholdEntry::from_masks(credits, paid, revealed, taken)
        .ok_or(CodecError::InvalidValue {
          what: "stronghold entry mask",
          value: u64::from(credits),
        })?;
      if record.entries.insert(site, entry).is_some() {
        return Err(CodecError::InvalidValue {
          what: "duplicate stronghold site",
          value: u64::from(site),
        });
      }
    }
    if r.remaining() > 0 {
      record.decode_tails(r)?;
    }
    Ok(record)
  }
}

impl StrongholdRecord {
  /// Reads the tails that follow the entries: the chest masks (R535),
  /// then the sinking (R549). Each comes at most once, in the order that
  /// `encode` writes them.
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for an unknown tail tag or a tail
  /// out of its order, and the errors of the two tails.
  fn decode_tails(
    &mut self,
    r: &mut BinReader<'_>,
  ) -> Result<(), CodecError> {
    let mut tag = r.u8()?;
    if tag == TAIL_CHESTS {
      self.decode_chest_tail(r)?;
      if r.remaining() == 0 {
        return Ok(());
      }
      tag = r.u8()?;
    }
    if tag != TAIL_SINKING {
      return Err(CodecError::InvalidValue {
        what: "stronghold record tail",
        value: u64::from(tag),
      });
    }
    self.decode_sinking_tail(r)
  }

  /// Reads the tail of the sinking, after its tag (R549).
  ///
  /// A sinking of a site that is revealed or holds no credit is not
  /// refused. A forced one needs no credit and goes on after the load.
  /// Any other such pair can be saved for one tick only, and the
  /// session ends that sinking on its first tick.
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for a site that is not below 128.
  fn decode_sinking_tail(
    &mut self,
    r: &mut BinReader<'_>,
  ) -> Result<(), CodecError> {
    let site = r.u32()?;
    if site >= STRONGHOLD_SITES {
      return Err(CodecError::InvalidValue {
        what: "stronghold sinking site",
        value: u64::from(site),
      });
    }
    let start = r.u64()?;
    let forced = r.bool()?;
    self.sinking = Some(ShrineSinking {
      site,
      start,
      forced,
    });
    Ok(())
  }

  /// Reads the tail of the chest masks that some entries carry, after
  /// its tag (R535).
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for a site the entries do not
  /// hold, a site listed twice, or a mask that is outside its domain or
  /// disagrees with the entry's drawn places.
  fn decode_chest_tail(
    &mut self,
    r: &mut BinReader<'_>,
  ) -> Result<(), CodecError> {
    let n = r.u32()?;
    let mut seen = Vec::new();
    for _ in 0..n {
      let site = r.u32()?;
      let mask = r.u16()?;
      let bad = |what: &'static str| CodecError::InvalidValue {
        what,
        value: u64::from(site),
      };
      let entry = self
        .entries
        .get(&site)
        .ok_or_else(|| bad("stronghold chest tail site"))?;
      if seen.contains(&site) {
        return Err(bad("duplicate stronghold chest tail site"));
      }
      seen.push(site);
      let fixed = entry
        .with_chest_mask(mask)
        .ok_or_else(|| bad("stronghold chest mask"))?;
      self.entries.insert(site, fixed);
    }
    Ok(())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn round_trip(record: &StrongholdRecord) -> StrongholdRecord {
    let mut w = BinWriter::new();
    Codec::encode(record, &mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let back = <StrongholdRecord as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    back
  }

  #[test]
  fn r532_a_record_round_trips() {
    let mut record = StrongholdRecord::new();
    record.grant(0, 1, 0);
    record.grant(0, 1, 2);
    record.grant(127, 5, 2);
    record.pay(127, 5);
    record.reveal(42);
    record.take_kit(42, 6);
    record.take_kit(42, 0);
    assert_eq!(round_trip(&record), record);
    assert_eq!(record.touched_sites(), vec![0, 42, 127]);
  }

  #[test]
  fn r532_an_empty_record_round_trips_and_is_five_bytes() {
    let mut w = BinWriter::new();
    Codec::encode(&StrongholdRecord::new(), &mut w);
    assert_eq!(w.len(), 5);
    let empty = StrongholdRecord::new();
    assert_eq!(round_trip(&empty), empty);
  }

  #[test]
  fn r532_the_save_form_carries_a_player_key_of_zero() {
    let mut record = StrongholdRecord::new();
    record.grant(3, 2, 1);
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    let bytes = w.into_bytes();
    // form, count, then the player key and the site index.
    assert_eq!(&bytes[0..5], &[1, 0, 0, 0, 1]);
    assert_eq!(&bytes[5..9], &[0, 0, 0, 0], "the player key");
    assert_eq!(&bytes[9..13], &[0, 0, 0, 3], "the site");
    let mut other = bytes.clone();
    other[8] = 1;
    let mut r = BinReader::new(&other);
    assert!(matches!(
      <StrongholdRecord as Codec>::decode(&mut r),
      Err(CodecError::InvalidValue {
        what: "stronghold record player key",
        ..
      })
    ));
  }

  #[test]
  fn r532_a_damaged_record_is_refused() {
    let mut w = BinWriter::new();
    w.u8(2);
    w.u32(0);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert!(<StrongholdRecord as Codec>::decode(&mut r).is_err());
    let mut w = BinWriter::new();
    w.u8(1);
    w.u32(1);
    w.u32(0);
    w.u32(128);
    w.u16(0);
    w.u8(0);
    w.bool(false);
    w.u8(0);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert!(<StrongholdRecord as Codec>::decode(&mut r).is_err());
  }

  #[test]
  fn r532_a_grant_is_noted_once_and_a_repeat_adds_nothing() {
    let mut record = StrongholdRecord::new();
    assert!(record.grant(5, 2, 1));
    assert!(!record.grant(5, 2, 1));
    assert_eq!(
      record.pending_changes(),
      &[RecordChange::Granted {
        site: 5,
        level: 2,
        arena: 1
      }]
    );
    assert_eq!(record.drain_changes().len(), 1);
    assert!(record.drain_changes().is_empty());
  }

  #[test]
  fn r532_every_method_notes_its_change() {
    let mut record = StrongholdRecord::new();
    record.grant(1, 1, 0);
    record.revoke(1, 1, 0);
    record.pay(1, 3);
    record.reveal(1);
    record.take_kit(1, 2);
    record.renew_kits(1);
    record.reset(1);
    let got = record.drain_changes();
    assert_eq!(got.len(), 7);
    assert!(got.iter().all(|c| c.site() == 1));
    assert!(record.touched_sites().is_empty());
  }

  #[test]
  fn r532_changes_do_not_count_in_equality() {
    let mut a = StrongholdRecord::new();
    a.grant(1, 1, 0);
    let mut b = a.clone();
    b.drain_changes();
    assert_eq!(a, b);
  }

  #[test]
  fn r532_renew_and_reset_work_per_site() {
    let mut record = StrongholdRecord::new();
    for place in 0..7 {
      record.take_kit(9, place);
    }
    record.take_kit(10, 0);
    assert!(record.renew_kits(9));
    assert!((0..7).all(|p| record.kit_due(9, p)));
    assert!(!record.kit_due(10, 0));
    record.grant(10, 1, 0);
    assert!(record.reset(10));
    assert!(record.kit_due(10, 0) && !record.has_credit(10, 1, 0));
    assert!(!record.reset(10));
  }

  #[test]
  #[should_panic(expected = "site is 0 to 127")]
  fn r532_site_128_is_refused() {
    StrongholdRecord::new().revealed(128);
  }

  #[test]
  fn r535_a_record_with_no_half_drawn_place_has_no_tail() {
    let mut record = StrongholdRecord::new();
    record.take_kit(4, 2);
    record.take_chest_kit(4, 3, 0);
    record.take_chest_kit(4, 3, 1);
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    // form, count, then one entry of 4 + 4 + 2 + 1 + 1 + 1 bytes.
    assert_eq!(w.len(), 1 + 4 + 13, "the first form, byte for byte");
    assert_eq!(round_trip(&record), record);
  }

  #[test]
  fn r535_one_chest_of_a_place_survives_the_save() {
    let mut record = StrongholdRecord::new();
    assert!(record.take_chest_kit(9, 2, 1));
    assert!(record.chest_kit_due(9, 2, 0));
    assert!(!record.chest_kit_due(9, 2, 1));
    assert!(record.kit_due(9, 2), "the other chest still holds a kit");
    let back = round_trip(&record);
    assert_eq!(back, record);
    assert!(back.chest_kit_due(9, 2, 0) && !back.chest_kit_due(9, 2, 1));
    let mut again = back.clone();
    assert!(again.renew_kits(9));
    assert!(again.chest_kit_due(9, 2, 1));
  }

  #[test]
  fn r535_a_chest_draw_is_noted_once_at_its_place() {
    let mut record = StrongholdRecord::new();
    assert!(record.take_chest_kit(3, 4, 0));
    assert!(!record.take_chest_kit(3, 4, 0));
    assert_eq!(
      record.drain_changes(),
      vec![RecordChange::KitTaken { site: 3, place: 4 }]
    );
  }

  #[test]
  fn r535_a_damaged_chest_tail_is_refused() {
    let mut record = StrongholdRecord::new();
    record.take_chest_kit(9, 2, 1);
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    let good = w.into_bytes();
    let n = good.len();
    // The tail is the tag, a count, a site and a mask. Tag 2 is the
    // sinking's since R549, so the unknown tag is 3 here.
    let mut unknown_tag = good.clone();
    unknown_tag[n - 11] = 3;
    let mut no_site = good.clone();
    no_site[n - 3] = 8;
    let mut disagrees = good.clone();
    disagrees[n - 1] = 0b11;
    disagrees[n - 2] = 0;
    for bad in [unknown_tag, no_site, disagrees] {
      let mut r = BinReader::new(&bad);
      assert!(<StrongholdRecord as Codec>::decode(&mut r).is_err());
    }
    let mut r = BinReader::new(&good);
    assert!(<StrongholdRecord as Codec>::decode(&mut r).is_ok());
  }

  #[test]
  fn r549_a_record_without_a_sinking_has_the_bytes_it_had() {
    let mut record = StrongholdRecord::new();
    record.grant(3, 5, 2);
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    assert_eq!(w.len(), 1 + 4 + 13, "the first form, byte for byte");
    assert_eq!(record.sinking(), None);
    assert_eq!(round_trip(&record).sinking(), None);
  }

  #[test]
  fn r549_a_sinking_round_trips_as_a_tail_of_fourteen_bytes() {
    let mut record = StrongholdRecord::new();
    record.grant(3, 5, 2);
    let kept = ShrineSinking {
      site: 3,
      start: 123_456_789_012,
      forced: false,
    };
    record.set_sinking(Some(kept));
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes.len(), 1 + 4 + 13 + 14);
    assert_eq!(bytes[18], 2, "the tag of the sinking");
    let back = round_trip(&record);
    assert_eq!(back.sinking(), Some(kept));
    assert_eq!(back, record);
    // A forced sinking of a stronghold with no entry is kept too.
    let mut bare = StrongholdRecord::new();
    bare.set_sinking(Some(ShrineSinking {
      site: 127,
      start: 0,
      forced: true,
    }));
    let back = round_trip(&bare);
    assert_eq!(back.sinking(), bare.sinking());
    assert!(back.touched_sites().is_empty());
    // The sinking counts in equality.
    assert_ne!(bare, StrongholdRecord::new());
    bare.set_sinking(None);
    assert_eq!(bare, StrongholdRecord::new());
  }

  #[test]
  fn r549_the_sinking_follows_the_chest_tail() {
    let mut record = StrongholdRecord::new();
    record.take_chest_kit(9, 2, 1);
    record.set_sinking(Some(ShrineSinking {
      site: 9,
      start: 77,
      forced: true,
    }));
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    let bytes = w.into_bytes();
    // Form and count 5, one entry 13, the chest tail 11, the sinking 14.
    assert_eq!(bytes.len(), 5 + 13 + 11 + 14);
    assert_eq!((bytes[18], bytes[29]), (1, 2), "chests, then the sinking");
    let back = round_trip(&record);
    assert_eq!(back, record);
    assert!(!back.chest_kit_due(9, 2, 1));
    // A save from before R549 ends after the chest tail and still reads.
    let mut r = BinReader::new(&bytes[..29]);
    let old = <StrongholdRecord as Codec>::decode(&mut r).expect("decodes");
    r.finish().expect("no trailing bytes");
    assert_eq!(old.sinking(), None);
    assert!(!old.chest_kit_due(9, 2, 1));
  }

  #[test]
  fn r549_a_damaged_sinking_tail_is_refused() {
    let mut record = StrongholdRecord::new();
    record.set_sinking(Some(ShrineSinking {
      site: 9,
      start: 77,
      forced: false,
    }));
    let mut w = BinWriter::new();
    Codec::encode(&record, &mut w);
    let good = w.into_bytes();
    let n = good.len();
    assert_eq!(n, 5 + 14);
    // The tail is the tag, the site, the start and the flag.
    let mut unknown_tag = good.clone();
    unknown_tag[n - 14] = 3;
    let mut far_site = good.clone();
    far_site[n - 10] = 128;
    let mut no_flag = good.clone();
    no_flag[n - 1] = 2;
    let cut = good[..n - 1].to_vec();
    for bad in [unknown_tag, far_site, no_flag, cut] {
      let mut r = BinReader::new(&bad);
      assert!(<StrongholdRecord as Codec>::decode(&mut r).is_err());
    }
    // Nothing follows the sinking: a chest tail after it is left over.
    let mut late = good.clone();
    late.extend_from_slice(&[1, 0, 0, 0, 0]);
    let mut r = BinReader::new(&late);
    <StrongholdRecord as Codec>::decode(&mut r).expect("the record reads");
    assert!(r.finish().is_err(), "five bytes are left");
    let mut r = BinReader::new(&good);
    assert!(<StrongholdRecord as Codec>::decode(&mut r).is_ok());
  }

  #[test]
  #[should_panic(expected = "site is 0 to 127")]
  fn r549_a_sinking_of_site_128_is_refused() {
    StrongholdRecord::new().set_sinking(Some(ShrineSinking {
      site: 128,
      start: 0,
      forced: false,
    }));
  }
}
