//! LightLayer: one section's light, uniform until a cell differs.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::nibble_array::MAX_LIGHT;
use crate::NibbleArray;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The block or sky light of one section (architecture 4.3).
///
/// `Uniform(v)` until a write differs from `v`, then 2,048 bytes of
/// nibbles.
#[derive(Clone, Debug, PartialEq)]
pub enum LightLayer {
  /// Every cell has this level.
  Uniform(u8),
  /// One level per cell.
  Nibbles(Box<NibbleArray>),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LightLayer {
  /// The level of cell `i`.
  ///
  /// # Panics
  ///
  /// When `i` is 4,096 or more.
  pub fn get(&self, i: usize) -> u8 {
    match self {
      LightLayer::Uniform(v) => {
        assert!(i < haiku_core::SECTION_VOLUME, "cell {i} is past 4095");
        *v
      }
      LightLayer::Nibbles(n) => n.get(i),
    }
  }

  /// Sets cell `i` to `v`, leaving uniform storage when `v` differs.
  ///
  /// # Panics
  ///
  /// When `v` is above 15 or `i` is 4,096 or more.
  pub fn set(&mut self, i: usize, v: u8) {
    assert!(v <= MAX_LIGHT, "light level {v} is above 15");
    match self {
      LightLayer::Uniform(u) => {
        assert!(i < haiku_core::SECTION_VOLUME, "cell {i} is past 4095");
        if *u != v {
          let mut n = NibbleArray::filled(*u);
          n.set(i, v);
          *self = LightLayer::Nibbles(Box::new(n));
        }
      }
      LightLayer::Nibbles(n) => n.set(i, v),
    }
  }

  /// The single level of a uniform layer, `None` for nibbles.
  pub(crate) fn uniform(&self) -> Option<u8> {
    match self {
      LightLayer::Uniform(v) => Some(*v),
      LightLayer::Nibbles(_) => None,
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
  fn uniform_stays_uniform_for_equal_writes() {
    let mut l = LightLayer::Uniform(15);
    l.set(10, 15);
    assert_eq!(l, LightLayer::Uniform(15));
    assert_eq!(l.uniform(), Some(15));
  }

  #[test]
  fn a_differing_write_expands_to_nibbles() {
    let mut l = LightLayer::Uniform(15);
    l.set(10, 3);
    assert_eq!(l.uniform(), None);
    assert_eq!(l.get(10), 3);
    assert_eq!(l.get(11), 15);
  }

  #[test]
  #[should_panic(expected = "above 15")]
  fn set_panics_above_15() {
    LightLayer::Uniform(0).set(0, 16);
  }
}
