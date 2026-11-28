//! Codec: binary encoding of plain values.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BinReader, BinWriter, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Binary encoding of a value without registry ids.
///
/// Big-endian fixed-width numbers and `u32` length prefixes
/// (architecture section 7). Implemented here by `BlockPos`,
/// `ChunkPos`, `Vec3`, and `Rgb`; haiku_world adds its plain types.
pub trait Codec: Sized {
  /// Append this value to `w`.
  fn encode(&self, w: &mut BinWriter);

  /// Read one value from `r`.
  ///
  /// # Errors
  ///
  /// Any `CodecError` from the reads, or `InvalidValue` when a field
  /// is outside its domain.
  fn decode(r: &mut BinReader<'_>) -> Result<Self, CodecError>;
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{BlockPos, ChunkPos, Rgb, Vec3};

  #[test]
  fn values_decode_in_the_order_they_were_encoded() {
    let mut w = BinWriter::new();
    BlockPos::new(1, -2, 3).encode(&mut w);
    ChunkPos::new(-4, 5).encode(&mut w);
    Vec3::new(0.5, -0.25, 8.0).encode(&mut w);
    Rgb::from_hex(0x01_02_03).encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(BlockPos::decode(&mut r), Ok(BlockPos::new(1, -2, 3)));
    assert_eq!(ChunkPos::decode(&mut r), Ok(ChunkPos::new(-4, 5)));
    assert_eq!(Vec3::decode(&mut r), Ok(Vec3::new(0.5, -0.25, 8.0)));
    assert_eq!(Rgb::decode(&mut r), Ok(Rgb::from_hex(0x01_02_03)));
    assert_eq!(r.finish(), Ok(()));
  }

  #[test]
  fn truncated_input_is_unexpected_end() {
    let mut w = BinWriter::new();
    BlockPos::new(1, 2, 3).encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes[..10]);
    assert_eq!(
      BlockPos::decode(&mut r),
      Err(CodecError::UnexpectedEnd {
        needed: 4,
        remaining: 2
      })
    );
  }
}
