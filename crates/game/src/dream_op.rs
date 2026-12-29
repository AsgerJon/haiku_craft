//! DreamOp: one use of the command `dream` (docs/aether_design.md, 9.5;
//! R616).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a `dream` command does. A tool for tests and for the owner: it leads
/// into the dream without a sleep, and brings a changed island to a world
/// whose chunks are saved already (APPROX, R616).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DreamOp {
  /// Leads the player into the dream, from anywhere.
  Enter,
  /// Wakes him.
  Wake,
  /// Writes the plan into the loaded chunks of the dream anew and fills the
  /// containers that have no contents.
  Rebuild,
  /// Prints whether he dreams.
  Status,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
