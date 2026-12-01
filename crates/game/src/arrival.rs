//! Arrival: a portal trip waiting for its destination chunks (Spec 1.3.5,
//! 1.3.6, R249, R392).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, BlockPos};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a portal trip does once its destination chunks are `Full` (R392).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Landing {
  /// A Nether Portal: the nearest known portal that still stands, or a new
  /// one built at the target (Spec 1.3.5).
  NetherPortal,
  /// An End Portal into the End: the arrival platform is built at the
  /// fixed point and the player lands on it (Spec 1.3.6, R392).
  EndPlatform,
  /// An End Portal out of the End: the player lands at the world spawn
  /// point. APPROX: the player's own respawn point is not read (a gap).
  Spawn,
}

/// A portal trip after the dimension changed and before the player stands
/// where it lands.
///
/// The destination chunks load first. Then, for a Nether trip, the nearest
/// known portal is checked; a portal that no longer stands is dropped and
/// the next one is tried. With none left, a new portal is built at
/// `target` (Spec 1.3.5). The End trips land at a fixed point (Spec 1.3.6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Arrival {
  /// The scaled position in the new dimension (Spec 1.3.5 (L156)), or the
  /// fixed point or spawn point of an End trip.
  pub(crate) target: BlockPos,
  /// The axis of the portal the player left, for a new portal.
  pub(crate) axis: Axis,
  /// Known portals within the search radius, nearest first, as the
  /// corners of their openings (Spec 1.3.5 (L157)).
  pub(crate) candidates: Vec<BlockPos>,
  /// What the trip does on landing (R392).
  pub(crate) landing: Landing,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Arrival {
  /// Where the player waits and the chunks load around: the nearest
  /// known portal, or the target when none is left.
  pub(crate) fn focus(&self) -> BlockPos {
    match self.candidates.first() {
      Some(&nearest) => nearest,
      // No known portal is left: a new one is built at the target.
      None => self.target,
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
  fn r249_the_focus_is_the_nearest_portal_then_the_target() {
    let mut a = Arrival {
      target: BlockPos::new(100, 70, 100),
      axis: Axis::X,
      candidates: vec![BlockPos::new(96, 64, 101)],
      landing: Landing::NetherPortal,
    };
    assert_eq!(a.focus(), BlockPos::new(96, 64, 101));
    a.candidates.clear();
    assert_eq!(a.focus(), BlockPos::new(100, 70, 100));
  }

  #[test]
  fn r392_an_end_trip_waits_at_its_fixed_point() {
    let a = Arrival {
      target: BlockPos::new(100, 50, 0),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::EndPlatform,
    };
    assert_eq!(a.focus(), BlockPos::new(100, 50, 0));
    assert_ne!(a.landing, Landing::Spawn);
  }
}
