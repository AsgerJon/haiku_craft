//! StrongholdOp: one sub-command of `stronghold` (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a `stronghold` command does to the record of the stronghold the
/// player is in or nearest to (R532). A tool for tests and for the
/// owner; `level` is 1 to 5 and `arena` is 0 first rank, 1 second rank,
/// 2 champion, or `None` for all three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrongholdOp {
  /// Grants the credit of one arena, or of all three, of a level.
  Credit {
    /// The level, 1 to 5.
    level: u8,
    /// The arena, or `None` for all three.
    arena: Option<u8>,
  },
  /// Takes the credit of one arena, or of all three, of a level away.
  Uncredit {
    /// The level, 1 to 5.
    level: u8,
    /// The arena, or `None` for all three.
    arena: Option<u8>,
  },
  /// Reveals the portal of the deep hall.
  Reveal,
  /// Makes a fresh kit due at every provision place.
  Renew,
  /// Clears the whole record of the stronghold.
  Reset,
  /// Prints the record of the stronghold.
  Status,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
