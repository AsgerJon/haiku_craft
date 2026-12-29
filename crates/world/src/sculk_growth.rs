//! SculkGrowth: the experience of the dead on its way into the ground
//! (R679).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Sculk that grows from the spot where something died (the second playtest
/// report of 28 December 2026, issue 5; R679). `sculk.rs` moves it on.
///
/// It is not saved. It is over within seconds, and a world that is left
/// lets it end first (`World::settle_sculk`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SculkGrowth {
  /// The block it began at. It goes only so far from here.
  pub(crate) heart: BlockPos,
  /// The block it has come to.
  pub(crate) at: BlockPos,
  /// The experience that is left, one point for each new block.
  pub(crate) points: u32,
  /// The blocks of sculk that it has passed over since its last new one.
  pub(crate) walked: u32,
  /// How many times in a row it found its land gone.
  pub(crate) waited: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SculkGrowth {
  /// A growth of `points` that begins at the block `heart`.
  pub(crate) fn new(heart: BlockPos, points: u32) -> SculkGrowth {
    SculkGrowth {
      heart,
      at: heart,
      points,
      walked: 0,
      waited: 0,
    }
  }

  /// Gives it the experience of one more that died where it grows.
  ///
  /// # Panics
  ///
  /// When the sum passes `u32::MAX`.
  pub(crate) fn feed(&mut self, points: u32) {
    let sum = self.points.checked_add(points);
    self.points = sum.expect("the experience of a growth fits a u32");
    self.walked = 0;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r679_a_growth_that_is_fed_has_the_sum_and_new_breath() {
    let heart = BlockPos::new(3, 63, -4);
    let mut growth = SculkGrowth::new(heart, 5);
    assert_eq!((growth.heart, growth.at), (heart, heart));
    growth.walked = 9;
    growth.feed(12);
    assert_eq!((growth.points, growth.walked), (17, 0));
  }
}
