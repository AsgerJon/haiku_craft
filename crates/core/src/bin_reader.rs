//! BinReader: a bounds-checked big-endian reader.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::bin_writer::TRUE_BYTE;
use crate::CodecError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The `what` of a bool byte other than 0 or 1.
/// Codec error label; see architecture section 3.1.
const BOOL_FIELD: &str = "bool";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A cursor over bytes written by `BinWriter`.
///
/// Every read checks the remaining length first and fails with a
/// `CodecError` instead of reading past the end. Slices and strings
/// borrow from the input. Derives `Debug` only: it holds a borrow
/// (architecture section 3.0).
#[derive(Debug)]
pub struct BinReader<'a> {
  /// The whole input.
  data: &'a [u8],
  /// The index of the next unread byte.
  pos: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> BinReader<'a> {
  /// A reader at the start of `data`.
  pub fn new(data: &'a [u8]) -> BinReader<'a> {
    BinReader { data, pos: 0 }
  }

  /// The number of bytes not read yet.
  pub fn remaining(&self) -> usize {
    self.data.len() - self.pos
  }

  /// The next byte, left unread, or `None` at the end (R550). It tells
  /// an optional field, which starts with a tag byte, from what follows.
  pub fn peek(&self) -> Option<u8> {
    self.data.get(self.pos).copied()
  }

  /// Read one byte.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when no byte remains.
  pub fn u8(&mut self) -> Result<u8, CodecError> {
    Ok(u8::from_be_bytes(self.array()?))
  }

  /// Read a big-endian `u16`.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 2 bytes remain.
  pub fn u16(&mut self) -> Result<u16, CodecError> {
    Ok(u16::from_be_bytes(self.array()?))
  }

  /// Read a big-endian `u32`.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 4 bytes remain.
  pub fn u32(&mut self) -> Result<u32, CodecError> {
    Ok(u32::from_be_bytes(self.array()?))
  }

  /// Read a big-endian `u64`.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 8 bytes remain.
  pub fn u64(&mut self) -> Result<u64, CodecError> {
    Ok(u64::from_be_bytes(self.array()?))
  }

  /// Read a big-endian `i32`.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 4 bytes remain.
  pub fn i32(&mut self) -> Result<i32, CodecError> {
    Ok(i32::from_be_bytes(self.array()?))
  }

  /// Read a big-endian `i64`.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 8 bytes remain.
  pub fn i64(&mut self) -> Result<i64, CodecError> {
    Ok(i64::from_be_bytes(self.array()?))
  }

  /// Read an `f32` from its big-endian bits; any bit pattern is kept.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 4 bytes remain.
  pub fn f32(&mut self) -> Result<f32, CodecError> {
    Ok(f32::from_bits(self.u32()?))
  }

  /// Read an `f64` from its big-endian bits; any bit pattern is kept.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than 8 bytes remain.
  pub fn f64(&mut self) -> Result<f64, CodecError> {
    Ok(f64::from_bits(self.u64()?))
  }

  /// Read a `bool` byte, 1 or 0.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when no byte remains, `InvalidValue` for any
  /// other byte.
  pub fn bool(&mut self) -> Result<bool, CodecError> {
    match self.u8()? {
      0 => Ok(false),
      TRUE_BYTE => Ok(true),
      other => Err(CodecError::InvalidValue {
        what: BOOL_FIELD,
        value: u64::from(other),
      }),
    }
  }

  /// Read a `u32` length prefix, then that many bytes.
  ///
  /// # Errors
  ///
  /// `LengthTooLarge` when the length exceeds `max`, `UnexpectedEnd`
  /// when the input is shorter.
  ///
  /// # Panics
  ///
  /// When the `u32` length prefix exceeds `usize::MAX`, which is only
  /// possible where `usize` is narrower than 32 bits.
  pub fn bytes(&mut self, max: usize) -> Result<&'a [u8], CodecError> {
    let len = usize::try_from(self.u32()?)
      .expect("a u32 length fits in usize on supported targets");
    if len > max {
      return Err(CodecError::LengthTooLarge { len, max });
    }
    self.raw(len)
  }

  /// Read a `u32` byte length prefix, then that many UTF-8 bytes.
  ///
  /// # Errors
  ///
  /// As `bytes`, plus `InvalidUtf8` when the bytes are not UTF-8.
  pub fn str(&mut self, max: usize) -> Result<&'a str, CodecError> {
    let bytes = self.bytes(max)?;
    std::str::from_utf8(bytes).map_err(|_| CodecError::InvalidUtf8)
  }

  /// Read exactly `n` bytes with no prefix.
  ///
  /// # Errors
  ///
  /// `UnexpectedEnd` when fewer than `n` bytes remain; nothing is
  /// consumed then.
  pub fn raw(&mut self, n: usize) -> Result<&'a [u8], CodecError> {
    let remaining = self.remaining();
    if n > remaining {
      return Err(CodecError::UnexpectedEnd {
        needed: n,
        remaining,
      });
    }
    let start = self.pos;
    self.pos += n;
    Ok(&self.data[start..self.pos])
  }

  /// End the read, checking that every byte was used.
  ///
  /// # Errors
  ///
  /// `TrailingBytes` when bytes remain.
  pub fn finish(self) -> Result<(), CodecError> {
    match self.remaining() {
      0 => Ok(()),
      count => Err(CodecError::TrailingBytes { count }),
    }
  }

  /// Read exactly `N` bytes into an array.
  fn array<const N: usize>(&mut self) -> Result<[u8; N], CodecError> {
    let mut out = [0_u8; N];
    out.copy_from_slice(self.raw(N)?);
    Ok(out)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::BinWriter;

  #[test]
  fn every_primitive_round_trips() {
    let mut w = BinWriter::new();
    w.u8(200);
    w.u16(65_000);
    w.u32(4_000_000_000);
    w.u64(u64::MAX - 1);
    w.i32(i32::MIN);
    w.i64(-1_234_567_890_123);
    w.f32(-1.5);
    w.f64(1.0e300);
    w.bool(true);
    w.bool(false);
    w.bytes(&[1, 2, 3]);
    w.str("Haiku \u{e9}");
    w.raw(&[4, 5]);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(r.u8(), Ok(200));
    assert_eq!(r.u16(), Ok(65_000));
    assert_eq!(r.u32(), Ok(4_000_000_000));
    assert_eq!(r.u64(), Ok(u64::MAX - 1));
    assert_eq!(r.i32(), Ok(i32::MIN));
    assert_eq!(r.i64(), Ok(-1_234_567_890_123));
    assert_eq!(r.f32(), Ok(-1.5));
    assert_eq!(r.f64(), Ok(1.0e300));
    assert_eq!(r.bool(), Ok(true));
    assert_eq!(r.bool(), Ok(false));
    assert_eq!(r.bytes(3), Ok(&[1_u8, 2, 3][..]));
    assert_eq!(r.str(64), Ok("Haiku \u{e9}"));
    assert_eq!(r.remaining(), 2);
    assert_eq!(r.raw(2), Ok(&[4_u8, 5][..]));
    assert_eq!(r.finish(), Ok(()));
  }

  #[test]
  fn short_input_is_unexpected_end_and_consumes_nothing() {
    let data = [1_u8, 2, 3];
    let mut r = BinReader::new(&data);
    assert_eq!(
      r.u32(),
      Err(CodecError::UnexpectedEnd {
        needed: 4,
        remaining: 3
      })
    );
    assert_eq!(r.remaining(), 3);
    assert_eq!(r.u16(), Ok(0x0102));
  }

  #[test]
  fn r550_peek_shows_the_next_byte_and_reads_nothing() {
    let data = [7_u8, 8];
    let mut r = BinReader::new(&data);
    assert_eq!(r.peek(), Some(7));
    assert_eq!(r.remaining(), 2);
    assert_eq!(r.u16(), Ok(0x0708));
    assert_eq!(r.peek(), None);
  }

  #[test]
  fn length_above_max_is_rejected() {
    let mut w = BinWriter::new();
    w.str("too long");
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(r.str(4), Err(CodecError::LengthTooLarge { len: 8, max: 4 }));
  }

  #[test]
  fn length_beyond_the_input_is_unexpected_end() {
    let data = [0_u8, 0, 0, 9, 1];
    let mut r = BinReader::new(&data);
    assert_eq!(
      r.bytes(100),
      Err(CodecError::UnexpectedEnd {
        needed: 9,
        remaining: 1
      })
    );
  }

  #[test]
  fn invalid_utf8_is_rejected() {
    let mut w = BinWriter::new();
    w.bytes(&[0xFF, 0xFE]);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(r.str(16), Err(CodecError::InvalidUtf8));
  }

  #[test]
  fn bool_other_than_0_or_1_is_invalid() {
    let data = [2_u8];
    let mut r = BinReader::new(&data);
    assert_eq!(
      r.bool(),
      Err(CodecError::InvalidValue {
        what: BOOL_FIELD,
        value: 2
      })
    );
  }

  #[test]
  fn finish_reports_trailing_bytes() {
    let data = [1_u8, 2, 3];
    let mut r = BinReader::new(&data);
    assert_eq!(r.u8(), Ok(1));
    assert_eq!(r.finish(), Err(CodecError::TrailingBytes { count: 2 }));
  }

  #[test]
  fn slices_borrow_the_input() {
    let data = [0_u8, 0, 0, 2, 7, 8];
    let mut r = BinReader::new(&data);
    let s = r.bytes(2).expect("two bytes follow the prefix");
    assert!(std::ptr::eq(s.as_ptr(), data[4..].as_ptr()));
  }
}
