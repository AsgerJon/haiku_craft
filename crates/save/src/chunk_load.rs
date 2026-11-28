//! ChunkLoad: the result of reading one chunk record (missing, loaded,
//! or quarantined as corrupt; docs/architecture.md section 7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use crate::loaded_chunk::LoadedChunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `WorldSave::load_chunk` found for a chunk position.
///
/// A quarantined chunk is generated afresh like a missing one; the bad
/// record is kept in the quarantine file (architecture section 7, R54).
#[derive(Clone, Debug, PartialEq)]
pub enum ChunkLoad {
  /// No saved record: the chunk is generated afresh.
  Missing,
  /// A decoded record, boxed to keep the enum small (R68).
  Loaded(Box<LoadedChunk>),
  /// A record that failed its checksum or did not decode.
  Quarantined {
    /// The quarantine file that now holds the record.
    kept: PathBuf,
    /// Why the record was refused.
    reason: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
