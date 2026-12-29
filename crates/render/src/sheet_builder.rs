//! SheetBuilder: packs tile pictures into the texture sheet, one slot for
//! all the tiles that show the same picture (R556).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use crate::texture_atlas::{TILES_PER_ROW, TILE_SIDE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The tiles of a texture sheet while it is put together.
///
/// Most blocks show one picture on many faces, and at 32 by 32 texels a
/// sheet with one slot per tile would be too tall for a GPU, so tiles with
/// equal texels share a slot. The tiles of a moving strip have a slot of
/// their own, which no other tile shares, as the slot is painted over
/// when the strip changes its frame (R564).
#[derive(Debug, Default)]
pub(crate) struct SheetBuilder {
  /// The slot of each picture seen so far.
  slot_of: HashMap<Vec<u32>, usize>,
  /// The pictures, by slot.
  pictures: Vec<Vec<u32>>,
  /// The slot of each tile, by tile index.
  slots: Vec<usize>,
  /// The slot of each moving strip that has a tile, by the number the
  /// caller gives the strip (R564).
  moving: HashMap<usize, usize>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SheetBuilder {
  /// Adds the next tile, which shows `texels`.
  ///
  /// # Panics
  ///
  /// When `texels` is not the texels of one tile.
  pub(crate) fn push(&mut self, texels: Vec<u32>) {
    assert_eq!(
      texels.len(),
      (TILE_SIDE * TILE_SIDE) as usize,
      "a tile has its own number of texels"
    );
    let next = self.pictures.len();
    let slot = *self.slot_of.entry(texels.clone()).or_insert(next);
    if slot == next {
      self.pictures.push(texels);
    }
    self.slots.push(slot);
  }

  /// Adds the next tile, which shows `texels` until the moving strip
  /// `strip` changes its frame (R564). All the tiles of one strip share a
  /// slot, and no other tile takes it, whatever its texels are: a still
  /// tile that looks like the first frame of the strip keeps its own.
  ///
  /// # Panics
  ///
  /// When `texels` is not the texels of one tile.
  pub(crate) fn push_moving(&mut self, strip: usize, texels: Vec<u32>) {
    assert_eq!(
      texels.len(),
      (TILE_SIDE * TILE_SIDE) as usize,
      "a tile has its own number of texels"
    );
    let next = self.pictures.len();
    let slot = *self.moving.entry(strip).or_insert(next);
    if slot == next {
      self.pictures.push(texels);
    }
    self.slots.push(slot);
  }

  /// Adds the next tile, which shows `texels`: a tile of the moving strip
  /// `strip` (`push_moving`), or a still one without a strip (`push`)
  /// (R564).
  ///
  /// # Panics
  ///
  /// When `texels` is not the texels of one tile.
  pub(crate) fn push_on(&mut self, strip: Option<usize>, texels: Vec<u32>) {
    match strip {
      Some(strip) => self.push_moving(strip, texels),
      None => self.push(texels),
    }
  }

  /// The slot that shows `texels`, or None when no tile does. The slots
  /// of moving strips are not among them.
  pub(crate) fn slot_showing(&self, texels: &[u32]) -> Option<usize> {
    self.slot_of.get(texels).copied()
  }

  /// The slot of the moving strip `strip`, or None when no tile shows it
  /// (R564).
  pub(crate) fn slot_moving(&self, strip: usize) -> Option<usize> {
    self.moving.get(&strip).copied()
  }

  /// The picture that tile `tile` shows, by its index (R615).
  ///
  /// # Panics
  ///
  /// When no such tile was added.
  pub(crate) fn picture(&self, tile: usize) -> &[u32] {
    &self.pictures[self.slots[tile]]
  }

  /// The number of tiles added so far.
  pub(crate) fn len(&self) -> usize {
    self.slots.len()
  }

  /// Whether each tile has a texel whose alpha `counts`, by tile index.
  pub(crate) fn tiles_with(
    &self,
    counts: impl Fn(u32) -> bool,
  ) -> Vec<bool> {
    let pictures: Vec<bool> = self
      .pictures
      .iter()
      .map(|picture| picture.iter().any(|texel| counts(texel >> 24)))
      .collect();
    self.slots.iter().map(|slot| pictures[*slot]).collect()
  }

  /// The finished sheet: its width and height in texels, its texels row
  /// by row, and the slot of each tile.
  pub(crate) fn finish(self) -> (u32, u32, Vec<u32>, Vec<usize>) {
    let width = TILES_PER_ROW as u32 * TILE_SIDE;
    let rows = self.pictures.len().div_ceil(TILES_PER_ROW).max(1);
    let height = rows as u32 * TILE_SIDE;
    let mut pixels = vec![0_u32; (width * height) as usize];
    for (slot, picture) in self.pictures.iter().enumerate() {
      put_slot(&mut pixels, width, slot, picture);
    }
    (width, height, pixels, self.slots)
  }
}

/// The top-left texel of slot `slot` of a sheet.
pub(crate) fn slot_origin(slot: usize) -> (u32, u32) {
  let column = (slot % TILES_PER_ROW) as u32;
  let row = (slot / TILES_PER_ROW) as u32;
  (column * TILE_SIDE, row * TILE_SIDE)
}

/// Writes `picture` into slot `slot` of a sheet `width` texels wide.
pub(crate) fn put_slot(
  pixels: &mut [u32],
  width: u32,
  slot: usize,
  picture: &[u32],
) {
  let (ox, oy) = slot_origin(slot);
  let side = TILE_SIDE as usize;
  for (y, row) in picture.chunks_exact(side).enumerate() {
    let at = (oy as usize + y) * width as usize + ox as usize;
    pixels[at..at + side].copy_from_slice(row);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn plain(colour: u32) -> Vec<u32> {
    vec![colour; (TILE_SIDE * TILE_SIDE) as usize]
  }

  #[test]
  fn r556_equal_pictures_share_one_slot() {
    let mut sheet = SheetBuilder::default();
    for colour in [1, 2, 1, 1, 3] {
      sheet.push(plain(colour));
    }
    assert_eq!(sheet.len(), 5);
    assert_eq!(sheet.slot_showing(&plain(2)), Some(1));
    assert_eq!(sheet.slot_showing(&plain(9)), None);
    assert_eq!(sheet.picture(3), plain(1), "the fourth tile");
    let (width, height, pixels, slots) = sheet.finish();
    assert_eq!(slots, vec![0, 1, 0, 0, 2]);
    assert_eq!(height, TILE_SIDE, "three pictures fit in one row");
    let (x, y) = slot_origin(2);
    assert_eq!(pixels[(y * width + x) as usize], 3);
  }

  #[test]
  fn r564_a_moving_strip_has_a_slot_no_still_tile_shares() {
    let mut sheet = SheetBuilder::default();
    // A still tile, two tiles of strip 7 that start with the same
    // picture, a tile of strip 8 that does too, and the still one again.
    sheet.push(plain(1));
    sheet.push_moving(7, plain(1));
    sheet.push_moving(7, plain(1));
    sheet.push_moving(8, plain(1));
    sheet.push(plain(1));
    assert_eq!(sheet.len(), 5);
    assert_eq!(sheet.slot_showing(&plain(1)), Some(0));
    assert_eq!(sheet.slot_moving(7), Some(1));
    assert_eq!(sheet.slot_moving(8), Some(2));
    assert_eq!(sheet.slot_moving(9), None);
    let (_, _, _, slots) = sheet.finish();
    assert_eq!(slots, vec![0, 1, 1, 2, 0]);
  }
}
