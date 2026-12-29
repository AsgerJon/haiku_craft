//! TallyFace: one face of a gate before the challenge rooms, on the front or
//! the back of a part or on one of its edges (R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::tally_side::TallySide;
use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a tile in texels, as a length.
const TILE: f64 = TILE_SIDE as f64;

/// The corners of a face in turn, by whether they are at its far end and at
/// its lower one.
const ROUND: [(bool, bool); 4] =
  [(false, true), (true, true), (true, false), (false, false)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A face that shows a piece of one tile. Its places are those of the art:
/// texels from the left top corner of the opening in the middle of the wall,
/// before its part has moved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TallyFace {
  /// The way it looks.
  pub(crate) side: TallySide,
  /// Its smallest coordinates.
  pub(crate) low: [f64; 3],
  /// Its largest coordinates. They are the same along the way it looks.
  pub(crate) high: [f64; 3],
  /// Where the left top corner of its tile lies in the opening.
  pub(crate) corner: [f64; 2],
  /// The middle of the row or column of texels whose colours an edge shows,
  /// along the way it looks. A front and a back do not use it.
  pub(crate) middle: f64,
  /// The number of its dull tile among the tiles of the gates.
  pub(crate) dull: u32,
  /// The same of the tile of each `TallyLook`, where something of the face
  /// itself shines in it.
  pub(crate) shines: [Option<u32>; 3],
  /// Whether all of the face shines in that look, so that nothing of the
  /// dull picture is seen.
  pub(crate) whole: [bool; 3],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyFace {
  /// Whether it looks at `eye`, which is a place in the art.
  pub(crate) fn looks_at(&self, eye: Vec3) -> bool {
    let (axis, sign) = self.side.way();
    let eye = [eye.x, eye.y, eye.z];
    (eye[axis] - self.low[axis]) * sign > 0.0
  }

  /// What of it lies in `area`, given as left, top, right and bottom in the
  /// art, or None when nothing does. It is cut out of the face with its part
  /// of the picture.
  pub(crate) fn within(&self, area: [f64; 4]) -> Option<TallyFace> {
    let [left, top, right, bottom] = area;
    let (thin, _) = self.side.way();
    let mut out = *self;
    for (axis, from, to) in [(0, left, right), (1, top, bottom)] {
      if axis == thin {
        // An edge belongs to the texels whose colours it shows.
        if self.middle < from || self.middle > to {
          return None;
        }
        continue;
      }
      out.low[axis] = self.low[axis].max(from);
      out.high[axis] = self.high[axis].min(to);
      if out.low[axis] >= out.high[axis] {
        return None;
      }
    }
    Some(out)
  }

  /// The same face `by` texels further out.
  pub(crate) fn lifted(&self, by: f64) -> TallyFace {
    let (axis, sign) = self.side.way();
    let mut out = *self;
    out.low[axis] += sign * by;
    out.high[axis] += sign * by;
    out
  }

  /// Its four corners in turn.
  pub(crate) fn corners(&self) -> [[f64; 3]; 4] {
    let (axis, _) = self.side.way();
    // The two ways in its plane.
    let (along, down) = match axis {
      0 => (2, 1),
      1 => (0, 2),
      _ => (0, 1),
    };
    ROUND.map(|(far, lower)| {
      let mut corner = self.low;
      if far {
        corner[along] = self.high[along];
      }
      if lower {
        corner[down] = self.high[down];
      }
      corner
    })
  }

  /// The texture coordinates of the corners in its tile.
  pub(crate) fn uv(&self) -> [[f32; 2]; 4] {
    let (axis, _) = self.side.way();
    self.corners().map(|[x, y, _]| {
      let mut at = [x, y];
      if axis < 2 {
        at[axis] = self.middle;
      }
      [0, 1].map(|k| ((at[k] - self.corner[k]) / TILE) as f32)
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A face that looks to `side`, 8 texels wide and 16 high at 40, 32, with
  /// the tile that begins at 32, 32.
  fn face(side: TallySide) -> TallyFace {
    let (low, high) = match side {
      TallySide::Front => ([40.0, 32.0, 4.0], [48.0, 48.0, 4.0]),
      TallySide::Back => ([40.0, 32.0, -4.0], [48.0, 48.0, -4.0]),
      TallySide::Left => ([40.0, 32.0, -4.0], [40.0, 48.0, 4.0]),
      TallySide::Right => ([48.0, 32.0, -4.0], [48.0, 48.0, 4.0]),
      TallySide::Up => ([40.0, 32.0, -4.0], [48.0, 32.0, 4.0]),
      TallySide::Down => ([40.0, 48.0, -4.0], [48.0, 48.0, 4.0]),
    };
    let middle = match side {
      TallySide::Front | TallySide::Back => 0.0,
      TallySide::Left => 40.5,
      TallySide::Right => 47.5,
      TallySide::Up => 32.5,
      TallySide::Down => 47.5,
    };
    TallyFace {
      side,
      low,
      high,
      corner: [32.0, 32.0],
      middle,
      dull: 7,
      shines: [None, Some(8), Some(9)],
      whole: [false; 3],
    }
  }

  #[test]
  fn r696_a_face_goes_round_its_square_and_shows_its_texels() {
    let front = face(TallySide::Front);
    let low = [40.0, 48.0, 4.0];
    let high = [48.0, 32.0, 4.0];
    assert_eq!((front.corners()[0], front.corners()[2]), (low, high));
    assert_eq!(
      front.uv(),
      [[0.25, 0.5], [0.5, 0.5], [0.5, 0.0], [0.25, 0.0]]
    );
    for side in TallySide::EDGES {
      let edge = face(side);
      let (axis, _) = side.way();
      for (corner, uv) in edge.corners().into_iter().zip(edge.uv()) {
        assert_eq!(corner[axis], edge.low[axis], "{side:?}: in one plane");
        // Along the edge as the front has it, and across it one texel.
        let texel = |k: usize| f64::from(uv[k]) * 32.0 + 32.0;
        assert_eq!(texel(axis), edge.middle, "{side:?}");
        assert_eq!(texel(1 - axis), corner[1 - axis], "{side:?}");
      }
    }
  }

  #[test]
  fn r696_a_face_is_seen_from_the_side_to_which_it_looks() {
    let middle = Vec3::new(44.0, 40.0, 0.0);
    for (side, way) in [
      (TallySide::Front, Vec3::new(0.0, 0.0, 9.0)),
      (TallySide::Back, Vec3::new(0.0, 0.0, -9.0)),
      (TallySide::Left, Vec3::new(-9.0, 0.0, 0.0)),
      (TallySide::Right, Vec3::new(9.0, 0.0, 0.0)),
      (TallySide::Up, Vec3::new(0.0, -9.0, 0.0)),
      (TallySide::Down, Vec3::new(0.0, 9.0, 0.0)),
    ] {
      assert!(face(side).looks_at(middle + way), "{side:?}");
      assert!(!face(side).looks_at(middle - way), "{side:?}");
      let lifted = face(side).lifted(9.5);
      assert!(!lifted.looks_at(middle + way), "{side:?}: it is before him");
    }
  }

  #[test]
  fn r696_a_cut_takes_the_picture_along() {
    let front = face(TallySide::Front);
    let cut = front.within([44.0, 0.0, 99.0, 36.0]).expect("a corner");
    assert_eq!((cut.low, cut.high), ([44.0, 32.0, 4.0], [48.0, 36.0, 4.0]));
    assert_eq!(cut.uv()[0], [0.375, 0.125]);
    assert_eq!(front.within([0.0, 0.0, 99.0, 99.0]), Some(front));
    assert_eq!(front.within([48.0, 0.0, 99.0, 99.0]), None);
    // An edge lies in an area with the texels that it ends.
    let left = face(TallySide::Left);
    assert_eq!(left.within([41.0, 0.0, 99.0, 99.0]), None);
    let part = left.within([40.0, 40.0, 99.0, 99.0]).expect("half of it");
    assert_eq!((part.low[1], part.high[1]), (40.0, 48.0));
    assert_eq!((part.low[2], part.high[2]), (-4.0, 4.0), "as thick");
    let up = face(TallySide::Up);
    assert_eq!(up.within([0.0, 33.0, 99.0, 99.0]), None);
    let part = up.within([42.0, 0.0, 44.0, 99.0]).expect("a piece");
    assert_eq!((part.low[0], part.high[0]), (42.0, 44.0));
  }
}
