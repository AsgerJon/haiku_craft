//! Pedestal: the one item a pedestal holds and the clock of the ritual
//! (design 6.1, 6.3; R533).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, DecodeContext, ItemKind};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks the ritual runs, 5 seconds (design 6.3: "about 5 seconds"; the
/// owner's brief of R533 fixes it at 100 ticks of game time).
pub const RITUAL_TICKS: u16 = 100;

/// Field name for a pedestal that holds more than one item (R533).
const COUNT_FIELD: &str = "pedestal item count";

/// Field name for a ritual clock above the ritual's length (R533).
const CLOCK_FIELD: &str = "pedestal ritual clock";

/// Field name for a running ritual on a pedestal that holds an item
/// (R533).
const BUSY_FIELD: &str = "pedestal ritual with an item";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block entity of a Pedestal and a Keystone Pedestal (design 6.1;
/// R533).
///
/// It holds at most one item, count 1. The keystone's entity also holds
/// the ritual's clock: the ticks left of a running ritual, 0 when none
/// runs. The clock is saved with the entity, so a ritual survives a save
/// and reload in the middle, and it counts down only while the keystone's
/// chunk ticks. An ordinary pedestal's clock is always 0; whether a
/// ritual locks it is read from the keystone (`ritual_near`).
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pedestal {
  /// The item that floats above the pedestal, count 1.
  item: Option<ItemStack>,
  /// Ticks left of a running ritual, 0 for none, at most 100.
  ritual_left: u16,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Pedestal {
  /// An empty pedestal with no ritual.
  pub fn new() -> Pedestal {
    Pedestal::default()
  }

  /// The item above the pedestal, which a renderer draws.
  pub fn item(&self) -> Option<&ItemStack> {
    self.item.as_ref()
  }

  /// Whether the pedestal holds an Eye of Ender.
  pub fn holds_eye(&self, c: &Content) -> bool {
    self
      .item
      .as_ref()
      .is_some_and(|s| s.def(c).kind == ItemKind::EyeOfEnder)
  }

  /// Sets `stack` on the empty pedestal.
  ///
  /// # Panics
  ///
  /// When the pedestal holds an item, or `stack` does not hold exactly
  /// one item (design 6.1: one item). Callers split one off a held
  /// stack first.
  pub fn set(&mut self, stack: ItemStack) {
    assert!(self.item.is_none(), "the pedestal already holds an item");
    assert!(stack.count == 1, "a pedestal holds one item, not a stack");
    self.item = Some(stack);
  }

  /// Takes the item off the pedestal.
  pub fn take(&mut self) -> Option<ItemStack> {
    self.item.take()
  }

  /// The item, given up with the pedestal (it spills when the pedestal
  /// breaks, R533).
  pub fn into_item(self) -> Option<ItemStack> {
    self.item
  }

  /// The ticks left of a running ritual, 0 when none runs.
  pub fn ritual_left(&self) -> u16 {
    self.ritual_left
  }

  /// Whether a ritual runs on this keystone.
  pub fn is_running(&self) -> bool {
    self.ritual_left > 0
  }

  /// The progress of a running ritual from 0 to 1, for a renderer: 0
  /// when none runs.
  pub fn ritual_progress(&self) -> f32 {
    if self.ritual_left == 0 {
      return 0.0;
    }
    1.0 - f32::from(self.ritual_left) / f32::from(RITUAL_TICKS)
  }

  /// Starts the ritual on this keystone: 100 ticks left.
  ///
  /// # Panics
  ///
  /// When the pedestal holds an item or a ritual already runs.
  pub fn start_ritual(&mut self) {
    assert!(self.item.is_none(), "a ritual starts on an empty keystone");
    assert!(self.ritual_left == 0, "a ritual already runs here");
    self.ritual_left = RITUAL_TICKS;
  }

  /// Counts the ritual down one tick. Returns true when this tick was
  /// the last: the clock reads 0 and the ritual is done.
  ///
  /// # Panics
  ///
  /// When no ritual runs.
  pub fn advance_ritual(&mut self) -> bool {
    assert!(self.ritual_left > 0, "no ritual runs here");
    self.ritual_left -= 1;
    self.ritual_left == 0
  }

  /// Ends the ritual with nothing made.
  pub fn cancel_ritual(&mut self) {
    self.ritual_left = 0;
  }

  /// Writes the item slot, then the ritual clock as a `u16`.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    ItemStack::encode_slot(&self.item, w, c);
    w.u16(self.ritual_left);
  }

  /// Reads a pedestal written by `encode`.
  ///
  /// An item the catalog lacks is recorded in `ctx.unknown_items` and
  /// the pedestal comes back empty.
  ///
  /// # Errors
  ///
  /// `InvalidValue` for a stack of more than one item, a clock above
  /// 100, or a running ritual on a pedestal that holds an item; or any
  /// slot error.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Pedestal, CodecError> {
    let item = ItemStack::decode_slot(r, ctx)?;
    let ritual_left = r.u16()?;
    if let Some(stack) = &item {
      if stack.count != 1 {
        return Err(CodecError::InvalidValue {
          what: COUNT_FIELD,
          value: u64::from(stack.count),
        });
      }
    }
    if ritual_left > RITUAL_TICKS {
      return Err(CodecError::InvalidValue {
        what: CLOCK_FIELD,
        value: u64::from(ritual_left),
      });
    }
    if ritual_left > 0 && item.is_some() {
      return Err(CodecError::InvalidValue {
        what: BUSY_FIELD,
        value: u64::from(ritual_left),
      });
    }
    Ok(Pedestal { item, ritual_left })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::ContentCodec;

  use crate::BlockEntity;

  fn c() -> &'static Content {
    Content::get()
  }

  fn eye() -> ItemStack {
    ItemStack::of(ItemKind::EyeOfEnder, 1, c())
  }

  fn round_trip(e: &BlockEntity) -> BlockEntity {
    let mut w = BinWriter::new();
    e.encode(&mut w, c());
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c());
    let out = BlockEntity::decode(&mut r, &mut ctx).expect("decodes");
    r.finish().expect("no trailing bytes");
    out
  }

  #[test]
  fn r533_a_pedestal_holds_one_item_and_gives_it_back() {
    let mut p = Pedestal::new();
    assert!(p.item().is_none() && !p.holds_eye(c()));
    p.set(eye());
    assert!(p.holds_eye(c()));
    assert_eq!(p.take(), Some(eye()));
    assert!(p.item().is_none());
  }

  #[test]
  #[should_panic(expected = "already holds an item")]
  fn r533_a_second_item_is_refused() {
    let mut p = Pedestal::new();
    p.set(eye());
    p.set(eye());
  }

  #[test]
  #[should_panic(expected = "holds one item")]
  fn r533_a_stack_is_refused() {
    let mut p = Pedestal::new();
    p.set(ItemStack::of(ItemKind::EyeOfEnder, 2, c()));
  }

  #[test]
  fn r533_the_clock_counts_100_ticks_and_reports_the_last() {
    let mut p = Pedestal::new();
    assert_eq!(p.ritual_progress(), 0.0);
    p.start_ritual();
    assert_eq!(p.ritual_left(), RITUAL_TICKS);
    for _ in 0..99 {
      assert!(!p.advance_ritual());
    }
    assert!(p.is_running());
    assert!(p.ritual_progress() > 0.98 && p.ritual_progress() < 1.0);
    assert!(p.advance_ritual());
    assert!(!p.is_running());
  }

  #[test]
  fn r533_a_pedestal_with_its_clock_round_trips() {
    let mut keystone = Pedestal::new();
    keystone.start_ritual();
    for _ in 0..37 {
      keystone.advance_ritual();
    }
    let e = BlockEntity::Pedestal(Box::new(keystone));
    assert_eq!(round_trip(&e), e);
    let mut full = Pedestal::new();
    full.set(eye());
    let e = BlockEntity::Pedestal(Box::new(full));
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn r533_a_record_with_a_bad_clock_or_count_is_refused() {
    let bad = |item: Option<ItemStack>, clock: u16| {
      let mut w = BinWriter::new();
      w.u8(8);
      ItemStack::encode_slot(&item, &mut w, c());
      w.u16(clock);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      let mut ctx = DecodeContext::new(c());
      BlockEntity::decode(&mut r, &mut ctx)
    };
    assert!(bad(None, 100).is_ok());
    assert!(bad(None, 101).is_err(), "clock above the ritual");
    assert!(bad(Some(eye()), 5).is_err(), "a ritual on a full keystone");
    let two = ItemStack::of(ItemKind::EyeOfEnder, 2, c());
    assert!(bad(Some(two), 0).is_err(), "two items");
  }
}
