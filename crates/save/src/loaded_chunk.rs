//! LoadedChunk: a decoded chunk record (Spec 11.5.2, Spec 11.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;
use haiku_items::BlockEntity;
use haiku_world::{Chunk, ScheduledTick};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A decoded chunk record, ready to insert into a world.
///
/// Tick due times are absolute: they were made absolute when the record
/// was loaded (architecture section 7). `unknown` lists the block and
/// item names that matched no content and were skipped (Spec 11.9, R13).
#[derive(Clone, Debug, PartialEq)]
pub struct LoadedChunk {
  /// The chunk with its sections, biomes, and status.
  pub chunk: Chunk,
  /// Block entities with their positions.
  pub block_entities: Vec<(BlockPos, BlockEntity)>,
  /// Scheduled ticks with absolute due times.
  pub ticks: Vec<ScheduledTick>,
  /// The entity blob, which haiku_save stores without decoding.
  pub entity_blob: Vec<u8>,
  /// Names that matched no content, in the order met.
  pub unknown: Vec<String>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
