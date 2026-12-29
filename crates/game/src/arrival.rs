//! Arrival: a portal trip waiting for its destination chunks (Spec 1.3.5,
//! 1.3.6, R249, R392), the way into the dream of the Aether and home from
//! it (R616, R618), and the ways to the stage of the dragon and to the
//! harbour under it (R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, BlockPos};
use haiku_gen::AetherPlan;

use crate::portal_link::PortalLink;
use crate::wake_at::WakeAt;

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
  /// An End Portal out of the End: the player lands beside his bed or
  /// respawn anchor, in its dimension, and at the world spawn point when
  /// he has no respawn point (design 13.5, R539).
  Spawn,
  /// A portal of a stronghold, paired with one other by the design: the
  /// player lands on the fixed arrival point of the link, facing out of
  /// the portal, whatever lies near; no portal is searched or built
  /// (stronghold design 13.3, R538).
  Paired(PortalLink),
  /// The way into the dream: he wakes in the bed of its house
  /// (docs/aether_design.md, 8.2; R616). A death and a change of dimension
  /// drop it.
  Dream,
  /// The way home from the dream: he wakes at this place. The flag says
  /// that the dream began aboard an End ship (docs/aether_design.md, 8.4;
  /// R618). A death drops it. A change of dimension keeps it: only a
  /// landing whose place is gone makes one with it, on the way to the next.
  Wake(WakeAt, bool),
  /// An End Portal into the End while the dragon lives: the arrival on the
  /// stage, high over the harbour (docs/dragon_design.md, 4.4; R640).
  Stage,
  /// An End Portal into the End once she is gone, and the gate of the stage
  /// that leads down: the harbour, before its gate (4.4; R640).
  Quay,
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
  /// fixed point or spawn point of an End trip, or the place beside the bed
  /// in the house of the dream, or the one where he wakes at home (R618).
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
  /// The way into the dream, which ends beside the bed of its house
  /// (docs/aether_design.md, 8.2 and 9.2; R618).
  pub(crate) fn into_the_dream() -> Arrival {
    Arrival {
      target: AetherPlan.bedside(),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Dream,
    }
  }

  /// The way home from the dream to `at`, in a world whose spawn is
  /// `spawn`. The dream began aboard an End ship when `by_ship` says so
  /// (docs/aether_design.md, 8.4 and 8.5; R618).
  pub(crate) fn home(
    at: WakeAt,
    spawn: BlockPos,
    by_ship: bool,
  ) -> Arrival {
    let target = match at {
      WakeAt::Home(_, pos) => pos,
      WakeAt::WorldSpawn => spawn,
    };
    Arrival {
      target,
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Wake(at, by_ship),
    }
  }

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
  fn r538_a_paired_trip_waits_at_its_arrival_point() {
    use haiku_core::{DimensionId, Direction};
    let link = PortalLink {
      to: DimensionId::Nether,
      arrival: BlockPos::new(40, 130, 90),
      facing: Direction::North,
    };
    let a = Arrival {
      target: link.arrival,
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Paired(link),
    };
    assert_eq!(a.focus(), BlockPos::new(40, 130, 90));
    assert_ne!(a.landing, Landing::NetherPortal, "no portal is searched");
  }

  #[test]
  fn r618_the_way_home_waits_at_the_place_where_he_wakes() {
    use haiku_core::DimensionId;
    let (bed, spawn) = (BlockPos::new(40, 70, 9), BlockPos::new(0, 64, 0));
    let at = WakeAt::Home(DimensionId::Overworld, bed);
    let way = Arrival::home(at, spawn, true);
    assert_eq!(way.focus(), bed);
    assert_eq!(way.landing, Landing::Wake(at, true));
    let way = Arrival::home(WakeAt::WorldSpawn, spawn, false);
    assert_eq!(way.focus(), spawn);
    assert_eq!(way.landing, Landing::Wake(WakeAt::WorldSpawn, false));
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
