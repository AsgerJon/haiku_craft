//! MooshroomUse: what the use of an item on a mooshroom did (stew document,
//! 6.2; R596).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What `EntityStore::use_on_mooshroom` did (stew document, 6.2; R596).
/// The use is taken in each case, so the item does nothing else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MooshroomUse {
  /// A brown one ate the flower, and remembers its effect.
  AteFlower,
  /// It remembers a flower already. The new one is kept, and it smokes.
  RefusedFlower,
  /// It filled the bowl with mushroom stew.
  GaveMushroomStew,
  /// It filled the bowl with the stew of the flower that it remembered.
  GaveSuspiciousStew,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
