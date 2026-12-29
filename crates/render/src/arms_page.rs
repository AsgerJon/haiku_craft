//! ArmsPage: the composed pictures of banners and shields, side by side in
//! one picture of the skin sheet (R652).
//!
//! A design is composed once and stays in its slot for as long as it is
//! seen. A new one takes a slot that nobody has looked at in this frame, the
//! longest unseen first, and only when every slot is in sight does the page
//! grow. So a frame in which no new design appears costs a look-up for each
//! banner, a new design costs the composing of one picture and the sending
//! of that slot, and the whole sheet is built anew only for more designs in
//! one frame than the page has room for.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use crate::arms_key::ArmsKey;
use crate::arms_looks::ArmsLooks;
use crate::arms_set::ArmsSet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The slots in one row of the page (own tunable). A row of pictures with
/// two texels to a unit is just narrower than the skin sheet.
const SLOTS_PER_ROW: usize = 12;

/// The rows that the page begins with: room for 60 designs (own tunable).
const FIRST_ROWS: usize = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The page: slots of one size, each with the picture of one design.
#[derive(Debug)]
pub(crate) struct ArmsPage {
  /// The pictures that the designs are composed of.
  looks: ArmsLooks,
  /// The width and the height of a slot in texels.
  slot: (u32, u32),
  /// The texels of the page, row by row.
  texels: Vec<u32>,
  /// The design in each slot, or None in one that was never used.
  keys: Vec<Option<ArmsKey>>,
  /// The frame in which each slot was last looked at.
  seen: Vec<u64>,
  /// The slot of each design that has one.
  places: HashMap<ArmsKey, usize>,
  /// The number of the frame, from 1.
  frame: u64,
  /// How often the page has grown.
  grown: u64,
  /// The slots that were filled since `take_fresh`.
  fresh: Vec<usize>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmsPage {
  /// An empty page for the designs of `looks`.
  pub(crate) fn new(looks: ArmsLooks) -> ArmsPage {
    let (cloth, plate) = (looks.cloth.size(), looks.plate.size());
    let slot = (cloth.0.max(plate.0), cloth.1.max(plate.1));
    let mut page = ArmsPage {
      looks,
      slot,
      texels: Vec::new(),
      keys: Vec::new(),
      seen: Vec::new(),
      places: HashMap::new(),
      frame: 1,
      grown: 0,
      fresh: Vec::new(),
    };
    for _ in 0..FIRST_ROWS {
      page.add_row();
    }
    page
  }

  /// The pictures that the designs are composed of.
  pub(crate) fn looks(&self) -> &ArmsLooks {
    &self.looks
  }

  /// The texels to a unit of the picture of `key`.
  pub(crate) fn fine(&self, key: ArmsKey) -> u32 {
    self.set_of(key).0.fine()
  }

  /// The width and the height of the page in texels.
  pub(crate) fn size(&self) -> (u32, u32) {
    let rows = self.keys.len() / SLOTS_PER_ROW;
    let count = |n: usize| u32::try_from(n).expect("a small count");
    (count(SLOTS_PER_ROW) * self.slot.0, count(rows) * self.slot.1)
  }

  /// The texel at column `x` and row `y` of the page, as 0xAARRGGBB.
  ///
  /// # Panics
  ///
  /// When the texel is outside the page.
  pub(crate) fn texel(&self, x: u32, y: u32) -> u32 {
    let (width, height) = self.size();
    assert!(x < width && y < height, "{x}, {y} is off the page");
    self.texels[(y * width + x) as usize]
  }

  /// How often the page has grown, which changes its place in the sheet.
  pub(crate) fn grown(&self) -> u64 {
    self.grown
  }

  /// Starts a frame. What was looked at before it may give up its slot.
  pub(crate) fn begin_frame(&mut self) {
    self.frame += 1;
  }

  /// The column and the row of the first texel of the picture of `key`,
  /// which is composed when the page does not have it yet.
  pub(crate) fn origin(&mut self, key: ArmsKey) -> (u32, u32) {
    let slot = match self.places.get(&key) {
      Some(slot) => *slot,
      None => self.fill(key),
    };
    self.seen[slot] = self.frame;
    self.origin_of(slot)
  }

  /// The slots that were filled since the last call, each once or more.
  pub(crate) fn take_fresh(&mut self) -> Vec<usize> {
    std::mem::take(&mut self.fresh)
  }

  /// The slot `slot` as the GPU takes it: the place of its first texel in
  /// the page, its size, and its texels as red, green, blue and alpha.
  ///
  /// # Panics
  ///
  /// When the page has no such slot.
  pub(crate) fn slot_bytes(
    &self,
    slot: usize,
  ) -> ((u32, u32), (u32, u32), Vec<u8>) {
    assert!(slot < self.keys.len(), "the page has no slot {slot}");
    let (ox, oy) = self.origin_of(slot);
    let (width, height) = self.slot;
    let mut bytes = Vec::with_capacity((width * height * 4) as usize);
    for y in oy..oy + height {
      for x in ox..ox + width {
        let [alpha, red, green, blue] = self.texel(x, y).to_be_bytes();
        bytes.extend_from_slice(&[red, green, blue, alpha]);
      }
    }
    ((ox, oy), self.slot, bytes)
  }

  /// The pictures of which `key` is composed, and its arms.
  fn set_of(&self, key: ArmsKey) -> (&ArmsSet, haiku_content::BannerArms) {
    match key {
      ArmsKey::Cloth(arms) => (&self.looks.cloth, arms),
      ArmsKey::Plate(arms) => (&self.looks.plate, arms),
    }
  }

  /// Composes the picture of `key` into a slot, and returns the slot.
  fn fill(&mut self, key: ArmsKey) -> usize {
    let slot = self.free_slot();
    let (set, arms) = self.set_of(key);
    let ((width, height), picture) = (set.size(), set.compose(&arms));
    let (ox, oy) = self.origin_of(slot);
    let across = self.size().0 as usize;
    for y in 0..height as usize {
      let from = y * width as usize;
      let to = (oy as usize + y) * across + ox as usize;
      self.texels[to..to + width as usize]
        .copy_from_slice(&picture[from..from + width as usize]);
    }
    if let Some(old) = self.keys[slot].replace(key) {
      self.places.remove(&old);
    }
    self.places.insert(key, slot);
    self.fresh.push(slot);
    slot
  }

  /// A slot for a new design: one that was never used, else the longest
  /// unseen of those that nobody has looked at in this frame, else the first
  /// one of a new row.
  fn free_slot(&mut self) -> usize {
    if let Some(slot) = self.keys.iter().position(Option::is_none) {
      return slot;
    }
    let unseen = (0..self.keys.len())
      .filter(|slot| self.seen[*slot] < self.frame)
      .min_by_key(|slot| self.seen[*slot]);
    unseen.unwrap_or_else(|| {
      self.grown += 1;
      self.add_row()
    })
  }

  /// Adds a row of slots under the others and returns the first of them.
  /// What lies in the page stays where it is.
  fn add_row(&mut self) -> usize {
    let first = self.keys.len();
    let slots = first + SLOTS_PER_ROW;
    self.keys.resize(slots, None);
    self.seen.resize(slots, 0);
    let (width, height) = self.size();
    self.texels.resize((width * height) as usize, 0);
    first
  }

  /// The column and the row of the first texel of the slot `slot`.
  fn origin_of(&self, slot: usize) -> (u32, u32) {
    let at = |n: usize| u32::try_from(n).expect("a small count");
    let (column, row) = (slot % SLOTS_PER_ROW, slot / SLOTS_PER_ROW);
    (at(column) * self.slot.0, at(row) * self.slot.1)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BannerArms, BannerLayer, BannerPattern, DyeColor};

  use crate::texture_atlas::dye;

  /// The design `n` of many: a pattern and its colour on white cloth.
  fn design(n: usize) -> ArmsKey {
    let dyes = DyeColor::ALL.len();
    let layer = BannerLayer {
      pattern: BannerPattern::ALL[n / dyes],
      dye: DyeColor::ALL[n % dyes],
    };
    let field = BannerArms::plain(DyeColor::White);
    ArmsKey::Cloth(field.with_layer(layer))
  }

  #[test]
  fn r652_a_design_is_composed_once_and_keeps_its_slot() {
    let mut page = ArmsPage::new(ArmsLooks::default());
    let red = ArmsKey::Cloth(BannerArms::plain(DyeColor::Red));
    let first = page.origin(red);
    assert_eq!(page.take_fresh().len(), 1);
    page.begin_frame();
    assert_eq!(page.origin(red), first);
    assert!(page.take_fresh().is_empty(), "nothing is sent again");
    // The middle of the front of its cloth is red.
    let texel = page.texel(first.0 + 10, first.1 + 20);
    assert_eq!(texel, 0xFF00_0000 | dye(DyeColor::Red));
    // The same arms on a shield are another picture.
    let plate = ArmsKey::Plate(BannerArms::plain(DyeColor::Red));
    assert_ne!(page.origin(plate), first);
  }

  #[test]
  fn r652_a_full_page_gives_up_the_longest_unseen_design() {
    let mut page = ArmsPage::new(ArmsLooks::default());
    let room = SLOTS_PER_ROW * FIRST_ROWS;
    assert_eq!(room, 60);
    for n in 0..room {
      page.begin_frame();
      page.origin(design(n));
    }
    let first = page.origin(design(0));
    let second = page.origin(design(1));
    page.begin_frame();
    page.origin(design(0));
    page.take_fresh();
    // The third is the longest unseen now, and its slot goes.
    let new = page.origin(design(room));
    assert!(new != first && new != second);
    assert_eq!(page.take_fresh(), vec![2]);
    assert_eq!(page.grown(), 0, "no more room was needed");
    assert_eq!(page.origin(design(0)), first);
  }

  #[test]
  fn r652_the_page_grows_for_more_designs_than_it_has_room_for() {
    let mut page = ArmsPage::new(ArmsLooks::default());
    let size = page.size();
    let places: Vec<(u32, u32)> =
      (0..100).map(|n| page.origin(design(n))).collect();
    assert_eq!(page.grown(), 4, "40 more in rows of 12");
    assert_eq!(page.size(), (size.0, size.1 / 5 * 9));
    // All were asked for in one frame, so none lost its place.
    for (n, place) in places.iter().enumerate() {
      assert_eq!(page.origin(design(n)), *place, "design {n}");
    }
  }

  #[test]
  fn r652_the_bytes_of_a_slot_are_its_texels() {
    let mut page = ArmsPage::new(ArmsLooks::default());
    page.origin(design(0));
    let at = page.origin(ArmsKey::Cloth(BannerArms::plain(DyeColor::Red)));
    let (origin, (width, height), bytes) = page.slot_bytes(1);
    assert_eq!(origin, at);
    assert_eq!(bytes.len(), (width * height * 4) as usize);
    let middle = ((20 * width + 10) * 4) as usize;
    let [_, r, g, b] = dye(DyeColor::Red).to_be_bytes();
    assert_eq!(bytes[middle..middle + 4], [r, g, b, 0xFF]);
  }
}
