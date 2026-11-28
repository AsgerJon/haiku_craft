//! BlockId: the registration index of a block.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The index of a block in the `BlockRegistry` (architecture 4.2).
///
/// Ids follow registration order, so they are not stable across builds
/// and never reach disk; disk and commands use block names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockId(pub u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockId {
  /// Air, always registered first (architecture 4.1).
  pub const AIR: BlockId = BlockId(0);

  /// The id as an index into registry tables.
  pub fn index(self) -> usize {
    usize::from(self.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn air_is_block_zero() {
    assert_eq!(BlockId::AIR.index(), 0);
  }
}
