//! Lod: the level of detail of a section mesh, chosen by the distance of
//! the section from the eye (R365, user ruling R360 item 5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of the render distance beyond which a section draws at LOD 1
/// (APPROX, R365: the spec gives no thresholds, L5993).
const MID_FRACTION: f64 = 0.5;

/// The share of the render distance beyond which a section draws at LOD 2
/// (APPROX, R365: the spec gives no thresholds, L5993).
const FAR_FRACTION: f64 = 0.75;

/// The side of a group at LOD 1, in blocks (R365, user ruling R360).
const MID_SIDE: usize = 2;

/// The side of a group at LOD 2, in blocks (R365, user ruling R360).
const FAR_SIDE: usize = 4;

/// The number of levels (structural, R583).
pub(crate) const LEVELS: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The level of detail of a section mesh (R365).
///
/// The near level is the normal mesh, one face per visible block face.
/// The coarser levels draw one face per group of blocks. The spec has no
/// distant-terrain simplification (L5993); this level is the user's ruling
/// R360 item 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lod {
  /// LOD 0: the normal mesh, one face per visible block face.
  Near,
  /// LOD 1: one face per 2 by 2 by 2 group of blocks.
  Mid,
  /// LOD 2: one face per 4 by 4 by 4 group of blocks.
  Far,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lod {
  /// The place of this level in a list of all `LEVELS`, nearest first.
  pub(crate) fn index(self) -> usize {
    match self {
      Lod::Near => 0,
      Lod::Mid => 1,
      Lod::Far => 2,
    }
  }

  /// The side of the groups this level draws, in blocks.
  ///
  /// The near level draws single blocks, so its side is 1.
  pub fn group_side(self) -> usize {
    match self {
      Lod::Near => 1,
      Lod::Mid => MID_SIDE,
      Lod::Far => FAR_SIDE,
    }
  }

  /// The level of a section `distance` chunks from the eye, when the
  /// render distance is `render_distance` chunks (R365).
  ///
  /// A section is LOD 2 beyond `FAR_FRACTION` of the render distance,
  /// LOD 1 beyond `MID_FRACTION` of it, and LOD 0 otherwise (APPROX).
  pub fn for_distance(distance: u32, render_distance: u32) -> Lod {
    let far = f64::from(distance);
    let radius = f64::from(render_distance);
    if far > radius * FAR_FRACTION {
      Lod::Far
    } else if far > radius * MID_FRACTION {
      Lod::Mid
    } else {
      Lod::Near
    }
  }
}

/// The distance in chunks between two chunk columns (R365).
///
/// The larger of the two axis gaps, so the distance is the square ring
/// the render distance covers (`TerrainGrid::place`).
///
/// # Panics
///
/// When the gap does not fit a `u32`, which chunk coordinates never give.
pub fn chunk_reach(a: ChunkPos, b: ChunkPos) -> u32 {
  let dx = (i64::from(a.x) - i64::from(b.x)).abs();
  let dz = (i64::from(a.z) - i64::from(b.z)).abs();
  u32::try_from(dx.max(dz)).expect("a chunk gap fits a u32")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r365_the_near_level_draws_single_blocks() {
    assert_eq!(Lod::Near.group_side(), 1);
    assert_eq!(Lod::Mid.group_side(), 2);
    assert_eq!(Lod::Far.group_side(), 4);
  }

  #[test]
  fn r583_every_level_has_a_place_of_its_own() {
    let places = [Lod::Near, Lod::Mid, Lod::Far].map(Lod::index);
    assert_eq!(places, [0, 1, 2]);
    assert_eq!(places.len(), LEVELS);
  }

  #[test]
  fn r365_levels_follow_the_render_distance() {
    // Render distance 12: LOD 1 beyond 6 chunks, LOD 2 beyond 9.
    assert_eq!(Lod::for_distance(6, 12), Lod::Near);
    assert_eq!(Lod::for_distance(7, 12), Lod::Mid);
    assert_eq!(Lod::for_distance(9, 12), Lod::Mid);
    assert_eq!(Lod::for_distance(10, 12), Lod::Far);
  }

  #[test]
  fn r365_a_small_render_distance_reaches_far_at_its_edge() {
    // Render distance 2: LOD 1 beyond 1 chunk, LOD 2 beyond 1.5 chunks.
    assert_eq!(Lod::for_distance(0, 2), Lod::Near);
    assert_eq!(Lod::for_distance(1, 2), Lod::Near);
    assert_eq!(Lod::for_distance(2, 2), Lod::Far);
  }

  #[test]
  fn r365_a_large_render_distance_keeps_more_near() {
    // Render distance 32: LOD 1 beyond 16, LOD 2 beyond 24.
    assert_eq!(Lod::for_distance(16, 32), Lod::Near);
    assert_eq!(Lod::for_distance(17, 32), Lod::Mid);
    assert_eq!(Lod::for_distance(24, 32), Lod::Mid);
    assert_eq!(Lod::for_distance(25, 32), Lod::Far);
  }

  #[test]
  fn r365_chunk_reach_is_the_larger_axis_gap() {
    let eye = ChunkPos::new(0, 0);
    assert_eq!(chunk_reach(eye, ChunkPos::new(3, -5)), 5);
    assert_eq!(chunk_reach(eye, ChunkPos::new(-4, 2)), 4);
    assert_eq!(chunk_reach(eye, eye), 0);
  }
}
