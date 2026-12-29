//! NewLand: one chunk as a terrain worker hands it back (R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;
use haiku_save::{LoadedChunk, StoredChunk};
use haiku_world::Chunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A chunk that was asked of the terrain workers, ready for the world.
#[derive(Debug)]
pub enum NewLand {
  /// The bare terrain of a chunk that was never saved.
  Made(Box<Chunk>),
  /// A saved chunk, decoded for loading at the game time `asked`.
  Read {
    /// The chunk with all that was saved with it.
    loaded: Box<LoadedChunk>,
    /// The game time that its ticks are set for.
    asked: u64,
  },
  /// A saved chunk that is damaged, with the reason. It is kept in the
  /// quarantine file and made anew (R54).
  Bad {
    /// The bytes as they were read.
    stored: StoredChunk,
    /// Why they were refused.
    reason: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NewLand {
  /// The chunk's position.
  pub fn pos(&self) -> ChunkPos {
    match self {
      NewLand::Made(chunk) => chunk.pos,
      NewLand::Read { loaded, .. } => loaded.chunk.pos,
      NewLand::Bad { stored, .. } => stored.pos(),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
