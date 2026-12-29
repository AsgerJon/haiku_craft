//! SculkLife: what the world knows of its sculk beside the blocks (R679).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::catalyst_index::CatalystIndex;
use crate::sculk_bloom::SculkBloom;
use crate::sculk_growth::SculkGrowth;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The catalysts, what grows from them now, and where nothing may grow
/// (R679). None of it is saved.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct SculkLife {
  /// Where the catalysts of the loaded chunks stand.
  pub(crate) catalysts: CatalystIndex,
  /// The sculk that grows, the oldest first.
  pub(crate) growths: Vec<SculkGrowth>,
  /// The blooms whose souls are to be seen, the oldest first.
  pub(crate) blooms: Vec<SculkBloom>,
  /// The cells in which a sensor or a shrieker is due to come up since the
  /// last tick. The session puts them there after that.
  pub(crate) due: Vec<BlockPos>,
  /// The boxes in which no sculk grows, each by its low and its high
  /// corner, both inclusive (`World::bar_sculk`).
  pub(crate) barred: Vec<(BlockPos, BlockPos)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SculkLife {
  /// Whether `at` lies in a box in which no sculk grows.
  pub(crate) fn bars(&self, at: BlockPos) -> bool {
    self.barred.iter().any(|(lo, hi)| {
      (lo.x..=hi.x).contains(&at.x)
        && (lo.y..=hi.y).contains(&at.y)
        && (lo.z..=hi.z).contains(&at.z)
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r679_a_barred_box_holds_both_of_its_corners_and_no_more() {
    let (lo, hi) = (BlockPos::new(-2, 0, 5), BlockPos::new(1, 3, 5));
    let life = SculkLife {
      barred: vec![(lo, hi)],
      ..SculkLife::default()
    };
    assert!(life.bars(lo) && life.bars(hi));
    for at in [lo.add(-1, 0, 0), hi.add(0, 1, 0), hi.add(0, 0, 1)] {
      assert!(!life.bars(at), "{at:?}");
    }
    assert!(!SculkLife::default().bars(lo));
  }
}
