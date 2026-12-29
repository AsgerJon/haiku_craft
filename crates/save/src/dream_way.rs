//! DreamWay: how a dream of the Aether began (docs/aether_design.md, 8 and
//! 9.1; R616).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a dream began. The numbers are written to disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DreamWay {
  /// He fell asleep in a bed of the land.
  Bed = 1,
  /// He fell asleep aboard an End ship.
  Ship = 2,
  /// A command took him there.
  Command = 3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::DreamWay;

  #[test]
  fn r616_the_numbers_of_the_ways_on_disk_stay() {
    let ways = [DreamWay::Bed, DreamWay::Ship, DreamWay::Command];
    assert_eq!(ways.map(|way| way as u8), [1, 2, 3], "0 is for none");
  }
}
