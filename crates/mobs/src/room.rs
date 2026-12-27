//! Room: how well a place is closed off from the outside (villager document,
//! 16.1, Shelter; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a villager knows about the space in which a place lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Room {
  /// It is no shelter: a way without a door leads out under the sky, or the
  /// space is too large to tell.
  Open,
  /// It is a shelter: roofed, with "every way out ... closed by walls or
  /// closed doors".
  Safe,
  /// It is closed like a shelter, and something that the villager fears is
  /// in it.
  Invaded,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
