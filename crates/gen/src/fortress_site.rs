//! FortressSite: where one Nether fortress stands, as boxes in the world
//! (Nether Fortress spec 9.1, R526).
//!
//! The boxes are the ones the layout recorded: the box of every piece and
//! the overall box that holds them all. They come from the plan seed of
//! the start, so every chunk derives the same site (spec 7.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos};

use crate::planned_layout::PlannedLayout;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One fortress in the world: its candidate chunk, its overall box and
/// the box of each piece, all inclusive and in world coordinates, as
/// `[x0, y0, z0, x1, y1, z1]`.
///
/// Supports are outside every box, so no box test passes on a support
/// (spec 9.2, consequences).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FortressSite {
  /// The candidate chunk the fortress grew from, which names it.
  candidate: ChunkPos,
  /// The inclusive box that holds every piece box.
  overall: [i32; 6],
  /// The inclusive box of each piece.
  pieces: Vec<[i32; 6]>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FortressSite {
  /// The site of `layout` placed at `origin`, grown from `candidate`.
  ///
  /// The layout-local boxes move by `origin`, whose height is the floor of
  /// the layout (`write_layout` asserts it).
  ///
  /// # Panics
  ///
  /// When the height of `origin` is not the floor of `layout`.
  pub(crate) fn from_layout(
    candidate: ChunkPos,
    origin: BlockPos,
    layout: &PlannedLayout,
  ) -> FortressSite {
    assert_eq!(
      layout.floor(),
      origin.y,
      "a fortress site stands at the floor of its layout"
    );
    let moved = |b: [i32; 6]| {
      [
        origin.x + b[0],
        origin.y + b[1],
        origin.z + b[2],
        origin.x + b[3],
        origin.y + b[4],
        origin.z + b[5],
      ]
    };
    let pieces = layout.boxes().iter().map(|b| moved(*b)).collect();
    FortressSite::from_boxes(candidate, moved(layout.overall()), pieces)
  }

  /// A site of the given world boxes.
  ///
  /// # Panics
  ///
  /// When a box is inverted, or when a piece box is not inside the overall
  /// box.
  pub(crate) fn from_boxes(
    candidate: ChunkPos,
    overall: [i32; 6],
    pieces: Vec<[i32; 6]>,
  ) -> FortressSite {
    assert!(!inverted(overall), "the overall box {overall:?} is inverted");
    for piece in &pieces {
      assert!(!inverted(*piece), "the piece box {piece:?} is inverted");
      let inside = (0..3).all(|a| {
        overall[a] <= piece[a] && piece[a + 3] <= overall[a + 3]
      });
      assert!(inside, "the piece box {piece:?} leaves {overall:?}");
    }
    FortressSite {
      candidate,
      overall,
      pieces,
    }
  }

  /// The candidate chunk the fortress grew from.
  pub fn candidate(&self) -> ChunkPos {
    self.candidate
  }

  /// The inclusive overall box, as `[x0, y0, z0, x1, y1, z1]`.
  pub fn overall(&self) -> [i32; 6] {
    self.overall
  }

  /// The inclusive box of each piece.
  pub fn pieces(&self) -> &[[i32; 6]] {
    &self.pieces
  }

  /// Whether the box of one single piece holds the cell `at` (spec 9.1,
  /// test 1). The material underfoot does not matter.
  pub fn in_piece(&self, at: BlockPos) -> bool {
    self.pieces.iter().any(|b| holds(*b, at))
  }

  /// Whether the overall box holds the cell `at`.
  pub fn in_overall(&self, at: BlockPos) -> bool {
    holds(self.overall, at)
  }

  /// The place test of spec 9.1: whether the fortress list applies at
  /// `at`.
  ///
  /// Test 1: `at` lies inside the box of one piece. Test 2: `at` lies
  /// inside the overall box and the cell directly below it is nether
  /// bricks, which the caller reports as `below_is_bricks`. Either one
  /// passes.
  pub fn is_place(&self, at: BlockPos, below_is_bricks: bool) -> bool {
    self.in_piece(at) || (below_is_bricks && self.in_overall(at))
  }
}

/// Whether the inclusive box `b` is inverted on some axis.
fn inverted(b: [i32; 6]) -> bool {
  (0..3).any(|a| b[a] > b[a + 3])
}

/// Whether the inclusive box `b` holds the cell `at`.
fn holds(b: [i32; 6], at: BlockPos) -> bool {
  let p = [at.x, at.y, at.z];
  (0..3).all(|a| b[a] <= p[a] && p[a] <= b[a + 3])
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::FortressSite;
  use haiku_core::{BlockPos, ChunkPos};

  /// Two piece boxes inside an overall box that also holds a gap.
  fn site() -> FortressSite {
    FortressSite::from_boxes(
      ChunkPos::new(3, 4),
      [0, 60, 0, 40, 80, 20],
      vec![[0, 60, 0, 10, 70, 10], [30, 60, 10, 40, 80, 20]],
    )
  }

  #[test]
  fn r526_a_cell_in_a_piece_box_is_a_place_on_any_floor() {
    let site = site();
    let inside = BlockPos::new(5, 65, 5);
    assert!(site.in_piece(inside));
    assert!(site.is_place(inside, false));
    assert!(site.is_place(inside, true));
  }

  #[test]
  fn r526_the_piece_box_is_inclusive_on_every_face() {
    let site = site();
    for corner in [BlockPos::new(0, 60, 0), BlockPos::new(10, 70, 10)] {
      assert!(site.is_place(corner, false), "{corner:?}");
    }
    for past in [
      BlockPos::new(-1, 65, 5),
      BlockPos::new(5, 71, 5),
      BlockPos::new(5, 59, 5),
      BlockPos::new(11, 65, 5),
    ] {
      assert!(!site.in_piece(past), "{past:?}");
    }
  }

  #[test]
  fn r526_bricks_inside_the_overall_box_but_outside_the_pieces_pass() {
    let site = site();
    // Between the two pieces: inside the overall box, in no piece box.
    let gap = BlockPos::new(20, 62, 5);
    assert!(site.in_overall(gap));
    assert!(!site.in_piece(gap));
    assert!(site.is_place(gap, true));
  }

  #[test]
  fn r526_netherrack_inside_the_overall_box_but_outside_pieces_fails() {
    let site = site();
    let gap = BlockPos::new(20, 62, 5);
    assert!(!site.is_place(gap, false));
  }

  #[test]
  fn r526_bricks_outside_the_overall_box_fail() {
    let site = site();
    for outside in [
      BlockPos::new(41, 62, 5),
      BlockPos::new(20, 81, 5),
      BlockPos::new(20, 62, 21),
      BlockPos::new(20, 59, 5),
    ] {
      assert!(!site.in_overall(outside), "{outside:?}");
      assert!(!site.is_place(outside, true), "{outside:?}");
    }
  }

  #[test]
  #[should_panic(expected = "leaves")]
  fn r526_a_piece_outside_the_overall_box_is_refused() {
    FortressSite::from_boxes(
      ChunkPos::new(0, 0),
      [0, 0, 0, 10, 10, 10],
      vec![[5, 5, 5, 11, 6, 6]],
    );
  }

  #[test]
  #[should_panic(expected = "inverted")]
  fn r526_an_inverted_box_is_refused() {
    let at = ChunkPos::new(0, 0);
    FortressSite::from_boxes(at, [5, 0, 0, 4, 1, 1], vec![]);
  }
}
