//! ChunkCapture: a chunk as the main thread hands it to the save (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::mem;

use haiku_content::Content;
use haiku_core::{BlockPos, ChunkPos, CodecError};
use haiku_items::BlockEntity;
use haiku_world::{Chunk, ScheduledTick};

use crate::chunk_record::{absolute_due, relative_due, ChunkRecord};
use crate::loaded_chunk::LoadedChunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One chunk with everything that is saved with it, as plain data of one
/// moment (Spec 11.5.2, R585).
///
/// Taking it costs the main thread a move, or a copy of a loaded chunk.
/// The save thread encodes it into a `ChunkRecord`.
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkCapture {
  /// The chunk with its sections, biomes, and status.
  pub chunk: Chunk,
  /// The block entities of the chunk with their positions.
  pub block_entities: Vec<(BlockPos, BlockEntity)>,
  /// The scheduled ticks of the chunk, whose `due` is absolute.
  pub ticks: Vec<ScheduledTick>,
  /// The game time at which all of this was taken.
  pub game_time: u64,
  /// The entity blob, which haiku_save stores without decoding.
  pub entity_blob: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkCapture {
  /// The chunk's position.
  pub fn pos(&self) -> ChunkPos {
    self.chunk.pos
  }

  /// Encodes the capture into the record that a region file stores.
  ///
  /// # Panics
  ///
  /// As `ChunkRecord::capture`.
  pub(crate) fn encode(&self, c: &Content) -> ChunkRecord {
    let entries: Vec<(BlockPos, &BlockEntity)> = self
      .block_entities
      .iter()
      .map(|(at, entity)| (*at, entity))
      .collect();
    ChunkRecord::capture(
      &self.chunk,
      &entries,
      &self.ticks,
      self.game_time,
      self.entity_blob.clone(),
      c,
    )
  }

  /// The chunk as it loads at `game_time`, with no way over its bytes.
  ///
  /// Its ticks move along with the world as those of a record do
  /// (architecture section 7). The chunk comes back dirty, since the
  /// caller takes it out of what waits to be written (R47).
  ///
  /// # Errors
  ///
  /// A `CodecError` when a tick would fall after the last tick a `u64`
  /// holds.
  ///
  /// # Panics
  ///
  /// When a tick's `due` and the time of the capture differ by more than
  /// an `i64` holds.
  pub(crate) fn restore(
    mut self,
    game_time: u64,
  ) -> Result<LoadedChunk, CodecError> {
    self.chunk.dirty = true;
    let mut ticks = mem::take(&mut self.ticks);
    for tick in &mut ticks {
      let stored = relative_due(tick.due, self.game_time);
      tick.due = absolute_due(stored, game_time)?;
    }
    Ok(LoadedChunk {
      chunk: self.chunk,
      block_entities: self.block_entities,
      ticks,
      entity_blob: self.entity_blob,
      unknown: Vec::new(),
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, RockKind};
  use haiku_core::DimensionHeights;
  use haiku_items::Container;

  #[test]
  fn r585_a_capture_loads_as_the_record_it_is_written_as() {
    let c = Content::get();
    let kind = BlockKind::Rock(RockKind::Stone);
    let mut chunk =
      Chunk::new(ChunkPos::new(2, -3), DimensionHeights::OVERWORLD);
    chunk.set_raw(4, 60, 5, c.blocks.default_state(kind), c);
    let at = BlockPos::new(36, 60, -43);
    let tick = |due: u64| ScheduledTick {
      pos: at,
      block: c.blocks.id(kind),
      due,
    };
    let capture = ChunkCapture {
      chunk,
      block_entities: vec![(at, BlockEntity::Chest(Container::new(27)))],
      ticks: vec![tick(1_000), tick(100)],
      game_time: 900,
      entity_blob: vec![1, 2, 3],
    };
    assert_eq!(capture.pos(), ChunkPos::new(2, -3));
    let mut read = capture.encode(c).decode(2_000, c).expect("decodes");
    assert!(!read.chunk.dirty, "what a file holds is not changed");
    read.chunk.dirty = true;
    let kept = capture.restore(2_000).expect("the ticks fit");
    assert_eq!(kept, read);
    let due: Vec<u64> = kept.ticks.iter().map(|t| t.due).collect();
    assert_eq!(due, vec![2_100, 1_200], "100 ahead and 800 overdue");
  }
}
