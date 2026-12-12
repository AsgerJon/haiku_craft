//! SummonError: why a mob could not be summoned at a position.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::error::Error;
use std::fmt::{self, Display, Formatter};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a summon was refused (L3333).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SummonError {
  /// The body would overlap a solid block.
  Obstructed,
  /// The chunk under the feet is not loaded.
  ChunkNotLoaded,
  /// The feet lie outside the dimension's height range.
  OutOfWorld,
  /// A hostile creature may not appear by natural spawning or
  /// reinforcement in this cell (stronghold design 10.1, R532).
  NoSpawnZone,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Display for SummonError {
  fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
    let text = match self {
      SummonError::Obstructed => "the body is obstructed",
      SummonError::ChunkNotLoaded => "the chunk at the feet is not loaded",
      SummonError::OutOfWorld => "the feet are outside the world",
      SummonError::NoSpawnZone => "no hostile creature may appear here",
    };
    f.write_str(text)
  }
}

impl Error for SummonError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn summon_error_messages_are_distinct() {
    let texts = [
      SummonError::Obstructed.to_string(),
      SummonError::ChunkNotLoaded.to_string(),
      SummonError::OutOfWorld.to_string(),
      SummonError::NoSpawnZone.to_string(),
    ];
    assert_ne!(texts[0], texts[1]);
    assert_ne!(texts[1], texts[2]);
    assert_ne!(texts[0], texts[2]);
    assert_ne!(texts[3], texts[0]);
    assert_ne!(texts[3], texts[1]);
    assert_ne!(texts[3], texts[2]);
  }

  #[test]
  fn summon_error_is_a_std_error() {
    let boxed: Box<dyn Error> = Box::new(SummonError::OutOfWorld);
    assert_eq!(boxed.to_string(), "the feet are outside the world");
  }
}
