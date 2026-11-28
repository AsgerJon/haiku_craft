//! BrokenBlock: what breaking a block produced.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, ItemDrop};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The result of `World::break_block`.
#[derive(Clone, Debug, PartialEq)]
pub struct BrokenBlock {
  /// The state that was broken.
  pub old: BlockStateId,
  /// The items it dropped (Spec 4.1.3); empty under creative play or
  /// with the block drops rule off.
  pub drops: Vec<ItemDrop>,
  /// The experience it released (Spec 4.4.4).
  pub xp: u32,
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
  fn broken_blocks_compare_by_value() {
    let a = BrokenBlock {
      old: BlockStateId::AIR,
      drops: Vec::new(),
      xp: 0,
    };
    assert_eq!(a.clone(), a);
  }
}
