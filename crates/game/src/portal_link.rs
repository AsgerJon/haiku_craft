//! PortalLink: where a portal of a stronghold leads (stronghold design
//! 13.3, R538).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The other end of one of the two paired portals: the Nether portal of
/// the deep hall and the Nether portal of the sanctuary (design 13.3).
///
/// The pairing is fixed by the plan of the site and consults neither the
/// registry of portals nor the host game's search for a nearby portal,
/// and no portal is created at either end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PortalLink {
  /// The dimension the portal leads to.
  pub to: DimensionId,
  /// The cell the traveller stands in on arrival, feet level.
  pub arrival: BlockPos,
  /// The way he faces: out of the portal.
  pub facing: Direction,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PortalLink {
  /// The yaw of a player who faces `facing`, in degrees (South 0, West
  /// 90, North 180, East 270; architecture 4.4).
  ///
  /// # Panics
  ///
  /// When `facing` is up or down.
  pub fn yaw(&self) -> f32 {
    match self.facing {
      Direction::South => 0.0,
      Direction::West => 90.0,
      Direction::North => 180.0,
      Direction::East => 270.0,
      other => panic!("{other:?} is not a horizontal facing"),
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
  fn r538_a_facing_gives_the_yaw_that_looks_that_way() {
    for d in Direction::HORIZONTAL {
      let link = PortalLink {
        to: DimensionId::Nether,
        arrival: BlockPos::new(0, 0, 0),
        facing: d,
      };
      assert_eq!(Direction::from_yaw(link.yaw()), d);
    }
  }
}
