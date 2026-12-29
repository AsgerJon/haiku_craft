//! SaveJob: one piece of work for the save thread (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use haiku_core::DimensionId;

use crate::chunk_capture::ChunkCapture;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One piece of work for the save thread, which does them in the order
/// in which they were sent (R585).
#[derive(Debug)]
pub(crate) enum SaveJob {
  /// Encodes a chunk and holds the record for the next `Write`. It takes
  /// the place of a record held for the same position.
  Chunk(Arc<ChunkCapture>),
  /// Writes every held record into the region files of this dimension.
  Write(DimensionId),
  /// Writes the level file with this payload.
  Level(Vec<u8>),
  /// Writes the player file with this payload.
  Player(Vec<u8>),
  /// Ends the passing over of jobs that follows a refused one.
  Resume,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
