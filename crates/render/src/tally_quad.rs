//! TallyQuad: a face of a gate before the challenge rooms that shows a spot
//! of the painted tile (R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A face that is no part of the art, but is drawn by numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TallyQuad {
  /// Its corners in the art, in turn from the left lower corner of its spot
  /// on to the right lower one.
  pub(crate) corners: [Vec3; 4],
  /// What it shows of the painted tile, as left, top, right and bottom in
  /// texels (`tally_paint.rs`).
  pub(crate) spot: [f32; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyQuad {
  /// The texture coordinates of its corners.
  pub(crate) fn uv(&self) -> [[f32; 2]; 4] {
    let [left, top, right, bottom] =
      self.spot.map(|texels| texels / TILE_SIDE as f32);
    [[left, bottom], [right, bottom], [right, top], [left, top]]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
