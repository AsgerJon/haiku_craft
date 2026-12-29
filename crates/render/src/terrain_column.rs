//! TerrainColumn: what the renderer keeps of one finished chunk.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;

use crate::lod::Lod;
use crate::lod_cache::LodCache;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sections of one `Full` chunk, as the terrain grid holds them
/// (R583).
#[derive(Debug)]
pub(crate) struct TerrainColumn {
  /// The chunk.
  pub(crate) pos: ChunkPos,
  /// The distance from the eye's chunk, in chunks, when the eye last
  /// entered a chunk with this one in range.
  pub(crate) reach: u32,
  /// The level of detail that distance asks for (R365).
  pub(crate) lod: Lod,
  /// The second the chunk was first seen, where the fade of a section
  /// begins that was air then and gets a block later.
  pub(crate) first: f64,
  /// The sections with their current mesh, and those with none to make.
  pub(crate) done: usize,
  /// The sections bottom to top. One that holds only air is None.
  pub(crate) sections: Vec<Option<Box<LodCache>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TerrainColumn {
  /// The column of chunk `pos` with `layers` sections, none of them
  /// looked at yet. `place` is the distance from the eye's chunk and the
  /// level of detail, and `first` the second the chunk is first seen.
  pub(crate) fn new(
    pos: ChunkPos,
    place: (u32, Lod),
    first: f64,
    layers: usize,
  ) -> TerrainColumn {
    let (reach, lod) = place;
    TerrainColumn {
      pos,
      reach,
      lod,
      first,
      done: 0,
      sections: (0..layers).map(|_| None).collect(),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
