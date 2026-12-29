//! WaitingChunk: a chunk that left the world and is not on disk (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::Arc;

use crate::chunk_capture::ChunkCapture;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An unloaded chunk that is not known to be written (R47, R585).
///
/// It stays with the main thread until the save thread has answered that
/// it is on disk, so a chunk that is asked for again meanwhile comes from
/// here, and a refused write loses nothing.
#[derive(Debug)]
pub(crate) struct WaitingChunk {
  /// The chunk, which the save thread reads at the same time.
  pub(crate) capture: Arc<ChunkCapture>,
  /// Its place in the queue: a lower number was unloaded earlier.
  pub(crate) order: u64,
  /// The job that writes it, or `None` while it was handed to none.
  pub(crate) job: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
