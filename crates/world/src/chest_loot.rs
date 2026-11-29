//! ChestLoot: which loot table fills a chest that generation placed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The loot a chest placed by generation holds, named by its structure
/// (Spec 3.14.4, L1372).
///
/// Generation cannot roll loot, since the loot tables live above the
/// generator. It records the name here, and the session fills the chest
/// once the chunk finishes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChestLoot {
  /// The igloo chest: 2 to 8 picks and one Golden Apple (Spec 3.14.4,
  /// L1372).
  Igloo,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
