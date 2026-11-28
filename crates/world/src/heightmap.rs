//! Heightmap: the top tracked block of each column of a chunk.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::CHUNK_WIDTH;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Columns in a chunk, 16 by 16 (Spec 1.1.3 (L73)).
const COLUMNS: usize = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// 256 tops, each the top tracked block's y + 1 or the lowest layer
/// (architecture 4.3); the column index is `lz * 16 + lx`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Heightmap {
  tops: [i16; COLUMNS],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Heightmap {
  /// Every column empty: its top at `min_y`.
  ///
  /// # Panics
  ///
  /// When `min_y` does not fit `i16`.
  pub(crate) fn new(min_y: i32) -> Heightmap {
    Heightmap {
      tops: [to_i16(min_y); COLUMNS],
    }
  }

  /// The top of column (`lx`, `lz`).
  pub(crate) fn get(&self, lx: u8, lz: u8) -> i32 {
    i32::from(self.tops[column(lx, lz)])
  }

  /// Sets the top of column (`lx`, `lz`).
  ///
  /// # Panics
  ///
  /// When `top` does not fit `i16`.
  pub(crate) fn set(&mut self, lx: u8, lz: u8, top: i32) {
    self.tops[column(lx, lz)] = to_i16(top);
  }
}

/// The column index of (`lx`, `lz`).
///
/// # Panics
///
/// When either coordinate is above 15.
fn column(lx: u8, lz: u8) -> usize {
  assert!(
    lx < CHUNK_WIDTH as u8 && lz < CHUNK_WIDTH as u8,
    "column {lx}, {lz} is outside 0..16"
  );
  usize::from(lz) * CHUNK_WIDTH as usize + usize::from(lx)
}

/// `v` as `i16`.
///
/// # Panics
///
/// When `v` does not fit.
fn to_i16(v: i32) -> i16 {
  i16::try_from(v).unwrap_or_else(|_| panic!("height {v} does not fit i16"))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn columns_are_independent() {
    let mut h = Heightmap::new(-64);
    assert_eq!(h.get(3, 4), -64);
    h.set(3, 4, 70);
    assert_eq!(h.get(3, 4), 70);
    assert_eq!(h.get(4, 3), -64);
  }

  #[test]
  #[should_panic(expected = "outside 0..16")]
  fn column_panics_past_15() {
    Heightmap::new(0).get(16, 0);
  }
}
