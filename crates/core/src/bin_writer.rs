//! BinWriter: a big-endian binary writer.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The byte written for `true`; `false` is 0.
///
/// Architecture section 3.1 lists `bool` among the `BinWriter` writes,
/// and section 7 makes the codec our own layout (R3) without naming a
/// bool encoding, so 1 and 0 are our own format choice.
pub(crate) const TRUE_BYTE: u8 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A growing byte buffer written in big-endian order.
///
/// Numbers are fixed width; `bytes` and `str` write a `u32` length
/// prefix first (architecture section 7).
#[derive(Clone, Debug, PartialEq)]
pub struct BinWriter {
  /// The bytes written so far.
  buf: Vec<u8>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BinWriter {
  /// An empty writer.
  pub fn new() -> BinWriter {
    BinWriter { buf: Vec::new() }
  }

  /// The number of bytes written.
  pub fn len(&self) -> usize {
    self.buf.len()
  }

  /// Whether nothing has been written, `len() == 0`.
  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// The bytes written, consuming the writer.
  pub fn into_bytes(self) -> Vec<u8> {
    self.buf
  }

  /// Write one byte.
  pub fn u8(&mut self, v: u8) {
    self.buf.push(v);
  }

  /// Write a `u16`, big-endian.
  pub fn u16(&mut self, v: u16) {
    self.buf.extend_from_slice(&v.to_be_bytes());
  }

  /// Write a `u32`, big-endian.
  pub fn u32(&mut self, v: u32) {
    self.buf.extend_from_slice(&v.to_be_bytes());
  }

  /// Write a `u64`, big-endian.
  pub fn u64(&mut self, v: u64) {
    self.buf.extend_from_slice(&v.to_be_bytes());
  }

  /// Write an `i32`, big-endian two's complement.
  pub fn i32(&mut self, v: i32) {
    self.buf.extend_from_slice(&v.to_be_bytes());
  }

  /// Write an `i64`, big-endian two's complement.
  pub fn i64(&mut self, v: i64) {
    self.buf.extend_from_slice(&v.to_be_bytes());
  }

  /// Write an `f32` as its IEEE 754 bits, big-endian.
  pub fn f32(&mut self, v: f32) {
    self.u32(v.to_bits());
  }

  /// Write an `f64` as its IEEE 754 bits, big-endian.
  pub fn f64(&mut self, v: f64) {
    self.u64(v.to_bits());
  }

  /// Write a `bool` as one byte, 1 or 0.
  pub fn bool(&mut self, v: bool) {
    self.u8(if v { TRUE_BYTE } else { 0 });
  }

  /// Write a `u32` length prefix, then the bytes.
  ///
  /// # Panics
  ///
  /// When `v` is longer than `u32::MAX` bytes.
  pub fn bytes(&mut self, v: &[u8]) {
    let len = u32::try_from(v.len())
      .expect("BinWriter::bytes needs at most u32::MAX bytes");
    self.u32(len);
    self.raw(v);
  }

  /// Write a `u32` byte length prefix, then the UTF-8 bytes.
  ///
  /// # Panics
  ///
  /// When `v` is longer than `u32::MAX` bytes.
  pub fn str(&mut self, v: &str) {
    self.bytes(v.as_bytes());
  }

  /// Write the bytes with no prefix.
  pub fn raw(&mut self, v: &[u8]) {
    self.buf.extend_from_slice(v);
  }
}

impl Default for BinWriter {
  fn default() -> BinWriter {
    BinWriter::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn numbers_are_big_endian() {
    let mut w = BinWriter::new();
    w.u16(0x0102);
    w.u32(0x0304_0506);
    w.i32(-1);
    w.u64(0x0708_090A_0B0C_0D0E);
    w.i64(-2);
    assert_eq!(
      w.into_bytes(),
      vec![
        1, 2, 3, 4, 5, 6, 0xFF, 0xFF, 0xFF, 0xFF, 7, 8, 9, 10, 11, 12, 13,
        14, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE,
      ]
    );
  }

  #[test]
  fn floats_write_their_bits() {
    let mut w = BinWriter::new();
    w.f32(1.0);
    w.f64(-2.0);
    assert_eq!(
      w.into_bytes(),
      vec![0x3F, 0x80, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0]
    );
  }

  #[test]
  fn bool_is_one_byte() {
    let mut w = BinWriter::new();
    w.bool(true);
    w.bool(false);
    assert_eq!(w.into_bytes(), vec![1, 0]);
  }

  #[test]
  fn bytes_and_str_carry_a_u32_prefix_and_raw_does_not() {
    let mut w = BinWriter::new();
    w.bytes(&[9, 8]);
    w.str("hi");
    w.raw(&[7]);
    assert_eq!(
      w.into_bytes(),
      vec![0, 0, 0, 2, 9, 8, 0, 0, 0, 2, b'h', b'i', 7]
    );
  }

  #[test]
  fn len_and_is_empty() {
    let mut w = BinWriter::default();
    assert!(w.is_empty());
    assert_eq!(w.len(), 0);
    w.u8(5);
    w.u16(6);
    assert!(!w.is_empty());
    assert_eq!(w.len(), 3);
    assert_eq!(w, {
      let mut v = BinWriter::new();
      v.raw(&[5, 0, 6]);
      v
    });
  }
}
