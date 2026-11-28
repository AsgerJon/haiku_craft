//! HurtOutcome: what one hit did to a player (Spec 10.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of `Player::hurt`.
///
/// The reductions run in the order of Spec 10.2.3: armor (step A),
/// the Resistance effect (step B), enchantment protection (step C),
/// then absorption (step D), which takes what is left of the hit before
/// health does. `dealt` is the health removed after all of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HurtOutcome {
  /// Health points removed by the hit, after every reduction.
  pub dealt: f32,
  /// Whether a raised shield absorbed part or all of the hit.
  pub blocked: bool,
  /// Whether the hit left the player dead.
  pub killed: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
