//! ChunkRead: what reading a chunk from the save gives before its bytes
//! are decoded (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::loaded_chunk::LoadedChunk;
use crate::stored_chunk::StoredChunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `WorldSave::read_chunk` found for a chunk position.
#[derive(Debug)]
pub enum ChunkRead {
  /// No saved record: the chunk is generated afresh.
  Missing,
  /// The chunk still waited to be written, so it came from memory whole,
  /// and it has left the queue.
  Waiting(Box<LoadedChunk>),
  /// The bytes of the chunk, for the caller to check and decode, on this
  /// thread or on another.
  Stored(StoredChunk),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
