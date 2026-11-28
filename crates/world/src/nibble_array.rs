//! NibbleArray: 4,096 values of 0 to 15 packed two per byte.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::SECTION_VOLUME;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Bytes in a nibble array: two values per byte (architecture 4.3).
pub(crate) const NIBBLE_BYTES: usize = SECTION_VOLUME / 2;

/// The largest light level (Spec 1.7.1 (L289)).
pub(crate) const MAX_LIGHT: u8 = 15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One light level per section cell; the low nibble of each byte holds
/// the even index (architecture 4.3).
#[derive(Clone, Debug, PartialEq)]
pub struct NibbleArray(pub [u8; NIBBLE_BYTES]);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NibbleArray {
  /// Every cell at `v`.
  ///
  /// # Panics
  ///
  /// When `v` is above 15.
  pub(crate) fn filled(v: u8) -> NibbleArray {
    assert!(v <= MAX_LIGHT, "nibble value {v} is above 15");
    NibbleArray([v | (v << 4); NIBBLE_BYTES])
  }

  /// The value of cell `i`.
  ///
  /// # Panics
  ///
  /// When `i` is 4,096 or more.
  pub fn get(&self, i: usize) -> u8 {
    let b = self.0[i / 2];
    if i.is_multiple_of(2) {
      b & 0x0F
    } else {
      b >> 4
    }
  }

  /// Sets cell `i` to `v`.
  ///
  /// # Panics
  ///
  /// When `v` is above 15 or `i` is 4,096 or more.
  pub fn set(&mut self, i: usize, v: u8) {
    assert!(v <= MAX_LIGHT, "nibble value {v} is above 15");
    let b = &mut self.0[i / 2];
    if i.is_multiple_of(2) {
      *b = (*b & 0xF0) | v;
    } else {
      *b = (*b & 0x0F) | (v << 4);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn low_nibble_holds_the_even_index() {
    let mut n = NibbleArray([0; 2048]);
    n.set(0, 3);
    n.set(1, 12);
    assert_eq!(n.0[0], 0xC3);
    assert_eq!(n.get(0), 3);
    assert_eq!(n.get(1), 12);
  }

  #[test]
  fn every_cell_holds_its_own_value() {
    let mut n = NibbleArray::filled(0);
    for i in 0..SECTION_VOLUME {
      n.set(i, (i % 16) as u8);
    }
    for i in 0..SECTION_VOLUME {
      assert_eq!(n.get(i), (i % 16) as u8);
    }
    assert_eq!(NibbleArray::filled(15).get(4095), 15);
  }

  #[test]
  #[should_panic(expected = "above 15")]
  fn set_panics_above_15() {
    NibbleArray::filled(0).set(0, 16);
  }
}
