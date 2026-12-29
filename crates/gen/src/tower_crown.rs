//! The crown of the tower of the Gatehouse: the deck, its parapet with the
//! gaps from which one leaps, the pinnacles, and the lantern with the great
//! fire (R627).
//!
//! What stands over the deck, whose floor blocks lie at y 297 on a common
//! site and whose top row is the top layer of the world, 319:
//!
//! * A body of 1.8 stands on the deck in rows 1 and 2 over it. The ring from
//!   the parapet (ring 16) to the lantern (ring 5) is under the open sky,
//!   ten cells wide, but for the pinnacles in its corners.
//! * The parapet is one block high, with merlons. Each side has two gaps of
//!   three cells, with a brazier on each side of them and a sill of the
//!   accent before them, one cell farther out: from there one leaps.
//! * The lantern stands on four piers of 2 by 2 at the corners of the
//!   opening. Between them lie four balconies of grate, one cell out over
//!   the opening: who stands on one looks straight down the shaft to a fire
//!   of the deep hall (T5). Its arches leave 12 rows free over them.
//! * The great fire is a heap of embers and braziers, 7 cells wide in its
//!   bowl, and its last brazier stands in the top layer.
//!
//! On the highest plazas the lantern and the pinnacles are `LIFT` rows
//! lower; everything else is the same.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::RangeInclusive;

use haiku_core::Direction;

use crate::gatehouse_tower::{folded, trim, GatehouseTower, EDGE, WALL};
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cells of the last side, counted along the climb, over which the deck
/// is open: the head of the stair. Its last cell holds the top stair.
const HEAD: RangeInclusive<i32> = 6..=10;

/// How far from the middle of a side a gap of the parapet lies.
const GAP: RangeInclusive<i32> = 6..=8;

/// The ring of the rail round the opening, on the Well's own side.
const RAIL: i32 = 5;

/// The ring of the balconies' rail, inside the opening.
const BALCONY: i32 = 3;

/// The lamps in the floor of the deck, by their ring and their distance from
/// the middle of the side: with them every cell of it has light 8 or more.
const DECK_LAMPS: [(i32, i32); 3] = [(8, 0), (13, 4), (11, 11)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GatehouseTower {
  /// The cell of the deck, with `r` 0, and of all that stands `r` rows over
  /// it.
  pub(crate) fn crown(&self, u: i32, r: i32, v: i32) -> StrongholdRole {
    let (a, b) = folded(u, v);
    let climb = self.along_last(u, v);
    if r == 0 {
      return self.floor(a, b, climb);
    }
    if let Some(role) = lantern(u, v, r, self.lift) {
      return role;
    }
    if b >= EDGE - 2 && a <= EDGE {
      return pinnacle(u, v, r, self.lift);
    }
    if a >= EDGE {
      return parapet(u, v, r);
    }
    if r == 1 {
      return rail(a, b, climb);
    }
    StrongholdRole::Air
  }

  /// The cell of the deck's floor in ring `a`, `b` cells from the middle of
  /// its side and `climb` cells along the last flight.
  fn floor(&self, a: i32, b: i32, climb: Option<i32>) -> StrongholdRole {
    use StrongholdRole as R;
    if a > EDGE {
      return if a > EDGE + 1 {
        R::Air
      } else if GAP.contains(&b) {
        R::Accent
      } else if b % 4 == 0 {
        // The heads of the corbels.
        R::Brick
      } else {
        R::Air
      };
    }
    if a <= RAIL {
      return if a >= BALCONY && b <= 2 {
        R::Grate
      } else if a == RAIL || b >= RAIL - 1 {
        R::Brick
      } else {
        R::Air
      };
    }
    if a < WALL && over_head(climb) {
      let facing = self.last_way_down();
      return if climb == Some(*HEAD.end()) {
        R::Stair { facing }
      } else {
        R::Air
      };
    }
    if DECK_LAMPS.contains(&(a, b)) {
      R::Lamp
    } else if a == WALL || a == EDGE - 1 {
      // Two dark courses in the paving: over the wall, and at the parapet.
      R::Brick
    } else {
      R::Paving
    }
  }
}

/// Whether a cell that lies `climb` cells along the last flight lies over
/// the head of the stair.
fn over_head(climb: Option<i32>) -> bool {
  climb.is_some_and(|c| HEAD.contains(&c))
}

/// The rails on the deck: round the opening, with the balconies left open,
/// and round the head of the stair, by the place of the cell as in `floor`.
fn rail(a: i32, b: i32, climb: Option<i32>) -> StrongholdRole {
  let head = over_head(climb);
  let foot = climb == Some(*HEAD.start() - 1);
  if a == RAIL && (b > 1 || head || foot) {
    StrongholdRole::Brick
  } else if (a == BALCONY && b <= 2) || (a == BALCONY + 1 && b == 2) {
    StrongholdRole::Grate
  } else if (a > RAIL && a < WALL && foot) || (a == WALL && head) {
    StrongholdRole::Brick
  } else {
    StrongholdRole::Air
  }
}

/// The cell of the parapet, `r` rows over the floor, in the ring `EDGE` or
/// farther out.
fn parapet(u: i32, v: i32, r: i32) -> StrongholdRole {
  use StrongholdRole as R;
  let (a, b) = folded(u, v);
  if a > EDGE {
    // A buttress in the middle of each side.
    return match r {
      1 if a == EDGE + 1 && b == 0 => R::Brick,
      2 if a == EDGE + 1 && b == 0 => trim(u, v, false),
      _ => R::Air,
    };
  }
  if GAP.contains(&b) {
    return R::Air;
  }
  let post = b == *GAP.start() - 1 || b == *GAP.end() + 1;
  let high = match b {
    _ if post => 3,
    0 | 2 | 3 | 11 | 12 => 2,
    _ => 1,
  };
  if r <= high {
    R::Brick
  } else if post && r == high + 1 {
    R::Fire
  } else {
    R::Air
  }
}

/// The cell of the pinnacle on a corner, `r` rows over the floor: a base, a
/// shaft like a cross, a weathering, and a brazier on a stem of embers. The
/// four are what one sees of the fires from the ground near the tower.
fn pinnacle(u: i32, v: i32, r: i32, lift: i32) -> StrongholdRole {
  use StrongholdRole as R;
  let (du, dv) = (u.abs() - (EDGE - 1), v.abs() - (EDGE - 1));
  let middle = du == 0 && dv == 0;
  if r <= 3 || (r <= 6 + lift && (du == 0 || dv == 0)) {
    return R::Brick;
  }
  match r - lift {
    7 if !middle => {
      let facing = if du != 0 {
        if (u > 0) == (du > 0) {
          Direction::West
        } else {
          Direction::East
        }
      } else if (v > 0) == (dv > 0) {
        Direction::North
      } else {
        Direction::South
      };
      R::Trim {
        facing,
        hanging: false,
      }
    }
    7 => R::Brick,
    8 | 9 if middle => R::Ember,
    10 if middle => R::Fire,
    _ => R::Air,
  }
}

/// The cell of the lantern over the opening and of its fire, `r` rows over
/// the floor, or `None` where it has none.
fn lantern(u: i32, v: i32, r: i32, lift: i32) -> Option<StrongholdRole> {
  use StrongholdRole as R;
  let (a, b) = folded(u, v);
  if a > RAIL + 1 {
    return None;
  }
  if a == RAIL && b == RAIL && r == 2 {
    return Some(R::Lamp);
  }
  let pier = a <= RAIL && b >= RAIL - 1;
  if pier && r <= 8 + lift {
    return Some(R::Brick);
  }
  let between = a == RAIL || a == RAIL - 1;
  let role = match r - lift {
    // The arches between the piers.
    6 if between && b == 3 => R::Brick,
    7 if between && b >= 2 => R::Brick,
    8 if between && b >= 1 => R::Brick,
    8 if between => trim(u, v, true),
    // The cornice, and the cross that carries the bowl.
    9 if a > RAIL => trim(u, v, true),
    9 if a >= 4 => R::Brick,
    10 if a == RAIL => trim(u, v, false),
    10 if a < RAIL && (a >= 3 || b == 0) => R::Brick,
    // The bowl and the fire.
    11 if a == 3 => trim(u, v, true),
    // Who looks up from the plaza sees embers through the cross.
    11 if a <= 1 => R::Ember,
    11 if a < 3 => R::Paving,
    12 if a == 3 => R::Brick,
    12 | 13 if a < 3 => R::Ember,
    13 if a == 3 && b % 3 == 0 => R::Fire,
    14 if a <= 1 => R::Ember,
    14 if a == 2 => R::Fire,
    15 if a == 0 => R::Ember,
    15 if a == 1 => R::Fire,
    16 if a == 0 => R::Fire,
    _ => return None,
  };
  Some(role)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{lantern, parapet, pinnacle};
  use crate::stronghold_role::StrongholdRole;

  #[test]
  fn r627_the_last_brazier_of_the_great_fire_is_alone_in_its_row() {
    for lift in [0, 6] {
      let row = 16 + lift;
      let mut fires = 0;
      for u in -18..=18 {
        for v in -18..=18 {
          match lantern(u, v, row, lift) {
            Some(StrongholdRole::Fire) => fires += 1,
            Some(other) => panic!("{other:?} at {u}, {v}"),
            None => {}
          }
          assert_eq!(lantern(u, v, row + 1, lift), None);
          assert_eq!(pinnacle(u, v, row, lift), StrongholdRole::Air);
          assert_eq!(parapet(u, v, row), StrongholdRole::Air);
        }
      }
      assert_eq!(fires, 1);
    }
  }
}
