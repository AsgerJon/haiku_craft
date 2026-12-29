//! LandJob: one piece of work for a terrain worker (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;
use haiku_save::StoredChunk;
use haiku_world::ChunkRegion;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a terrain worker is asked to do.
#[derive(Debug)]
pub(crate) enum LandJob {
  /// Decorate the middle chunk of the region, which is on loan from the
  /// world.
  Decorate(ChunkRegion),
  /// Make the bare terrain of the chunk at the position.
  Terrain(ChunkPos),
  /// Check and decode a saved chunk.
  Decode {
    /// The bytes that the main thread has read.
    stored: StoredChunk,
    /// The game time that its ticks are set for.
    asked: u64,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
