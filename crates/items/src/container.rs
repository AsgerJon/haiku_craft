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

/// How far a lid moves in one tick, from 0 (shut) to 1 (open): ten ticks,
/// half a second (APPROX, R223).
pub const LID_STEP: f32 = 0.1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The slots of a chest, barrel, or shulker box (Spec 4.4.12, 12.4), and how
/// far its lid is open. The lid is a presentation state: it is not saved
/// (R223).
#[derive(Clone, Debug, PartialEq)]
pub struct Container {
  slots: Vec<Option<ItemStack>>,
  /// The lid's openness at the last tick, from 0 to 1.
  lid: f32,
  /// The lid's openness at the tick before, from 0 to 1.
  lid_prev: f32,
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
      lid: 0.0,
      lid_prev: 0.0,
    }
  }

  /// A container holding `slots` in order, its lid shut.
  ///
  /// # Panics
  ///
  /// When there are more than 54 slots, the large chest.
  pub fn from_slots(slots: Vec<Option<ItemStack>>) -> Container {
    assert!(
      slots.len() <= MAX_SLOTS,
      "a container has at most {MAX_SLOTS} slots, not {}",
      slots.len()
    );
    Container {
      slots,
      lid: 0.0,
      lid_prev: 0.0,
    }
  }

  /// The slots in order, empty slots kept as `None`.
  pub fn into_slots(self) -> Vec<Option<ItemStack>> {
    self.slots
  }

  /// Moves the lid one tick toward open (`open`) or shut, by `LID_STEP`
  /// (R223).
  pub fn step_lid(&mut self, open: bool) {
    self.lid_prev = self.lid;
    let target = if open { 1.0 } else { 0.0 };
    self.lid = if self.lid < target {
      (self.lid + LID_STEP).min(target)
    } else {
      (self.lid - LID_STEP).max(target)
    };
  }

  /// The lid's openness, from 0 (shut) to 1 (open), `partial` of the way
  /// from the last tick to this one (R223).
  pub fn lid_at(&self, partial: f32) -> f32 {
    self.lid_prev + (self.lid - self.lid_prev) * partial
  }

  /// Whether the lid is shut and was shut at the last tick, so that a step
  /// toward shut changes nothing (R584).
  pub fn is_shut(&self) -> bool {
    self.lid == 0.0 && self.lid_prev == 0.0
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

  /// Takes one item from slot `i`, leaving the rest of its stack, or
  /// nothing when the slot is empty (a dispenser's or dropper's ejection,
  /// R307).
  ///
  /// # Panics
  ///
  /// When `i` is not below `len()`.
  pub fn take_one(&mut self, i: usize) -> Option<ItemStack> {
    self.check(i);
    let count = self.slots[i].as_ref()?.count;
    if count == 1 {
      self.slots[i].take()
    } else {
      self.slots[i].as_mut().map(|stack| stack.split(1))
    }
  }

  /// Puts `stack` into this container: first onto matching stacks with
  /// room, then into empty slots, in slot order. Returns what does not fit
  /// (Spec 12.4; R307).
  pub fn insert(
    &mut self,
    stack: ItemStack,
    c: &Content,
  ) -> Option<ItemStack> {
    let max = stack.max_stack(c);
    let mut rest = stack;
    for held in self.slots.iter_mut().flatten() {
      if held.stacks_with(&rest) && held.count < max {
        let moved = (max - held.count).min(rest.count);
        held.count += moved;
        rest.count -= moved;
        if rest.count == 0 {
          return None;
        }
      }
    }
    for slot in self.slots.iter_mut() {
      if slot.is_none() {
        *slot = Some(rest);
        return None;
      }
    }
    Some(rest)
  }

  /// Whether `stack` goes in whole, as `insert` would place it (R308): an
  /// empty slot takes any stack, else the room left in the matching stacks
  /// must hold the count. The container is not changed.
  pub fn fits(&self, stack: &ItemStack, c: &Content) -> bool {
    let max = u32::from(stack.max_stack(c));
    let mut room = 0_u32;
    for slot in &self.slots {
      match slot {
        None => return true,
        Some(held) if held.stacks_with(stack) => {
          room += max.saturating_sub(u32::from(held.count));
        }
        Some(_) => {}
      }
    }
    room >= u32::from(stack.count)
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
  fn from_slots_keeps_order_and_into_slots_returns_them() {
    let c = content();
    let mut slots = vec![None; 27];
    slots[5] = Some(ItemStack::of(ItemKind::Bone, 3, c));
    slots[26] = Some(ItemStack::of(ItemKind::Flint, 1, c));
    let chest = Container::from_slots(slots.clone());
    assert_eq!(chest.len(), 27);
    assert_eq!(chest.lid_at(1.0), 0.0);
    assert_eq!(chest.into_slots(), slots);
  }

  #[test]
  #[should_panic(expected = "at most 54 slots, not 55")]
  fn from_slots_rejects_more_than_54_slots() {
    Container::from_slots(vec![None; 55]);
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

  #[test]
  fn r223_a_lid_opens_one_step_a_tick_and_stops_open() {
    let mut c = Container::new(27);
    c.step_lid(true);
    assert!((c.lid_at(1.0) - LID_STEP).abs() < 1e-6);
    for _ in 0..20 {
      c.step_lid(true);
    }
    assert_eq!(c.lid_at(1.0), 1.0);
  }

  #[test]
  fn r223_a_lid_closes_back_to_shut() {
    let mut c = Container::new(27);
    for _ in 0..20 {
      c.step_lid(true);
    }
    c.step_lid(false);
    assert!((c.lid_at(1.0) - (1.0 - LID_STEP)).abs() < 1e-6);
    for _ in 0..20 {
      c.step_lid(false);
    }
    assert_eq!(c.lid_at(1.0), 0.0);
  }

  #[test]
  fn r223_the_lid_is_between_the_last_two_ticks_at_a_partial_tick() {
    let mut c = Container::new(27);
    c.step_lid(true);
    c.step_lid(true);
    let half = c.lid_at(0.5);
    assert!((half - 1.5 * LID_STEP).abs() < 1e-6, "{half}");
  }

  #[test]
  fn r584_a_lid_is_shut_once_it_has_stood_still_for_a_tick() {
    let mut c = Container::new(27);
    assert!(c.is_shut());
    c.step_lid(true);
    assert!(!c.is_shut(), "it opens");
    c.step_lid(false);
    assert!(!c.is_shut(), "it came down in this tick");
    c.step_lid(false);
    assert!(c.is_shut());
  }

  #[test]
  fn r307_take_one_leaves_the_rest_of_the_stack() {
    let mut c = Container::new(9);
    *c.slot_mut(2) = Some(ItemStack::of(ItemKind::Stick, 3, content()));
    let one = c.take_one(2).expect("a stick");
    let stick = ItemStack::of(ItemKind::Stick, 1, content());
    assert_eq!((one.item, one.count), (stick.item, 1));
    assert_eq!(c.slot(2).map(|s| s.count), Some(2), "two stay");
    assert_eq!(c.take_one(5), None, "an empty slot gives nothing");
  }

  #[test]
  fn r307_take_one_empties_a_single_item_slot() {
    let mut c = Container::new(9);
    *c.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, 1, content()));
    assert!(c.take_one(0).is_some());
    assert_eq!(c.slot(0), None);
  }

  #[test]
  fn r307_insert_stacks_then_fills_an_empty_slot() {
    let mut c = Container::new(2);
    *c.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, 60, content()));
    let ten = ItemStack::of(ItemKind::Stick, 10, content());
    let rest = c.insert(ten, content());
    assert_eq!(rest, None, "fits in the stack and the empty slot");
    assert_eq!(c.slot(0).map(|s| s.count), Some(64));
    assert_eq!(c.slot(1).map(|s| s.count), Some(6));
  }

  #[test]
  fn r307_insert_returns_what_does_not_fit() {
    let mut c = Container::new(1);
    *c.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, 64, content()));
    let five = ItemStack::of(ItemKind::Stick, 5, content());
    let rest = c.insert(five, content());
    assert_eq!(rest.map(|s| s.count), Some(5), "no room is left");
    assert_eq!(c.slot(0).map(|s| s.count), Some(64));
  }

  #[test]
  fn r308_fits_is_true_while_a_slot_is_empty() {
    let c_ = content();
    let stick = ItemStack::of(ItemKind::Stick, 1, c_);
    let max = stick.max_stack(c_);
    let mut full = Container::new(2);
    *full.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, max, c_));
    assert!(full.fits(&stick, c_), "slot 1 is empty");
    *full.slot_mut(1) = Some(ItemStack::of(ItemKind::Flint, 1, c_));
    assert!(!full.fits(&stick, c_), "both slots are taken");
  }

  #[test]
  fn r308_fits_counts_the_room_left_in_matching_stacks() {
    let c_ = content();
    let mut c = Container::new(1);
    let max = ItemStack::of(ItemKind::Stick, 1, c_).max_stack(c_);
    *c.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, max - 1, c_));
    let one = ItemStack::of(ItemKind::Stick, 1, c_);
    let two = ItemStack::of(ItemKind::Stick, 2, c_);
    assert!(c.fits(&one, c_), "one stick fills the last room");
    assert!(!c.fits(&two, c_), "two sticks do not fit one room");
  }

  #[test]
  fn r308_fits_matches_insert_and_leaves_the_container_alone() {
    let c_ = content();
    let mut c = Container::new(1);
    *c.slot_mut(0) = Some(ItemStack::of(ItemKind::Flint, 1, c_));
    let stick = ItemStack::of(ItemKind::Stick, 1, c_);
    assert!(!c.fits(&stick, c_), "a flint slot takes no stick");
    assert_eq!(c.slot(0).map(|s| s.count), Some(1), "unchanged");
    let flint = ItemStack::of(ItemKind::Flint, 1, c_);
    assert!(c.fits(&flint, c_));
    assert!(c.insert(flint, c_).is_none(), "insert agrees with fits");
  }
}
