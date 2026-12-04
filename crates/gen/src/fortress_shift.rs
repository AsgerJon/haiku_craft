//! The vertical band of a fortress and the draw of its floor (Nether
//! Fortress spec 3, point 6).
//!
//! The band constants live here, and not in `vertical.rs`, so that this
//! unit depends on no other unit.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

use crate::fortress_box::Box3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest height of the band, inclusive (Nether Fortress spec 3).
pub(crate) const FORTRESS_LOW: i32 = 48;

/// The height above the band, exclusive (Nether Fortress spec 3).
///
/// The band's last cell is 70, so its width is 23 cells, which is the
/// spec's band from 48 to 70 inclusive.
pub(crate) const FORTRESS_HIGH: i32 = 71;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The absolute height of the floor of a fortress, drawn after growth.
///
/// `overall` is the overall box before the shift. Its height is H. When H
/// is at most the band's width, the floor is drawn uniformly from the room
/// that keeps the whole box inside the band, which holds `24 - H` values
/// (Nether Fortress spec 3, point 6). When H is taller than the band, the
/// floor is `FORTRESS_LOW`.
///
/// APPROX: the uniform draw within the room is the first draft's reading,
/// still to be checked in the game (spec 3, point 6, marked (V)).
///
/// # Panics
///
/// When the overall box has no height.
pub(crate) fn shift(rng: &mut Rng, overall: Box3) -> i32 {
  let height = overall.top() - overall.bottom() + 1;
  assert!(height >= 1, "the overall box has height {height}");
  let band = FORTRESS_HIGH - FORTRESS_LOW;
  if height > band {
    return FORTRESS_LOW;
  }
  let room = u32::try_from(band + 1 - height)
    .expect("a box within the band leaves room");
  FORTRESS_LOW + rng.below(room) as i32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{shift, FORTRESS_HIGH, FORTRESS_LOW};
  use crate::fortress_box::Box3;
  use crate::fortress_growth::grow;
  use haiku_core::Rng;

  /// A box of `height` cells, from height `bottom`, in one column.
  fn column(bottom: i32, height: i32) -> Box3 {
    Box3 {
      lo: [0, bottom, 0],
      hi: [0, bottom + height - 1, 0],
    }
  }

  #[test]
  fn f5_the_band_runs_from_48_up_to_71_exclusive() {
    assert_eq!(FORTRESS_LOW, 48);
    assert_eq!(FORTRESS_HIGH, 71);
  }

  #[test]
  fn f5_a_box_of_at_most_23_cells_lies_inside_the_band() {
    for height in 1..=23 {
      for seed in 0..200 {
        let floor = shift(&mut Rng::new(seed), column(0, height));
        assert!(floor >= 48, "height {height} seed {seed}: floor {floor}");
        assert!(
          floor + height - 1 <= 70,
          "height {height} seed {seed}: floor {floor} leaves the band"
        );
      }
    }
  }

  #[test]
  fn f5_a_taller_box_sits_at_the_bottom_of_the_band() {
    for height in 24..=80 {
      for seed in 0..10 {
        let floor = shift(&mut Rng::new(seed), column(0, height));
        assert_eq!(floor, 48, "height {height} seed {seed}");
      }
    }
  }

  #[test]
  fn f5_grown_fortresses_keep_the_band_over_2000_seeds() {
    for seed in 0..2000 {
      let mut rng = Rng::new(seed);
      let pieces = grow(&mut rng);
      let overall = pieces
        .iter()
        .map(|piece| piece.bounds())
        .reduce(|a, b| a.union(&b))
        .expect("the start piece is placed");
      let height = overall.top() - overall.bottom() + 1;
      let floor = shift(&mut rng, overall);
      if height <= 23 {
        assert!(floor >= 48 && floor + height - 1 <= 70, "seed {seed}");
      } else {
        assert_eq!(floor, 48, "seed {seed}");
      }
    }
  }
}
