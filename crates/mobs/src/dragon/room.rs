//! Room: what lies under the wings of the dragon (docs/dragon_design.md,
//! 24.1; R701).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How much room she has at one place of her way. By it she beats her wings
/// less deep, banks less and holds her tail higher near the ground, and
/// lifts her wings over what stands beside her.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Room {
  /// The blocks from her heart down to the highest ground under her wings,
  /// infinite beside the island.
  pub(crate) under: f64,
  /// Whether a tower or a ruin lies under them that reaches up to them.
  pub(crate) beside: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Room {
  /// All the room there is: the open sky.
  pub(crate) const OPEN: Room = Room {
    under: f64::INFINITY,
    beside: false,
  };

  /// The room that is left at both places.
  pub(crate) fn least(self, other: Room) -> Room {
    Room {
      under: self.under.min(other.under),
      beside: self.beside || other.beside,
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
  fn r701_of_two_places_the_one_with_less_room_counts() {
    let low = Room {
      under: 3.8,
      beside: false,
    };
    let high = Room {
      under: 40.0,
      beside: true,
    };
    let both = Room {
      under: 3.8,
      beside: true,
    };
    assert_eq!(low.least(high), both);
    assert_eq!(high.least(low), both);
    assert_eq!(low.least(Room::OPEN), low);
  }
}
