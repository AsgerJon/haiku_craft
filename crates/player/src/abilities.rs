//! Abilities: per-mode permissions (Spec 9.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the player may do, set from the game mode (Spec 9.10 (L4166)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Abilities {
  /// Whether flight may be switched on (L4168).
  pub may_fly: bool,
  /// Whether the player is flying now.
  pub flying: bool,
  /// Whether blocks break at once (L4169).
  pub instabuild: bool,
  /// Whether damage is refused (L4170).
  pub invulnerable: bool,
  /// Whether blocks may be placed and broken (L4171).
  pub may_build: bool,
  /// Whether items cost nothing (L4172).
  pub infinite_materials: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
