//! ChunkRecord: an encoded chunk ready to write (Spec 11.5.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ContentCodec, DecodeContext};
use haiku_core::{
  BinReader, BinWriter, BlockPos, ChunkPos, Codec, CodecError,
};
use haiku_items::BlockEntity;
use haiku_world::{Chunk, ScheduledTick};

use crate::loaded_chunk::LoadedChunk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One chunk ready to write: its position and encoded payload.
///
/// The payload is the chunk position, then four length-prefixed parts:
/// the chunk, its block entities, its scheduled ticks with `due` stored
/// relative to the capture time, and the entity blob (architecture
/// section 7). The record holds no borrows of the world.
#[derive(Clone, Debug, PartialEq)]
pub struct ChunkRecord {
  /// The chunk's position.
  pub pos: ChunkPos,
  payload: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkRecord {
  /// Encodes `chunk` with its block entities, ticks, and entity blob.
  ///
  /// Each tick is stored with `due - game_time`, so that loading at a
  /// later game time moves it along with the world (architecture
  /// section 7).
  ///
  /// # Panics
  ///
  /// When a tick's `due` and `game_time` differ by more than an `i64`
  /// holds, or when a tick names a block that is not registered in `c`.
  pub fn capture(
    chunk: &Chunk,
    block_entities: &[(BlockPos, &BlockEntity)],
    ticks: &[ScheduledTick],
    game_time: u64,
    entity_blob: Vec<u8>,
    c: &Content,
  ) -> ChunkRecord {
    let mut w = BinWriter::new();
    Codec::encode(&chunk.pos, &mut w);
    let mut body = BinWriter::new();
    ContentCodec::encode(chunk, &mut body, c);
    w.bytes(&body.into_bytes());
    let mut entities = BinWriter::new();
    entities.u32(count_of(block_entities.len()));
    for (pos, entity) in block_entities {
      Codec::encode(pos, &mut entities);
      ContentCodec::encode(*entity, &mut entities, c);
    }
    w.bytes(&entities.into_bytes());
    let mut tick_bytes = BinWriter::new();
    tick_bytes.u32(count_of(ticks.len()));
    for tick in ticks {
      Codec::encode(&tick.pos, &mut tick_bytes);
      tick_bytes.str(c.blocks.def(tick.block).name);
      tick_bytes.i64(relative_due(tick.due, game_time));
    }
    w.bytes(&tick_bytes.into_bytes());
    w.bytes(&entity_blob);
    ChunkRecord {
      pos: chunk.pos,
      payload: w.into_bytes(),
    }
  }

  /// Wraps payload bytes read from a region file slot for `pos`.
  pub(crate) fn from_bytes(pos: ChunkPos, payload: Vec<u8>) -> ChunkRecord {
    ChunkRecord { pos, payload }
  }

  /// The encoded payload, exactly as a region file stores it.
  pub(crate) fn payload(&self) -> &[u8] {
    &self.payload
  }

  /// Decodes the record for loading at `game_time`.
  ///
  /// Each stored tick becomes absolute: `due = game_time + stored`, and
  /// tick 0 when that lies before it (`absolute_due`).
  /// Block or item names with no content are skipped and listed in
  /// `unknown` (Spec 11.9, R13).
  ///
  /// # Errors
  ///
  /// A `CodecError` when a part is malformed, the stored position is not
  /// `self.pos`, or a tick would fall after the last tick a `u64` holds.
  pub(crate) fn decode(
    &self,
    game_time: u64,
    c: &'static Content,
  ) -> Result<LoadedChunk, CodecError> {
    let mut r = BinReader::new(&self.payload);
    let pos = <ChunkPos as Codec>::decode(&mut r)?;
    if pos != self.pos {
      return Err(CodecError::InvalidValue {
        what: "chunk record position",
        value: u64::from(pos.x as u32),
      });
    }
    let mut ctx = DecodeContext::new(c);
    let chunk_bytes = r.bytes(r.remaining())?;
    let mut chunk_reader = BinReader::new(chunk_bytes);
    let chunk =
      <Chunk as ContentCodec>::decode(&mut chunk_reader, &mut ctx)?;
    chunk_reader.finish()?;

    let entity_bytes = r.bytes(r.remaining())?;
    let mut entity_reader = BinReader::new(entity_bytes);
    let mut block_entities = Vec::new();
    for _ in 0..entity_reader.u32()? {
      let at = <BlockPos as Codec>::decode(&mut entity_reader)?;
      let entity =
        <BlockEntity as ContentCodec>::decode(&mut entity_reader, &mut ctx)?;
      block_entities.push((at, entity));
    }
    entity_reader.finish()?;

    let tick_bytes = r.bytes(r.remaining())?;
    let mut tick_reader = BinReader::new(tick_bytes);
    let mut ticks = Vec::new();
    for _ in 0..tick_reader.u32()? {
      let at = <BlockPos as Codec>::decode(&mut tick_reader)?;
      let name = tick_reader.str(tick_reader.remaining())?;
      let stored = tick_reader.i64()?;
      match c.blocks.by_name(name) {
        Ok(block) => ticks.push(ScheduledTick {
          pos: at,
          block,
          due: absolute_due(stored, game_time)?,
        }),
        Err(_) => note_unknown(&mut ctx.unknown_blocks, name),
      }
    }
    tick_reader.finish()?;

    let entity_blob = r.bytes(r.remaining())?.to_vec();
    r.finish()?;
    let DecodeContext {
      unknown_blocks,
      unknown_items,
      ..
    } = ctx;
    let mut unknown = unknown_blocks;
    unknown.extend(unknown_items);
    Ok(LoadedChunk {
      chunk,
      block_entities,
      ticks,
      entity_blob,
      unknown,
    })
  }
}

/// A count of parts as the `u32` the payload stores.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn count_of(n: usize) -> u32 {
  u32::try_from(n).expect("a chunk holds fewer than 2^32 parts")
}

/// The stored delay of a tick due at `due`, relative to `game_time`.
///
/// # Panics
///
/// When the difference does not fit in an `i64`.
pub(crate) fn relative_due(due: u64, game_time: u64) -> i64 {
  i64::try_from(i128::from(due) - i128::from(game_time))
    .expect("a tick delay fits in an i64")
}

/// The absolute due time of a stored delay read at `game_time`.
///
/// A tick that was overdue when it was stored has a delay below 0. The
/// game time can be earlier now than it was then, when the session ended
/// after the chunk was written and before the level was. A tick that
/// would then fall before tick 0 is due at tick 0: it is overdue still,
/// and the chunk is not refused for it (R572).
///
/// # Errors
///
/// `CodecError::InvalidValue` when the result does not fit in a `u64`.
pub(crate) fn absolute_due(
  stored: i64,
  game_time: u64,
) -> Result<u64, CodecError> {
  let due = (i128::from(game_time) + i128::from(stored)).max(0);
  u64::try_from(due).map_err(|_| CodecError::InvalidValue {
    what: "scheduled tick due",
    value: stored.unsigned_abs(),
  })
}

/// Adds `name` to `list` unless it is already there (Spec 11.9, R13).
fn note_unknown(list: &mut Vec<String>, name: &str) {
  if !list.iter().any(|known| known == name) {
    list.push(name.to_string());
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

  fn content() -> &'static Content {
    Content::get()
  }

  /// A chunk at (2, -3) with one stone block, clean for saving.
  fn stone_chunk(c: &Content) -> Chunk {
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let mut chunk =
      Chunk::new(ChunkPos::new(2, -3), DimensionHeights::OVERWORLD);
    chunk.set_raw(4, 60, 5, stone, c);
    chunk.dirty = false;
    chunk
  }

  #[test]
  fn spec_11_5_2_record_round_trips_chunk_and_entities() {
    let c = content();
    let chunk = stone_chunk(c);
    let chest = BlockEntity::Chest(Container::new(27));
    let chest_at = BlockPos::new(36, 60, -43);
    let tick = ScheduledTick {
      pos: BlockPos::new(36, 60, -43),
      block: c.blocks.id(BlockKind::Rock(RockKind::Stone)),
      due: 1_000,
    };
    let record = ChunkRecord::capture(
      &chunk,
      &[(chest_at, &chest)],
      &[tick],
      900,
      vec![1, 2, 3],
      c,
    );
    assert_eq!(record.pos, ChunkPos::new(2, -3));
    let loaded = record.decode(900, c).expect("decodes");
    assert_eq!(loaded.chunk, chunk);
    assert_eq!(loaded.block_entities, vec![(chest_at, chest)]);
    assert_eq!(loaded.ticks, vec![tick]);
    assert_eq!(loaded.entity_blob, vec![1, 2, 3]);
    assert!(loaded.unknown.is_empty());
  }

  #[test]
  fn spec_11_5_2_ticks_move_with_the_load_time() {
    let c = content();
    let chunk = stone_chunk(c);
    let tick = ScheduledTick {
      pos: BlockPos::new(36, 60, -43),
      block: c.blocks.id(BlockKind::Rock(RockKind::Stone)),
      due: 1_000,
    };
    let record =
      ChunkRecord::capture(&chunk, &[], &[tick], 900, Vec::new(), c);
    let later = record.decode(2_000, c).expect("decodes");
    assert_eq!(later.ticks[0].due, 2_100);
    let same = record.decode(900, c).expect("decodes");
    assert_eq!(same.ticks[0].due, 1_000);
  }

  #[test]
  fn r572_an_overdue_tick_loads_at_an_earlier_game_time() {
    // The tick waited 400 ticks in a chunk that did not tick. The level
    // was never written, so the world opens at tick 0 again.
    let c = content();
    let chunk = stone_chunk(c);
    let tick = ScheduledTick {
      pos: BlockPos::new(36, 60, -43),
      block: c.blocks.id(BlockKind::Rock(RockKind::Stone)),
      due: 100,
    };
    let record =
      ChunkRecord::capture(&chunk, &[], &[tick], 500, Vec::new(), c);
    let young = record.decode(0, c).expect("the chunk is kept");
    assert_eq!(young.chunk, chunk);
    assert_eq!(young.ticks.len(), 1);
    assert_eq!(young.ticks[0].due, 0, "due at once");
    let later = record.decode(450, c).expect("decodes");
    assert_eq!(later.ticks[0].due, 50, "still overdue by 400 ticks");
    // A due time that no u64 holds is refused as before.
    assert!(absolute_due(1, u64::MAX).is_err());
  }

  #[test]
  fn spec_11_9_unknown_tick_block_is_skipped_and_reported() {
    let c = content();
    let chunk = stone_chunk(c);
    let mut w = BinWriter::new();
    Codec::encode(&chunk.pos, &mut w);
    let mut body = BinWriter::new();
    ContentCodec::encode(&chunk, &mut body, c);
    w.bytes(&body.into_bytes());
    let mut entities = BinWriter::new();
    entities.u32(0);
    w.bytes(&entities.into_bytes());
    let mut ticks = BinWriter::new();
    ticks.u32(1);
    Codec::encode(&BlockPos::new(0, 0, 0), &mut ticks);
    ticks.str("no_such_block");
    ticks.i64(5);
    w.bytes(&ticks.into_bytes());
    w.bytes(&[]);
    let record = ChunkRecord::from_bytes(chunk.pos, w.into_bytes());
    let loaded = record.decode(10, c).expect("decodes");
    assert!(loaded.ticks.is_empty());
    assert_eq!(loaded.unknown, vec!["no_such_block".to_string()]);
  }

  #[test]
  fn record_at_another_position_is_refused() {
    let c = content();
    let chunk = stone_chunk(c);
    let record = ChunkRecord::capture(&chunk, &[], &[], 0, Vec::new(), c);
    let bytes = record.payload().to_vec();
    let moved = ChunkRecord::from_bytes(ChunkPos::new(9, 9), bytes);
    assert!(matches!(
      moved.decode(0, c),
      Err(CodecError::InvalidValue {
        what: "chunk record position",
        ..
      })
    ));
  }

  #[test]
  fn r424_a_sign_keeps_its_four_lines_through_a_save() {
    use haiku_items::SignSide;
    let c = content();
    let chunk = stone_chunk(c);
    let mut text = haiku_items::SignText::default();
    for (i, line) in ["Home", "", "x=12", "z=-4"].iter().enumerate() {
      text.set_line(SignSide::Front, i, line);
    }
    text.set_line(SignSide::Back, 0, "back");
    let sign = BlockEntity::Sign(Box::new(text));
    let at = BlockPos::new(4, 61, 5);
    let record = ChunkRecord::capture(
      &chunk,
      &[(at, &sign)],
      &[],
      0,
      Vec::new(),
      c,
    );
    let loaded = record.decode(0, c).expect("decodes");
    assert_eq!(loaded.block_entities, vec![(at, sign)]);
    assert!(loaded.unknown.is_empty());
  }
}
