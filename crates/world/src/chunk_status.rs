//! ChunkStatus: how far a chunk has come (architecture 4.6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The lifecycle stage of a chunk (architecture 4.6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChunkStatus {
  /// Shaped terrain, any thread.
  Terrain,
  /// Its own features are placed.
  Decorated,
  /// All eight neighbours are decorated; lit, populated, ticked, and
  /// drawn.
  Full,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChunkStatus {
  /// The stored value: Terrain 0, Decorated 1, Full 2.
  pub(crate) fn index(self) -> u8 {
    match self {
      ChunkStatus::Terrain => 0,
      ChunkStatus::Decorated => 1,
      ChunkStatus::Full => 2,
    }
  }

  /// The status stored as `i`, or `None` above 2.
  pub(crate) fn from_index(i: u8) -> Option<ChunkStatus> {
    match i {
      0 => Some(ChunkStatus::Terrain),
      1 => Some(ChunkStatus::Decorated),
      2 => Some(ChunkStatus::Full),
      _ => None,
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
  fn from_index_inverts_index() {
    for s in [
      ChunkStatus::Terrain,
      ChunkStatus::Decorated,
      ChunkStatus::Full,
    ] {
      assert_eq!(ChunkStatus::from_index(s.index()), Some(s));
    }
    assert_eq!(ChunkStatus::from_index(3), None);
  }
}
