//! Light streams: a thin bright box from one point to another, and a
//! bright cube, in the colours they are given (R537).
//!
//! The ritual of the pedestals draws a line of light from each eye to the
//! keystone and a flash at the keystone with these. They are plain boxes
//! of the flat batch, which takes a colour as final and has no light map,
//! so they shine at night too. There is no particle system and no
//! blending: a stream is 12 triangles.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};

use crate::flat_batch::FlatBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The shortest stream that is drawn, in blocks. A shorter one has no
/// direction to put a box along (R537).
pub(crate) const MIN_STREAM: f64 = 1e-3;

/// The triangles of one box (R537).
pub(crate) const BOX_TRIANGLES: u32 = 12;

/// The corners of each of the six faces of a stream box, in order around
/// the face: the two ends, then the four sides. Corners 0 to 3 lie at the
/// start of the stream and 4 to 7 at its end (R537).
const FACES: [[usize; 4]; 6] = [
  [0, 1, 2, 3],
  [4, 5, 6, 7],
  [0, 1, 5, 4],
  [1, 2, 6, 5],
  [2, 3, 7, 6],
  [3, 0, 4, 7],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records a box of half width `half` that runs from `from` to `to`,
/// filled in `colour` on every face. Returns the number of triangles
/// recorded, 12, or 0 for a stream shorter than `MIN_STREAM`.
pub(crate) fn push_stream(
  batch: &mut FlatBatch,
  from: Vec3,
  to: Vec3,
  half: f64,
  colour: Rgb,
) -> u32 {
  let Some(corners) = stream_corners(from, to, half) else {
    return 0;
  };
  for face in FACES {
    let [a, b, c, d] = face.map(|i| corners[i]);
    batch.push_triangle([a, b, c], colour);
    batch.push_triangle([a, c, d], colour);
  }
  BOX_TRIANGLES
}

/// Records a cube of side `side` centred on `centre`, filled in `colour`
/// on every face. Returns the number of triangles recorded (R537).
pub(crate) fn push_glow_cube(
  batch: &mut FlatBatch,
  centre: Vec3,
  side: f64,
  colour: Rgb,
) -> u32 {
  let half = 0.5 * side;
  let up = Vec3::new(0.0, half, 0.0);
  push_stream(batch, centre - up, centre + up, half, colour)
}

/// The eight corners of the stream box, or None for a stream shorter
/// than `MIN_STREAM`. The box has the cross section `2 * half` square
/// about the line, turned any way that is square to the line.
pub(crate) fn stream_corners(
  from: Vec3,
  to: Vec3,
  half: f64,
) -> Option<[Vec3; 8]> {
  let along = to - from;
  let length = along.length();
  if length < MIN_STREAM {
    return None;
  }
  let d = along * (1.0 / length);
  // Any axis that is not nearly along the stream gives the first side.
  let helper = if d.y.abs() < 0.9 {
    Vec3::new(0.0, 1.0, 0.0)
  } else {
    Vec3::new(1.0, 0.0, 0.0)
  };
  let u = d.cross(helper).normalized() * half;
  let v = d.cross(u).normalized() * half;
  let ring = [u + v, v - u, -u - v, u - v];
  let mut corners = [Vec3::ZERO; 8];
  for (i, offset) in ring.into_iter().enumerate() {
    corners[i] = from + offset;
    corners[i + 4] = to + offset;
  }
  Some(corners)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

  #[test]
  fn r537_a_stream_is_one_box_of_twelve_triangles() {
    let mut batch = FlatBatch::new();
    let from = Vec3::new(1.0, 2.0, 3.0);
    let to = Vec3::new(4.0, 6.0, 3.5);
    assert_eq!(push_stream(&mut batch, from, to, 0.03, WHITE), 12);
    assert_eq!(batch.triangles().len(), 12);
    assert!(batch.triangles().iter().all(|t| t.colour == WHITE));
  }

  #[test]
  fn r537_a_stream_runs_from_its_start_to_its_end() {
    let from = Vec3::new(-2.0, 70.5, 9.0);
    let to = Vec3::new(1.0, 71.5, 4.0);
    let corners = stream_corners(from, to, 0.04).expect("long enough");
    let d = (to - from).normalized();
    let length = (to - from).length();
    for (i, c) in corners.iter().enumerate() {
      let along = (*c - from).dot(d);
      let want = if i < 4 { 0.0 } else { length };
      assert!((along - want).abs() < 1e-9, "corner {i} at {along}");
      // The corner is as far from the line as a corner of the section.
      let off = (*c - from - d * along).length();
      assert!((off - 0.04 * 2.0_f64.sqrt()).abs() < 1e-9, "corner {i}");
    }
  }

  #[test]
  fn r537_a_stream_straight_up_or_along_x_has_a_box_too() {
    for to in [Vec3::new(0.0, 5.0, 0.0), Vec3::new(5.0, 0.0, 0.0)] {
      let corners =
        stream_corners(Vec3::ZERO, to, 0.1).expect("long enough");
      for c in corners {
        assert!(c.x.is_finite() && c.y.is_finite() && c.z.is_finite());
      }
      let a = (corners[1] - corners[0]).length();
      assert!((a - 0.2).abs() < 1e-9, "{a}");
    }
  }

  #[test]
  fn r537_a_stream_shorter_than_the_minimum_is_not_drawn() {
    let mut batch = FlatBatch::new();
    let at = Vec3::new(1.0, 1.0, 1.0);
    let near = at + Vec3::new(MIN_STREAM / 2.0, 0.0, 0.0);
    assert_eq!(push_stream(&mut batch, at, near, 0.05, WHITE), 0);
    assert!(batch.triangles().is_empty());
  }

  #[test]
  fn r537_a_glow_cube_spans_its_side_about_its_centre() {
    let mut batch = FlatBatch::new();
    let centre = Vec3::new(10.5, 71.0, -3.5);
    assert_eq!(push_glow_cube(&mut batch, centre, 0.6, WHITE), 12);
    for tri in batch.triangles() {
      for p in tri.corners {
        let d = p - centre;
        assert!(d.x.abs() <= 0.3 + 1e-9, "{p:?}");
        assert!(d.y.abs() <= 0.3 + 1e-9, "{p:?}");
        assert!(d.z.abs() <= 0.3 + 1e-9, "{p:?}");
      }
    }
  }
}
