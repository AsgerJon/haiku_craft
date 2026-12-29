//! PlaceError: why a block could not be placed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The refusal reasons of `World::place_block`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlaceError {
  /// The target cell holds a block that placement may not overwrite.
  NotReplaceable,
  /// The block cannot stand there (no support, wrong ground).
  CannotSurvive,
  /// An entity box overlaps the new block's collision shape.
  Obstructed,
  /// The target lies outside the height range (Spec 1.1.2).
  OutOfHeight,
  /// The target chunk is not loaded.
  ChunkNotLoaded,
  /// The target lies in a ward, where nobody builds (R602).
  Warded,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for PlaceError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    let text = match self {
      PlaceError::NotReplaceable => "the target block cannot be replaced",
      PlaceError::CannotSurvive => "the block cannot stand there",
      PlaceError::Obstructed => "an entity is in the way",
      PlaceError::OutOfHeight => "the target is outside the height range",
      PlaceError::ChunkNotLoaded => "the target chunk is not loaded",
      PlaceError::Warded => "nobody builds in a warded place",
    };
    f.write_str(text)
  }
}

impl std::error::Error for PlaceError {}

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
  fn display_and_error() {
    assert!(is_error(&PlaceError::Obstructed));
    assert_eq!(
      PlaceError::OutOfHeight.to_string(),
      "the target is outside the height range"
    );
  }
}
