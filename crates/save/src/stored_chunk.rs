//! StoredChunk: a saved chunk as it was read from its region file, neither
//! checked nor decoded (Spec 11.5.2; R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use haiku_content::Content;
use haiku_core::ChunkPos;

use crate::chunk_record::ChunkRecord;
use crate::loaded_chunk::LoadedChunk;
use crate::region_file::RegionFile;
use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The bytes of one saved chunk, with the region file they came from.
///
/// The files are read on the thread that owns the `WorldSave`. Checking
/// and decoding the bytes is nearly all of the time that a saved chunk
/// costs, and it needs neither a file nor the world, so any thread may do
/// it (R584).
#[derive(Debug)]
pub struct StoredChunk {
  /// The region file, whose index holds the checksum of the bytes.
  region: RegionFile,
  /// The position and the bytes.
  record: ChunkRecord,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StoredChunk {
  /// The chunk of `record`, whose bytes were read from `region`.
  pub(crate) fn new(region: RegionFile, record: ChunkRecord) -> StoredChunk {
    StoredChunk { region, record }
  }

  /// The chunk's position.
  pub fn pos(&self) -> ChunkPos {
    self.record.pos
  }

  /// Checks the bytes and decodes them for loading at `game_time`, as
  /// `WorldSave::load_chunk` does.
  ///
  /// # Errors
  ///
  /// The reason why the record is refused: a checksum that differs, or
  /// bytes that do not decode. `quarantine` then keeps the bytes.
  pub fn decode(
    &self,
    game_time: u64,
    c: &'static Content,
  ) -> Result<LoadedChunk, String> {
    let index = RegionFile::index_of(self.record.pos);
    self.region.check_payload(index, self.record.payload())?;
    self
      .record
      .decode(game_time, c)
      .map_err(|source| source.to_string())
  }

  /// Keeps the bytes of a chunk that was refused for `reason` in the
  /// quarantine file beside its region, and returns the path of that file
  /// (R54).
  ///
  /// # Errors
  ///
  /// `Io` when the quarantine file cannot be written.
  pub fn quarantine(&self, reason: &str) -> Result<PathBuf, SaveError> {
    let bytes = self.record.payload();
    self.region.quarantine(self.record.pos, reason, bytes)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
