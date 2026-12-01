//! Hopper: the five-slot store and the transfer cooldown of a Hopper
//! (Spec 5.11, L2280 to L2287; R308).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, DecodeContext};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::Container;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Slots of a hopper: one row of five (Spec 5.11, L5522; R308).
pub(crate) const HOPPER_SLOTS: usize = 5;

/// Ticks a hopper waits after each transfer before it can move again: 8
/// ticks, 0.4 s (Spec 5.11, L2283; R308).
pub(crate) const TRANSFER_COOLDOWN: u8 = 8;

/// Field name for a hopper record whose slot count is not five (crate
/// README, Disk layout; R308).
const SLOTS_FIELD: &str = "hopper slot count";

/// Field name for a hopper cooldown above the transfer cooldown (crate
/// README, Disk layout; R308).
const COOLDOWN_FIELD: &str = "hopper cooldown";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The store of a Hopper, and how many ticks it waits before it can
/// transfer again (Spec 5.11; R308). Both are saved, so a reload keeps
/// the wait.
#[derive(Clone, Debug, PartialEq)]
pub struct Hopper {
  store: Container,
  /// Ticks left before the next transfer, from 0 (free) to 8.
  cooldown: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Hopper {
  /// An empty hopper with five slots and no cooldown.
  pub fn new() -> Hopper {
    Hopper {
      store: Container::new(HOPPER_SLOTS),
      cooldown: 0,
    }
  }

  /// The five slots of the hopper.
  pub fn store(&self) -> &Container {
    &self.store
  }

  /// The five slots of the hopper, for writing.
  pub fn store_mut(&mut self) -> &mut Container {
    &mut self.store
  }

  /// The ticks left before the next transfer, 0 when it may move.
  pub fn cooldown(&self) -> u8 {
    self.cooldown
  }

  /// Starts the wait after a transfer: 8 ticks (Spec 5.11, L2283).
  pub fn start_cooldown(&mut self) {
    self.cooldown = TRANSFER_COOLDOWN;
  }

  /// Counts the wait down by one tick, not below 0.
  pub fn count_down(&mut self) {
    self.cooldown = self.cooldown.saturating_sub(1);
  }

  /// The store, given up with the hopper (its contents spill, L1743).
  pub fn into_store(self) -> Container {
    self.store
  }

  /// Writes the store, then the cooldown.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    self.store.encode(w, c);
    w.u8(self.cooldown);
  }

  /// Reads a hopper written by `encode`.
  ///
  /// # Errors
  ///
  /// `InvalidValue` when the store does not hold five slots or the
  /// cooldown is above 8, or any slot error.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Hopper, CodecError> {
    let store = Container::decode(r, ctx)?;
    if store.len() != HOPPER_SLOTS {
      return Err(CodecError::InvalidValue {
        what: SLOTS_FIELD,
        value: store.len() as u64,
      });
    }
    let cooldown = r.u8()?;
    if cooldown > TRANSFER_COOLDOWN {
      return Err(CodecError::InvalidValue {
        what: COOLDOWN_FIELD,
        value: u64::from(cooldown),
      });
    }
    Ok(Hopper { store, cooldown })
  }
}

impl Default for Hopper {
  fn default() -> Hopper {
    Hopper::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ItemStack;
  use haiku_content::ItemKind;

  fn content() -> &'static Content {
    Content::get()
  }

  #[test]
  fn r308_a_new_hopper_has_five_empty_slots_and_no_cooldown() {
    let h = Hopper::new();
    assert_eq!(h.store().len(), 5);
    assert!((0..5).all(|i| h.store().slot(i).is_none()));
    assert_eq!(h.cooldown(), 0);
    assert_eq!(Hopper::default(), h);
  }

  #[test]
  fn r308_a_transfer_starts_an_8_tick_wait_that_counts_down() {
    let mut h = Hopper::new();
    h.start_cooldown();
    assert_eq!(h.cooldown(), TRANSFER_COOLDOWN);
    assert_eq!(TRANSFER_COOLDOWN, 8, "L2283");
    for _ in 0..8 {
      h.count_down();
    }
    assert_eq!(h.cooldown(), 0);
    h.count_down();
    assert_eq!(h.cooldown(), 0, "the wait does not go below 0");
  }

  #[test]
  fn r308_a_hopper_round_trips_its_store_and_cooldown() {
    let c = content();
    let mut h = Hopper::new();
    *h.store_mut().slot_mut(4) = Some(ItemStack::of(ItemKind::Stick, 3, c));
    h.start_cooldown();
    h.count_down();
    let mut w = BinWriter::new();
    h.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert_eq!(Hopper::decode(&mut r, &mut ctx), Ok(h));
    r.finish().expect("no trailing bytes");
  }

  #[test]
  fn r308_a_store_that_is_not_five_slots_is_refused() {
    let c = content();
    let mut w = BinWriter::new();
    Container::new(27).encode(&mut w, c);
    w.u8(0);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert_eq!(
      Hopper::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: SLOTS_FIELD,
        value: 27,
      })
    );
  }

  #[test]
  fn r308_a_cooldown_above_8_is_refused() {
    let c = content();
    let mut w = BinWriter::new();
    Container::new(HOPPER_SLOTS).encode(&mut w, c);
    w.u8(9);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert_eq!(
      Hopper::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: COOLDOWN_FIELD,
        value: 9,
      })
    );
  }
}
