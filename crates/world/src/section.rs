//! Section: 16 by 16 by 16 cells of states and light (Spec 1.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::nibble_array::MAX_LIGHT;
use crate::random_ticks::ticks_randomly;
use crate::LightLayer;
use haiku_content::{BlockStateId, Content};
use haiku_core::SECTION_VOLUME;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One section of a chunk (architecture 4.3).
///
/// States are absent while every cell is air, so empty sky costs
/// nothing. Counts of non-air and randomly ticking states let random
/// ticks skip sections without tickers (Spec 1.1.3 (L76)). The cell
/// index is `(y << 8) | (z << 4) | x`. The revision rises whenever the
/// world changes a block or light in or beside the section, so the
/// renderer remeshes by comparing numbers; writes through `set` and
/// the light layers leave it to the caller.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
  states: Option<Box<[BlockStateId; SECTION_VOLUME]>>,
  non_air: u16,
  tickers: u16,
  block_light: LightLayer,
  sky_light: LightLayer,
  revision: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Section {
  /// An all-air section with block light 0 and sky light `sky`.
  ///
  /// # Panics
  ///
  /// When `sky` is above 15.
  pub fn empty(sky: u8) -> Section {
    assert!(sky <= MAX_LIGHT, "sky light {sky} is above {MAX_LIGHT}");
    Section {
      states: None,
      non_air: 0,
      tickers: 0,
      block_light: LightLayer::Uniform(0),
      sky_light: LightLayer::Uniform(sky),
      revision: 0,
    }
  }

  /// A section built from decoded parts; counts are recomputed.
  pub(crate) fn from_parts(
    states: Box<[BlockStateId; SECTION_VOLUME]>,
    block_light: LightLayer,
    sky_light: LightLayer,
    c: &Content,
  ) -> Section {
    let mut s = Section {
      states: None,
      non_air: 0,
      tickers: 0,
      block_light,
      sky_light,
      revision: 0,
    };
    for (i, &state) in states.iter().enumerate() {
      if state != BlockStateId::AIR {
        s.set(i, state, c);
      }
    }
    s
  }

  /// Whether every cell is air.
  pub fn is_empty(&self) -> bool {
    self.non_air == 0
  }

  /// The state of cell `i`.
  ///
  /// # Panics
  ///
  /// When `i` is 4,096 or more.
  pub fn get(&self, i: usize) -> BlockStateId {
    assert!(i < SECTION_VOLUME, "cell {i} is past 4095");
    match &self.states {
      Some(states) => states[i],
      None => BlockStateId::AIR,
    }
  }

  /// Sets cell `i` to `s` and returns the old state.
  ///
  /// # Panics
  ///
  /// When `i` is 4,096 or more, or `s` is not a registered state.
  pub fn set(
    &mut self,
    i: usize,
    s: BlockStateId,
    c: &Content,
  ) -> BlockStateId {
    let old = self.get(i);
    if old == s {
      return old;
    }
    let ticks_new = ticks_randomly(c, s);
    let ticks_old = ticks_randomly(c, old);
    let states = self
      .states
      .get_or_insert_with(|| Box::new([BlockStateId::AIR; SECTION_VOLUME]));
    states[i] = s;
    if old == BlockStateId::AIR {
      self.non_air += 1;
    }
    if s == BlockStateId::AIR {
      self.non_air -= 1;
    }
    if ticks_old {
      self.tickers -= 1;
    }
    if ticks_new {
      self.tickers += 1;
    }
    if self.non_air == 0 {
      self.states = None;
    }
    old
  }

  /// The number of cells whose state receives random ticks.
  pub fn random_tickers(&self) -> u16 {
    self.tickers
  }

  /// Every cell's state, or `None` when all are air.
  pub fn states(&self) -> Option<&[BlockStateId; SECTION_VOLUME]> {
    self.states.as_deref()
  }

  /// The block light layer.
  pub fn block_light(&self) -> &LightLayer {
    &self.block_light
  }

  /// The block light layer, writable.
  pub fn block_light_mut(&mut self) -> &mut LightLayer {
    &mut self.block_light
  }

  /// The sky light layer.
  pub fn sky_light(&self) -> &LightLayer {
    &self.sky_light
  }

  /// The sky light layer, writable.
  pub fn sky_light_mut(&mut self) -> &mut LightLayer {
    &mut self.sky_light
  }

  /// The change counter the renderer compares.
  pub fn revision(&self) -> u32 {
    self.revision
  }

  /// Raises the change counter (wrapping).
  pub fn bump_revision(&mut self) {
    self.revision = self.revision.wrapping_add(1);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, CropKind};

  #[test]
  fn empty_section_is_all_air_without_storage() {
    let s = Section::empty(15);
    assert!(s.is_empty());
    assert_eq!(s.states(), None);
    assert_eq!(s.get(4095), BlockStateId::AIR);
    assert_eq!(s.sky_light().get(0), 15);
    assert_eq!(s.block_light().get(0), 0);
  }

  #[test]
  fn set_counts_blocks_and_drops_storage_when_air_again() {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Dirt);
    let mut s = Section::empty(0);
    assert_eq!(s.set(5, stone, c), BlockStateId::AIR);
    assert!(!s.is_empty());
    assert_eq!(s.get(5), stone);
    assert_eq!(s.set(5, BlockStateId::AIR, c), stone);
    assert!(s.is_empty());
    assert_eq!(s.states(), None);
  }

  #[test]
  fn spec_1_1_3_random_tickers_are_counted() {
    let c = Content::get();
    let wheat = c.blocks.default_state(BlockKind::Crop(CropKind::Wheat));
    let dirt = c.blocks.default_state(BlockKind::Dirt);
    let mut s = Section::empty(0);
    s.set(1, wheat, c);
    s.set(2, wheat, c);
    s.set(3, dirt, c);
    assert_eq!(s.random_tickers(), 2);
    s.set(1, dirt, c);
    assert_eq!(s.random_tickers(), 1);
  }

  #[test]
  fn from_parts_recounts() {
    let c = Content::get();
    let wheat = c.blocks.default_state(BlockKind::Crop(CropKind::Wheat));
    let mut states = Box::new([BlockStateId::AIR; SECTION_VOLUME]);
    states[7] = wheat;
    let s = Section::from_parts(
      states,
      LightLayer::Uniform(0),
      LightLayer::Uniform(15),
      c,
    );
    assert_eq!(s.random_tickers(), 1);
    assert!(!s.is_empty());
  }

  #[test]
  fn revision_bumps() {
    let mut s = Section::empty(0);
    s.bump_revision();
    assert_eq!(s.revision(), 1);
  }
}
