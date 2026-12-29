//! Harbour: where in the End the harbour of the great End ships lies
//! (docs/end_ship_design.md, 7.3 and 7.4; R600).
//!
//! Every ship of a world sails to the one harbour, and its place is a pure
//! function of the seed. Only the site is here: its island, its quays and
//! the house are R604.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{BlockPos, Direction, Rng};

use crate::cell_box::CellBox;
use crate::end_ground::islands_within;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the draws of the harbour's place, the ASCII bytes of "HARBOR"
/// (R600).
const HARBOUR_SALT: u64 = 0x4841_5242_4F52;

/// The number of places that are drawn before the search gives up (APPROX,
/// R600). One place in thirty will do, so the last draw is reached in fewer
/// than one of ten million worlds.
const DRAWS: i32 = 512;

/// The least and the greatest distance of the harbour from the origin, in
/// blocks (APPROX, R600): far enough that a first voyage lasts two to four
/// minutes.
const DISTANCE: (f64, f64) = (3_600.0, 4_400.0);

/// The blocks on each side of the middle in which no island may lie
/// (APPROX, R600).
const CLEARING: i32 = 176;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The site of the harbour of one world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Harbour {
  /// The middle column of its island, at the top layer.
  centre: BlockPos,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Harbour {
  /// The top layer of the island of the harbour (APPROX, R600).
  pub const TOP: i32 = 72;

  /// The blocks from the middle of the island to its edge: it is 129 by
  /// 129 (APPROX, R600).
  pub const HALF: i32 = 64;

  /// The harbour of the world with `seed`: the first of the drawn places
  /// that has no island within `CLEARING` blocks to each side.
  ///
  /// # Panics
  ///
  /// When all `DRAWS` places lie near an island (see there).
  pub(crate) fn of(seed: i64) -> Harbour {
    (0..DRAWS)
      .map(|k| drawn(seed, k))
      .find(|harbour| {
        let BlockPos { x, z, .. } = harbour.centre;
        let area = CellBox::new(
          [x - CLEARING, 0, z - CLEARING],
          [x + CLEARING, 0, z + CLEARING],
        );
        islands_within(seed, &area, 0).is_empty()
      })
      .expect("one of 512 places in the End is free of islands")
  }

  /// The middle column of the island, at its top layer.
  pub fn centre(&self) -> BlockPos {
    self.centre
  }

  /// The mooring cell of a ship that comes in with this heading: on the
  /// edge of the island to her starboard, one above its top.
  ///
  /// # Panics
  ///
  /// When `heading` points up or down.
  pub fn quay(&self, heading: Direction) -> BlockPos {
    let (dx, _, dz) = heading.rotate_cw().offset();
    self.centre.add(dx * Harbour::HALF, 1, dz * Harbour::HALF)
  }
}

/// The place of draw `k`: an angle, and a distance from the origin.
fn drawn(seed: i64, k: i32) -> Harbour {
  let at = BlockPos::new(k, 0, 0);
  let mut rng = Rng::for_block(seed, HARBOUR_SALT, at);
  let angle = rng.next_f64() * TAU;
  let (near, far) = DISTANCE;
  let away = near + rng.next_f64() * (far - near);
  Harbour {
    centre: BlockPos::new(
      (away * angle.cos()).round() as i32,
      Harbour::TOP,
      (away * angle.sin()).round() as i32,
    ),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r600_the_harbour_is_a_pure_function_of_the_seed() {
    assert_eq!(Harbour::of(7), Harbour::of(7));
    assert_ne!(Harbour::of(7), Harbour::of(8));
  }

  #[test]
  fn r600_the_harbour_of_200_seeds_lies_far_out_and_free_of_islands() {
    for seed in 0..200 {
      let centre = Harbour::of(seed).centre();
      assert_eq!(centre.y, 72, "the top layer");
      let (x, z) = (f64::from(centre.x), f64::from(centre.z));
      let away = x.hypot(z);
      assert!((3_599.0..=4_401.0).contains(&away), "seed {seed}: {away}");
      let area = CellBox::new(
        [centre.x - 176, 0, centre.z - 176],
        [centre.x + 176, 0, centre.z + 176],
      );
      let near = islands_within(seed, &area, 0);
      assert!(near.is_empty(), "seed {seed}: {near:?}");
    }
  }

  #[test]
  fn r600_a_ship_moors_to_the_side_of_the_island_that_is_starboard() {
    let harbour = Harbour {
      centre: BlockPos::new(1000, 72, -500),
    };
    let quay = |heading: Direction| harbour.quay(heading);
    assert_eq!(quay(Direction::East), BlockPos::new(1000, 73, -436));
    assert_eq!(quay(Direction::South), BlockPos::new(936, 73, -500));
    assert_eq!(quay(Direction::West), BlockPos::new(1000, 73, -564));
    assert_eq!(quay(Direction::North), BlockPos::new(1064, 73, -500));
  }
}
