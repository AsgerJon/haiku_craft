//! Container: a fixed list of slots (Spec 12.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, DecodeContext};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most slots one container holds: a large chest's 54 (Spec 12.4
/// (L5521)).
const MAX_SLOTS: usize = 54;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The slots of a chest (Spec 4.4.12, 12.4).
#[derive(Clone, Debug, PartialEq)]
pub struct Container {
  slots: Vec<Option<ItemStack>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Container {
  /// An empty container of `size` slots (a chest has 27, (L5521)).
  ///
  /// # Panics
  ///
  /// When `size` is above 54, the large chest.
  pub fn new(size: usize) -> Container {
    assert!(
      size <= MAX_SLOTS,
      "a container has at most {MAX_SLOTS} slots, not {size}"
    );
    Container {
      slots: vec![None; size],
    }
  }

  /// The number of slots, filled or not.
  pub fn len(&self) -> usize {
    self.slots.len()
  }

  /// Whether the container has no slots at all.
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// The stack in slot `i`.
  ///
  /// # Panics
  ///
  /// When `i` is not below `len()`.
  pub fn slot(&self, i: usize) -> Option<&ItemStack> {
    self.check(i);
    self.slots[i].as_ref()
  }

  /// Slot `i` for writing.
  ///
  /// # Panics
  ///
  /// When `i` is not below `len()`.
  pub fn slot_mut(&mut self, i: usize) -> &mut Option<ItemStack> {
    self.check(i);
    &mut self.slots[i]
  }

  /// Empties every slot, returning the stacks in slot order (the
  /// spill of Spec 4.4.12).
  pub fn take_all(&mut self) -> Vec<ItemStack> {
    self.slots.iter_mut().filter_map(Option::take).collect()
  }

  /// Writes the slot count, then each slot.
  pub(crate) fn encode(&self, w: &mut BinWriter, c: &Content) {
    let len = u32::try_from(self.len()).expect("at most 54 slots");
    w.u32(len);
    for slot in &self.slots {
      ItemStack::encode_slot(slot, w, c);
    }
  }

  /// Reads a container written by `encode`.
  ///
  /// # Errors
  ///
  /// `LengthTooLarge` above 54 slots, or any slot error.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Container, CodecError> {
    let len = usize::try_from(r.u32()?)
      .expect("a u32 length fits in usize on supported targets");
    if len > MAX_SLOTS {
      return Err(CodecError::LengthTooLarge {
        len,
        max: MAX_SLOTS,
      });
    }
    let mut out = Container::new(len);
    for slot in out.slots.iter_mut() {
      *slot = ItemStack::decode_slot(r, ctx)?;
    }
    Ok(out)
  }

  /// Panics unless `i` is a slot.
  fn check(&self, i: usize) {
    assert!(
      i < self.len(),
      "container slot {i} is not below {}",
      self.len()
    );
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::ItemKind;

  fn content() -> &'static Content {
    Content::get()
  }

  #[test]
  fn spec_12_4_chest_has_27_slots() {
    let chest = Container::new(27);
    assert_eq!(chest.len(), 27);
    assert!(!chest.is_empty());
    assert!(chest.slot(26).is_none());
    assert!(Container::new(0).is_empty());
  }

  #[test]
  #[should_panic(expected = "at most 54 slots, not 55")]
  fn spec_12_4_no_container_exceeds_the_large_chest() {
    Container::new(55);
  }

  #[test]
  #[should_panic(expected = "container slot 27 is not below 27")]
  fn slots_are_bounded() {
    Container::new(27).slot(27);
  }

  #[test]
  fn take_all_empties_in_slot_order() {
    let c = content();
    let mut chest = Container::new(27);
    *chest.slot_mut(9) = Some(ItemStack::of(ItemKind::Stick, 2, c));
    *chest.slot_mut(3) = Some(ItemStack::of(ItemKind::Flint, 1, c));
    let out = chest.take_all();
    assert_eq!(out.len(), 2);
    assert_eq!(out[0].count, 1);
    assert!(chest.slot(9).is_none());
    assert_eq!(chest.len(), 27);
  }

  #[test]
  fn codec_round_trips() {
    let c = content();
    let mut chest = Container::new(27);
    *chest.slot_mut(0) = Some(ItemStack::of(ItemKind::Bone, 12, c));
    *chest.slot_mut(26) = Some(ItemStack::of(ItemKind::Bucket, 16, c));
    let mut w = BinWriter::new();
    chest.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert_eq!(Container::decode(&mut r, &mut ctx), Ok(chest));
    r.finish().expect("no trailing bytes");
  }

  #[test]
  fn decode_rejects_more_than_54_slots() {
    let mut w = BinWriter::new();
    w.u32(55);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content());
    assert_eq!(
      Container::decode(&mut r, &mut ctx),
      Err(CodecError::LengthTooLarge { len: 55, max: 54 })
    );
  }
}
