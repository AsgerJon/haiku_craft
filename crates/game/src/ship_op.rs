//! ShipOp: one sub-command of `ship` (docs/end_ship_design.md, 9; R600).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a `ship` command does with the great End ship that is nearest to
/// the player (R600). A tool for tests and for the owner: it reaches a ship
/// without the way over the void, and brings a changed plan to a ship whose
/// chunks are saved already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipOp {
  /// Sets the player on her deck, behind the gate, looking in.
  Board,
  /// Writes the plan into her loaded chunks anew and fills the containers
  /// that have no contents.
  Rebuild,
  /// Prints her id, her mooring, her heading and what she does.
  Status,
  /// Starts the awakening.
  Wake,
  /// Puts her this many ticks into her voyage.
  Sail(u32),
  /// Ends the voyage, so that she lies at her pier again.
  Home,
  /// Sets the player into the house at the harbour, as after the sleep.
  House,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
