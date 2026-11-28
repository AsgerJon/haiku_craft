//! BreakContext: how a block is being broken.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The facts `World::break_block` needs about the breaker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BreakContext {
  /// The held tool is correct for the block's drops (Spec 4.1.1).
  pub tool_correct: bool,
  /// The held tool is shears (Spec 4.1.3 (L1468)).
  pub shears: bool,
  /// Whether drops and experience are produced at all (false for
  /// creative players, Spec 9.10).
  pub drop_items: bool,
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
  fn contexts_compare_by_value() {
    let a = BreakContext {
      tool_correct: true,
      shears: false,
      drop_items: true,
    };
    let b = a;
    assert_eq!(a, b);
  }
}
