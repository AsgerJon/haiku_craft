//! NoContainers: the reading source of a world with no block entities
//! (R364). Every container reads as nothing, so a comparator behind one
//! takes the power of the block behind it, which a container never gives.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ContainerFullness;
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A `ContainerFullness` that reads no container at any position (R364).
/// It is for a tick in a world with no block entities, such as the world
/// tests.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoContainers;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ContainerFullness for NoContainers {
  fn fullness(&self, _pos: BlockPos) -> Option<u8> {
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r364_no_containers_reads_nothing_at_any_position() {
    let none = NoContainers;
    assert_eq!(none.fullness(BlockPos::new(0, 64, 0)), None);
    assert_eq!(none.fullness(BlockPos::new(-5, 0, 9)), None);
  }
}
