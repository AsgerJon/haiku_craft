//! The space at the ends of the flights (R629).
//!
//! THE ENDS OF A FLIGHT, by the owner's words ("you gotta have space at
//! the end of the stairs. Not just have the last stair and then a wall").
//! The figures are ours (APPROX):
//!
//! 1. Before the first and behind the last step at least 5 cells are free
//!    in every lane. The plan has 4 where the building leaves no more (the
//!    corners of the Well stair) and 3 only where a landing leads straight
//!    on through a door or a gate in the line of the flight.
//! 2. Beside the lanes too, where one can walk past the end of a flight,
//!    the passage is at least 3 cells deep.
//! 3. Nothing stands in that space.
//! 4. Where a fall from a step to the side would hurt, a wall or a rail
//!    stands beside it.
//!
//! The builders lay the floors out by it (`builder_level.rs`,
//! `builder_deep.rs`, `builder_shaft.rs`, `builder_sanctuary.rs`), and the
//! relief keeps its pilasters out of the cells named here. The rule itself
//! is measured by `tests/r629_flights.rs`, on every flight of the plan,
//! with each exception and its reason.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_core::BlockPos;

use crate::plan_builder::PlanBuilder;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The free cells before and behind a flight in each of its lanes (R629,
/// APPROX).
const AHEAD: i32 = 5;

/// The free cells of a passage beside the end of a flight (R629, APPROX).
const BESIDE: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// The foot cells on every step that the table holds now, and those of
  /// the space at both ends of each lane: `AHEAD` cells in the lane itself
  /// and `BESIDE` in the lane on either side of it, as far as the cells
  /// are open.
  ///
  /// Every stair is taken for an end of its flight. One in the middle has
  /// a stair behind it, and the cells before it lie in the air over the
  /// steps below, so it adds no cell that a column stands on.
  pub(crate) fn flight_space(&self) -> HashSet<BlockPos> {
    let mut space = HashSet::new();
    for p in self.grid.area().cells() {
      let Some(StrongholdRole::Stair { facing }) = self.grid.get(p) else {
        continue;
      };
      let on_it = p.add(0, 1, 0);
      space.insert(on_it);
      for (from, way) in [(p, facing), (on_it, facing.opposite())] {
        let (dx, _, dz) = way.offset();
        for (side, deep) in [(-1, BESIDE), (0, AHEAD), (1, BESIDE)] {
          for k in 1..=deep {
            let at = from.add(dx * k + dz * side, 0, dz * k + dx * side);
            if self.grid.get(at) != Some(StrongholdRole::Air) {
              break;
            }
            space.insert(at);
          }
        }
      }
    }
    space
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
