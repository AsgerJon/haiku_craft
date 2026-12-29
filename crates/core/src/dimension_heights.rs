//! DimensionHeights: height limits (Spec 1.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::SECTION_SIZE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The vertical extent of a dimension (Spec 1.1.2).
///
/// Every value is a multiple of 16. Blocks exist only from `min_y` to
/// `max_y()`; `logical_height`, counted from `min_y`, bounds portal
/// placement and similar searches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DimensionHeights {
  /// The lowest buildable layer.
  pub min_y: i32,
  /// The number of layers from `min_y` up.
  pub height: i32,
  /// The span from `min_y` in which travel searches are allowed.
  pub logical_height: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DimensionHeights {
  /// The Overworld: layers -64 to 319, logical height 384 (Spec 1.1.2).
  pub const OVERWORLD: Self = DimensionHeights {
    min_y: -64,
    height: 384,
    logical_height: 384,
  };

  /// The Nether: layers 0 to 255, logical height 128 (Spec 1.1.2).
  pub const NETHER: Self = DimensionHeights {
    min_y: 0,
    height: 256,
    logical_height: 128,
  };

  /// The End: layers 0 to 319, logical height 320 (APPROX, R640).
  ///
  /// The spec gives it 256 layers (1.1.2 [L67]; R390). The 64 on top are
  /// our own: they hold the stage of the dragon, whose crystals end in the
  /// highest layer, 128 blocks over the harbour (section 4 of
  /// docs/dragon_design.md). No layer changed its number by them. A chunk
  /// that was saved with 256 layers is grown as it is read
  /// (`Chunk::grown_to` of haiku_world).
  pub const END: Self = DimensionHeights {
    min_y: 0,
    height: 320,
    logical_height: 320,
  };

  /// The dream of the Aether: layers 0 to 255, logical height 256 (APPROX,
  /// R616). It has limits of its own since the End grew (R640).
  pub const AETHER: Self = DimensionHeights {
    min_y: 0,
    height: 256,
    logical_height: 256,
  };

  /// The highest buildable layer, `min_y + height - 1`.
  ///
  /// # Panics
  ///
  /// When the sum leaves the `i32` range.
  pub fn max_y(&self) -> i32 {
    self
      .min_y
      .checked_add(self.height - 1)
      .expect("DimensionHeights::max_y leaves i32")
  }

  /// The number of 16-block sections in a chunk, `height / 16`.
  ///
  /// # Panics
  ///
  /// When `height` is not a positive multiple of 16.
  pub fn section_count(&self) -> usize {
    assert!(
      self.height > 0 && self.height % SECTION_SIZE == 0,
      "height {} is not a positive multiple of 16",
      self.height
    );
    (self.height / SECTION_SIZE) as usize
  }

  /// The section y of the lowest layer, `min_y / 16`.
  ///
  /// # Panics
  ///
  /// When `min_y` is not a multiple of 16.
  pub fn min_section(&self) -> i32 {
    assert!(
      self.min_y % SECTION_SIZE == 0,
      "min_y {} is not a multiple of 16",
      self.min_y
    );
    self.min_y / SECTION_SIZE
  }

  /// Whether blocks can exist at layer `y` (Spec 1.1.2).
  pub fn contains_y(&self, y: i32) -> bool {
    (self.min_y..=self.max_y()).contains(&y)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The highest layer a travel search may use.
  fn logical_top(h: &DimensionHeights) -> i32 {
    h.min_y + h.logical_height - 1
  }

  #[test]
  fn spec_1_1_2_overworld_height_limits() {
    let h = DimensionHeights::OVERWORLD;
    assert_eq!(h.min_y, -64);
    assert_eq!(h.height, 384);
    assert_eq!(h.max_y(), 319);
    assert_eq!(h.logical_height, 384);
  }

  #[test]
  fn spec_1_1_2_nether_height_limits() {
    let h = DimensionHeights::NETHER;
    assert_eq!(h.min_y, 0);
    assert_eq!(h.height, 256);
    assert_eq!(h.max_y(), 255);
    assert_eq!(h.logical_height, 128);
  }

  #[test]
  fn spec_1_1_2_end_height_limits() {
    // The spec gives 256 layers; the 64 above them are R640.
    let h = DimensionHeights::END;
    assert_eq!(h.min_y, 0);
    assert_eq!(h.height, 320);
    assert_eq!(h.max_y(), 319);
    assert_eq!(h.logical_height, 320);
  }

  #[test]
  fn r640_the_dream_keeps_the_256_layers_that_the_end_had() {
    let h = DimensionHeights::AETHER;
    assert_eq!((h.min_y, h.max_y()), (0, 255));
    assert_eq!((h.logical_height, h.section_count()), (256, 16));
    assert_eq!(h.min_section(), DimensionHeights::END.min_section());
  }

  #[test]
  fn spec_1_1_2_all_heights_are_multiples_of_16() {
    let all = [
      DimensionHeights::OVERWORLD,
      DimensionHeights::NETHER,
      DimensionHeights::END,
      DimensionHeights::AETHER,
    ];
    for h in all {
      assert_eq!(h.min_y % 16, 0);
      assert_eq!(h.height % 16, 0);
      assert_eq!(h.logical_height % 16, 0);
    }
  }

  #[test]
  fn spec_1_1_2_nether_travel_layer_stops_at_127() {
    assert_eq!(logical_top(&DimensionHeights::NETHER), 127);
    assert_eq!(logical_top(&DimensionHeights::OVERWORLD), 319);
    assert_eq!(logical_top(&DimensionHeights::END), 319);
  }

  #[test]
  fn spec_1_1_2_no_blocks_below_lowest_or_above_highest_layer() {
    let h = DimensionHeights::OVERWORLD;
    assert!(!h.contains_y(-65));
    assert!(h.contains_y(-64));
    assert!(h.contains_y(319));
    assert!(!h.contains_y(320));
    let n = DimensionHeights::NETHER;
    assert!(!n.contains_y(-1));
    assert!(n.contains_y(0));
    assert!(n.contains_y(255));
    assert!(!n.contains_y(256));
  }

  #[test]
  fn spec_1_1_3_overworld_has_24_sections_from_minus_4() {
    let h = DimensionHeights::OVERWORLD;
    assert_eq!(h.section_count(), 24);
    assert_eq!(h.min_section(), -4);
  }

  #[test]
  fn spec_1_1_3_the_nether_has_16_sections_and_the_end_20() {
    assert_eq!(DimensionHeights::NETHER.section_count(), 16);
    // 16 by the spec, and four of R640 on top.
    assert_eq!(DimensionHeights::END.section_count(), 20);
    assert_eq!(DimensionHeights::NETHER.min_section(), 0);
    assert_eq!(DimensionHeights::END.min_section(), 0);
  }

  #[test]
  #[should_panic(expected = "not a positive multiple of 16")]
  fn section_count_panics_off_the_grid() {
    let h = DimensionHeights {
      min_y: 0,
      height: 100,
      logical_height: 96,
    };
    h.section_count();
  }
}
