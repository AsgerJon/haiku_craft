//! The inside of the tower of the Gatehouse: the open shaft and the stair
//! that winds up it from the plaza to the deck (R627).
//!
//! The stair goes on where the Well stair ends, in the same ring `6..=9`
//! and with the same turn: from the platform on the plaza north along the
//! east wall, then west, south and east. It obeys the rule of a flight
//! (R544, `builder_shaft.rs`):
//!
//! * A flight from floor blocks at `y = b` up to floor blocks at `y = a` has
//!   `a - b` stair blocks. The bottom one stands on the lower floor, at
//!   `y = b + 1`, and the top one lies in the layer of the upper floor.
//! * Each side of the tower holds one flight of 6 to 11 stairs, 4 wide. All
//!   flights of a tower have the same number of stairs or one more. The
//!   cells of the side that need no stair lie flat before the first one.
//! * The corners between the flights are flat, 4 by 4. So four cells are
//!   free behind the last stair of a flight and at least four before the
//!   first, and no flight ends at a wall.
//! * A whole turn lies between a stair and the one over it, 36 rows or
//!   more. Only the deck comes nearer: it is open over the last five stairs,
//!   so that four cells are free over every one.
//!
//! A flight has a soffit of stair blocks turned upside down under it, and on
//! its inner side a parapet, two blocks over the stair: the lower one has a
//! lamp in every third cell, and the upper one is a grate, through which
//! one looks down the shaft. One block would not do: who comes down stands
//! half a block over the next stair for a moment, and from there it is a
//! step of half a block onto the parapet, and then into the shaft. The
//! middle, 9 by 9, stays open from the deck to the Well.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

use crate::gatehouse_tower::{folded, GatehouseTower};
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cells of one side of the ring between two corners, and so the most
/// stairs of a flight.
const SIDE: i32 = 11;

/// The ring of the parapet, which stands on the Well's own side.
const PARAPET: i32 = 5;

/// The ring in which the lamp of a corner lies on both axes: its middle.
const CORNER_LAMP: i32 = 8;

/// The way down of the flights of each side: the east side is climbed to the
/// north, the north side to the west, and so on round.
const DOWN: [Direction; 4] = [
  Direction::South,
  Direction::East,
  Direction::North,
  Direction::West,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GatehouseTower {
  /// The fewest flights that climb `rise` rows.
  pub(crate) fn flights_for(rise: i32) -> i32 {
    (rise + SIDE - 1) / SIDE
  }

  /// The number of flights from the plaza to the deck. Flight `i`, from 0,
  /// lies on the east side of the tower when `i % 4` is 0, then on the
  /// north, the west and the south side.
  pub fn flights(&self) -> i32 {
    self.flights
  }

  /// The level of the feet on the floor from which flight `i` climbs, and
  /// for `i` equal to `flights` that on the deck.
  pub fn feet_of(&self, i: i32) -> i32 {
    self.g + (self.deck() + 1 - self.g) * i / self.flights
  }

  /// The local `v` of the northern edge of the platform on the plaza: the
  /// floor before the first flight and under its bottom stair.
  pub(crate) fn platform_edge(&self) -> i32 {
    PARAPET - self.flat_before(0)
  }

  /// The way down of the last flight.
  pub(crate) fn last_way_down(&self) -> Direction {
    way_down(self.flights - 1)
  }

  /// How far along the last flight the cell `(u, v)` lies, in cells of its
  /// side from 0 to 10, or `None` beside it.
  pub(crate) fn along_last(&self, u: i32, v: i32) -> Option<i32> {
    along(self.flights - 1, u, v).map(|(_, p)| p)
  }

  /// The flat cells of a side before the first stair of flight `i`.
  fn flat_before(&self, i: i32) -> i32 {
    SIDE - (self.feet_of(i + 1) - self.feet_of(i))
  }

  /// The cell within the walls, under the deck.
  pub(crate) fn inside(&self, u: i32, y: i32, v: i32) -> StrongholdRole {
    use StrongholdRole as R;
    let (a, b) = folded(u, v);
    if a < PARAPET {
      return R::Air;
    }
    if a == PARAPET && y <= self.g + 1 {
      // The parapet of the Well's mouth (design 7.1).
      return R::Grate;
    }
    // The flight that climbs through this layer, and with it the one before
    // and the one after, whose floors and parapets may reach into it.
    let rise = self.deck() + 1 - self.g;
    let near = (y - self.g) * self.flights / rise;
    for i in (near - 1).max(0)..(near + 2).min(self.flights) {
      let (low, high) = (self.feet_of(i), self.feet_of(i + 1));
      if corner_after(i, u, v) && y == high - 1 {
        let lamp = a == CORNER_LAMP && b == CORNER_LAMP;
        return if lamp { R::Lamp } else { R::Paving };
      }
      let Some((n, p)) = along(i, u, v) else {
        continue;
      };
      let flat = self.flat_before(i);
      let stair = p >= flat;
      // The layer of the stair, or of the floor before the first one.
      let tread = if stair { low + p - flat } else { low - 1 };
      let facing = way_down(i);
      if n == PARAPET {
        if (tread - 1..=tread + 1).contains(&y) {
          let lamp = y == tread + 1 && p % 3 == 1;
          return if lamp { R::Lamp } else { R::Brick };
        }
        if y == tread + 2 {
          return R::Grate;
        }
      } else if y == tread {
        return if stair { R::Stair { facing } } else { R::Paving };
      } else if stair && y == tread - 1 {
        // The bottom stair stands on masonry, the others on the soffit.
        let soffit = R::Trim {
          facing,
          hanging: true,
        };
        return if p == flat { R::Brick } else { soffit };
      }
    }
    R::Air
  }
}

/// The way down of flight `i`.
fn way_down(i: i32) -> Direction {
  DOWN[usize::try_from(i % 4).expect("flights count from 0")]
}

/// Where the cell `(u, v)` lies beside flight `i`: its ring, and how far
/// along the climb it is, 0 to 10. `None` when it is not on the middle of
/// that side, or lies within the parapet.
fn along(i: i32, u: i32, v: i32) -> Option<(i32, i32)> {
  let (n, p) = match i % 4 {
    0 => (u, PARAPET - v),
    1 => (-v, PARAPET - u),
    2 => (-u, PARAPET + v),
    _ => (v, PARAPET + u),
  };
  (n >= PARAPET && (0..SIDE).contains(&p)).then_some((n, p))
}

/// Whether the cell `(u, v)` lies in the corner to which flight `i` leads.
fn corner_after(i: i32, u: i32, v: i32) -> bool {
  let (one, other) = match i % 4 {
    0 => (u, -v),
    1 => (-u, -v),
    2 => (-u, v),
    _ => (u, v),
  };
  one > PARAPET && other > PARAPET
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::SIDE;
  use crate::gatehouse_tower::GatehouseTower;
  use crate::stronghold_role::StrongholdRole;
  use crate::stronghold_site::StrongholdSite;
  use haiku_core::{BlockPos, Direction};

  /// The tower over a plaza at `g`, with its axis at the origin.
  fn tower(g: i32) -> GatehouseTower {
    GatehouseTower::of(&StrongholdSite::new(1, 0, (0, 0), g))
  }

  #[test]
  fn r627_the_flights_share_the_climb_evenly_at_every_height() {
    for g in 9..=295 {
      let t = tower(g);
      assert_eq!(t.feet_of(0), g);
      assert_eq!(t.feet_of(t.flights()), t.deck() + 1);
      let steps: Vec<i32> = (0..t.flights())
        .map(|i| t.feet_of(i + 1) - t.feet_of(i))
        .collect();
      let most = *steps.iter().max().expect("a flight");
      let least = *steps.iter().min().expect("a flight");
      assert!(most <= SIDE && most - least <= 1, "g {g}: {steps:?}");
      assert!(least >= 6, "g {g}: {steps:?}");
    }
  }

  #[test]
  fn r627_the_first_flight_goes_north_from_the_platform() {
    // At g 64 the climb is 234 rows in 22 flights: 10 stairs in the first.
    let t = tower(64);
    assert_eq!(t.feet_of(1), 74);
    assert_eq!(t.platform_edge(), 4);
    let facing = Direction::South;
    let role = |u: i32, y: i32, v: i32| t.role_at(BlockPos::new(u, y, v));
    for lane in 6..=9 {
      assert_eq!(role(lane, 64, 5), Some(StrongholdRole::Air), "flat");
      for k in 0..10 {
        let step = role(lane, 64 + k, 4 - k);
        assert_eq!(step, Some(StrongholdRole::Stair { facing }), "{k}");
      }
      assert_eq!(role(lane, 73, -6), Some(StrongholdRole::Paving));
    }
  }
}
