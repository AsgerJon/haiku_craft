//! BlockStateId: one global id per block state.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block together with one value for each of its properties.
///
/// Each block owns the contiguous range `first_state .. first_state +
/// state_count` (architecture 4.1). State 0 is air, so zeroed memory is
/// an empty world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlockStateId(pub u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BlockStateId {
  /// The only state of air (architecture 4.1).
  pub const AIR: BlockStateId = BlockStateId(0);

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
  fn air_is_state_zero() {
    assert_eq!(BlockStateId::AIR.index(), 0);
  }
}
