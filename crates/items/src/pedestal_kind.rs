//! PedestalKind: which of the two pedestal blocks a cell holds (design
//! 6.1; R533).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The two pedestal blocks of the ritual figure (design 6.1, 6.2; R533).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PedestalKind {
  /// The ordinary pedestal: twelve of them stand on the edge.
  Ordinary,
  /// The keystone pedestal: one stands in the middle.
  Keystone,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PedestalKind {
  /// The pedestal kind of a block, or `None` for any other block.
  pub fn of_block(kind: BlockKind) -> Option<PedestalKind> {
    match kind {
      BlockKind::Pedestal => Some(PedestalKind::Ordinary),
      BlockKind::KeystonePedestal => Some(PedestalKind::Keystone),
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r533_only_the_two_pedestal_blocks_have_a_kind() {
    assert_eq!(
      PedestalKind::of_block(BlockKind::Pedestal),
      Some(PedestalKind::Ordinary)
    );
    assert_eq!(
      PedestalKind::of_block(BlockKind::KeystonePedestal),
      Some(PedestalKind::Keystone)
    );
    let stone = BlockKind::Rock(haiku_content::RockKind::Stone);
    assert_eq!(PedestalKind::of_block(stone), None);
  }
}
