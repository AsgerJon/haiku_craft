//! What one cell is to a piston push or pull (Spec 5.9.2; R309).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a cell is to a piston push or pull (Spec 5.9.2; R309).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cell {
  /// Air, or any cell with nothing in it.
  Empty,
  /// A block that a push destroys and drops (L2266, L1471).
  Pop,
  /// A block that moves with the push or the pull.
  Move,
  /// An immovable block, which stops the push or the pull (L2265).
  Stop,
  /// The piston's own cell, which is never moved.
  Own,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r309_the_cell_roles_are_distinct() {
    assert_ne!(Cell::Empty, Cell::Pop);
    assert_ne!(Cell::Move, Cell::Stop);
    assert_ne!(Cell::Stop, Cell::Own);
  }
}
