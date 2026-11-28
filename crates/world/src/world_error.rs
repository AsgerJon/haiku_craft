//! WorldError: failed block reads and writes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, ChunkPos};
use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why `World::set_block` or `World::break_block` failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorldError {
  /// The chunk holding the position is not loaded.
  ChunkNotLoaded(ChunkPos),
  /// The position lies outside the height range (Spec 1.1.2).
  OutOfHeight(BlockPos),
  /// The block has hardness -1 (Spec 4.1.1 (L1443)).
  Unbreakable(BlockPos),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for WorldError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      WorldError::ChunkNotLoaded(c) => {
        write!(f, "chunk {}, {} is not loaded", c.x, c.z)
      }
      WorldError::OutOfHeight(p) => {
        write!(f, "{}, {}, {} is outside the height range", p.x, p.y, p.z)
      }
      WorldError::Unbreakable(p) => {
        write!(f, "the block at {}, {}, {} is unbreakable", p.x, p.y, p.z)
      }
    }
  }
}

impl std::error::Error for WorldError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn is_error<E: std::error::Error>(_: &E) -> bool {
    true
  }

  #[test]
  fn display_names_the_position() {
    let e = WorldError::OutOfHeight(BlockPos::new(1, 400, 3));
    assert!(is_error(&e));
    assert_eq!(e.to_string(), "1, 400, 3 is outside the height range");
    let c = WorldError::ChunkNotLoaded(ChunkPos::new(2, -1));
    assert_eq!(c.to_string(), "chunk 2, -1 is not loaded");
  }
}
