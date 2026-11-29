//! ChunkPos: the coordinate of a 16 by 16 column.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, CHUNK_WIDTH,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The position of one chunk column, floor(block / 16) on X and Z.
///
/// Spec 1.1.3: a chunk is 16 by 16 blocks and runs the full height of
/// the dimension (architecture section 4.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChunkPos {
  /// Column index along X.
  pub x: i32,
  /// Column index along Z.
  pub z: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkPos {
  /// Build a chunk position from its two indices.
  pub const fn new(x: i32, z: i32) -> ChunkPos {
    ChunkPos { x, z }
  }

  /// The smallest block X inside this chunk, `x * 16`.
  ///
  /// # Panics
  ///
  /// When the block coordinate leaves the `i32` range.
  pub fn min_block_x(self) -> i32 {
    to_block(self.x)
  }

  /// The smallest block Z inside this chunk, `z * 16`.
  ///
  /// # Panics
  ///
  /// When the block coordinate leaves the `i32` range.
  pub fn min_block_z(self) -> i32 {
    to_block(self.z)
  }

  /// The block at local column `(lx, lz)` and height `y`.
  ///
  /// # Panics
  ///
  /// When `lx` or `lz` is 16 or more, or the block coordinate leaves
  /// the `i32` range.
  pub fn block(self, lx: u8, y: i32, lz: u8) -> BlockPos {
    let (lx, lz) = (i32::from(lx), i32::from(lz));
    assert!(
      lx < CHUNK_WIDTH && lz < CHUNK_WIDTH,
      "local column ({lx}, {lz}) is outside the chunk"
    );
    BlockPos::new(self.min_block_x() + lx, y, self.min_block_z() + lz)
  }

  /// The Chebyshev distance to `o`: the larger of |dx| and |dz|.
  ///
  /// # Panics
  ///
  /// When the distance exceeds `i32`.
  pub fn chebyshev(self, o: ChunkPos) -> i32 {
    let dx = (i64::from(self.x) - i64::from(o.x)).abs();
    let dz = (i64::from(self.z) - i64::from(o.z)).abs();
    i32::try_from(dx.max(dz)).expect("Chebyshev distance exceeds i32")
  }
}

impl Codec for ChunkPos {
  fn encode(&self, w: &mut BinWriter) {
    w.i32(self.x);
    w.i32(self.z);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<ChunkPos, CodecError> {
    let x = r.i32()?;
    let z = r.i32()?;
    Ok(ChunkPos::new(x, z))
  }
}

/// The first block coordinate of chunk index `c`.
fn to_block(c: i32) -> i32 {
  c.checked_mul(CHUNK_WIDTH)
    .unwrap_or_else(|| panic!("chunk index {c} has no block in i32"))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_1_3_chunk_spans_16_blocks() {
    let c = ChunkPos::new(-1, 2);
    assert_eq!(c.min_block_x(), -16);
    assert_eq!(c.min_block_z(), 32);
    assert_eq!(c.block(0, 70, 0), BlockPos::new(-16, 70, 32));
    assert_eq!(c.block(15, 70, 15), BlockPos::new(-1, 70, 47));
  }

  #[test]
  fn every_local_block_maps_back_to_its_chunk() {
    let c = ChunkPos::new(-3, 7);
    for lx in 0..16_u8 {
      for lz in 0..16_u8 {
        assert_eq!(c.block(lx, -64, lz).chunk(), c);
      }
    }
  }

  #[test]
  #[should_panic(expected = "outside the chunk")]
  fn block_panics_on_local_16() {
    ChunkPos::new(0, 0).block(16, 0, 0);
  }

  #[test]
  fn chebyshev_is_the_larger_axis_distance() {
    let a = ChunkPos::new(2, -3);
    assert_eq!(a.chebyshev(a), 0);
    assert_eq!(a.chebyshev(ChunkPos::new(5, -4)), 3);
    assert_eq!(a.chebyshev(ChunkPos::new(1, 5)), 8);
    assert_eq!(ChunkPos::new(1, 5).chebyshev(a), 8);
  }

  #[test]
  fn spec_1_1_1_limit_chunks_have_block_coordinates() {
    let edge = crate::HORIZONTAL_LIMIT / CHUNK_WIDTH;
    let c = ChunkPos::new(edge, -edge);
    assert_eq!(c.min_block_x(), 30_000_000);
    assert_eq!(c.min_block_z(), -30_000_000);
  }

  #[test]
  fn codec_round_trip() {
    let c = ChunkPos::new(-1_875_000, 42);
    let mut w = BinWriter::new();
    c.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes.len(), 8);
    let mut r = BinReader::new(&bytes);
    assert_eq!(ChunkPos::decode(&mut r), Ok(c));
    assert_eq!(r.finish(), Ok(()));
  }
}
