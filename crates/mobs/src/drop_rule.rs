//! DropRule: what a walker does about a step that leads nowhere back (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How the rules for a step (`StepRules`) treat a one-way step: a drop of 2
/// or 3 cells, or another one that nothing leads back from (villager
/// document, 16.1 and 16.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DropRule {
  /// It is not taken. A forbidden step counts as a wall.
  Never,
  /// It is taken where the landing is no trap, which `TrapMemory` knows
  /// (16.2, rule 2).
  Checked,
  /// It is taken wherever it leads, as the game's own villagers do.
  Free,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
