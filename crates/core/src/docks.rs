//! The docks: the part of the End in which the End ships keep their blocks.
//!
//! No land is made there. A ship is seen where her drift puts her (`Drift`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{Vec3, CHUNK_WIDTH};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far east of the place where a moored ship is seen her blocks lie, in
/// blocks: a whole number of chunks and of region files (APPROX).
pub const DOCKS_SHIFT: i32 = 1 << 22;

/// The first x of the docks, in blocks. No land is made from here on, and no
/// ship is moored beyond the negative of it (APPROX).
pub const DOCKS_FROM: i32 = 1 << 21;

/// The first chunk column along x of the docks.
pub const DOCKS_FROM_CHUNK: i32 = DOCKS_FROM / CHUNK_WIDTH;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the point `at` of the End lies in the docks. It means nothing in
/// the other dimensions, whose land goes on there.
pub fn in_docks(at: Vec3) -> bool {
  at.x >= f64::from(DOCKS_FROM)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{ChunkPos, HORIZONTAL_LIMIT};

  #[test]
  fn r602_the_docks_lie_whole_chunks_and_region_files_away() {
    // A region file holds 32 by 32 chunks.
    assert_eq!(DOCKS_SHIFT % (32 * CHUNK_WIDTH), 0);
    assert_eq!(DOCKS_FROM % (32 * CHUNK_WIDTH), 0);
    let first = ChunkPos::new(DOCKS_FROM_CHUNK, 0);
    assert_eq!(first.min_block_x(), DOCKS_FROM);
  }

  #[test]
  fn r602_every_mooring_has_its_docks_inside_the_world() {
    // A ship is moored between -DOCKS_FROM and DOCKS_FROM.
    assert_eq!(DOCKS_SHIFT - DOCKS_FROM, DOCKS_FROM, "the western one");
    const { assert!(DOCKS_FROM + DOCKS_SHIFT < HORIZONTAL_LIMIT) };
  }

  #[test]
  fn r602_the_docks_begin_at_their_first_block() {
    let from = f64::from(DOCKS_FROM);
    assert!(in_docks(Vec3::new(from, 70.0, -4000.0)));
    assert!(!in_docks(Vec3::new(from - 0.001, 70.0, 0.0)));
    assert!(!in_docks(Vec3::new(-from, 70.0, 0.0)));
  }
}
