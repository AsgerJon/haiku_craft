//! BreakContext: how a block is being broken.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ToolKind;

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
  /// The family of the held tool, `None` for a hand or any other item
  /// (R675).
  pub tool: Option<ToolKind>,
  /// The held tool has Silk Touch (Spec 4.1.3 (L1466); R675).
  pub silk_touch: bool,
  /// The level of Fortune on the held tool, 0 without it (Spec 4.1.3
  /// (L1467); R675).
  pub fortune: u8,
  /// Whether drops and experience are produced at all (false for
  /// creative players, Spec 9.10).
  pub drop_items: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BreakContext {
  /// The break of a bare hand that is enough for the block and leaves its
  /// drops. Other breaks name what differs and take the rest from here, so
  /// a plain one says nothing of enchantments (R675).
  pub const BARE: BreakContext = BreakContext {
    tool_correct: true,
    shears: false,
    tool: None,
    silk_touch: false,
    fortune: 0,
    drop_items: true,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn contexts_compare_by_value() {
    let a = BreakContext::BARE;
    let b = a;
    assert_eq!(a, b);
    let silk = BreakContext {
      silk_touch: true,
      ..a
    };
    assert_ne!(a, silk);
  }
}
