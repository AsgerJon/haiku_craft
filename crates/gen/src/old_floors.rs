//! OldFloors: where one stood in the rooms of a stronghold before R629 laid
//! them anew.
//!
//! The generator writes none of these floors. They are kept as a mark of
//! the land that was written with the old plan (`hall_mend.rs`): where one
//! stood then and masonry stands today, a free cell tells the older land.
//!
//! What the old plan had, in the coordinates of `builder_level.rs`:
//!
//! * back left and back right the steps filled the room from wall to wall
//!   and ended one cell before the far wall, in the reward room at the wall
//!   itself, and front left they lay 2 cells nearer the gate;
//! * the steps of the dais stood against the dais on its four sides, on
//!   the floor of the deep hall;
//! * the steps of the sanctuary went round the whole plinth, in the rings
//!   17 and 18 from its axis, and those of the End portal's dais stood
//!   against that dais.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Direction};

use crate::stronghold_site::SANCTUARY_BASE_Y;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The steps of a flight in a room and on the dais.
const STEPS: i32 = 3;

/// The cells of a corner room less one, along `u` and along `v`.
const ROOM_SPAN: i32 = 14;

/// The four corner rooms of a level, in the order of the route, the reward
/// room last.
const ROOMS: [OldRoom; 4] = [
  ((-26, 12), -17, 1, Direction::North),
  ((-26, -26), -15, 4, Direction::East),
  ((12, -26), -15, 7, Direction::South),
  ((12, 12), -14, 10, Direction::West),
];

/// Half the width of the dais, and of the End portal's dais.
const DAIS_HALF: i32 = 4;

/// How far from the axis the ground round the dais was laid anew, and up to
/// which `v`, the cell before the terrace.
const HALL_REACH: (i32, i32) = (11, 7);

/// Half the side of the sanctuary's floor.
const FLOOR_HALF: i32 = 16;

/// How far from the axis of the sanctuary the forecourt reaches with its
/// steps, and the apron of the dais with its.
const COURT_REACH: (i32, i32) = (21, 8);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A corner room of the old plan: the low corner of its floor as `(u, v)`,
/// the place of its top step along the way down, how far the layer of that
/// step lies under the feet in the staging hall, and the way down.
type OldRoom = ((i32, i32), i32, i32, Direction);

/// A cell where one stood, and the way down of the step under it, or `None`
/// on a flat floor.
pub(crate) type OldFoot = (BlockPos, Option<Direction>);

/// The floors of the old plan round one axis (R629). It holds no table:
/// every answer is worked out.
pub(crate) struct OldFloors {
  /// The x and z of the axis of the stronghold, or of the sanctuary.
  axis: (i32, i32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OldFloors {
  /// The floors round `axis`: the axis of the stronghold for its rooms, that
  /// of the sanctuary for `sanctuary`.
  pub(crate) fn round(axis: (i32, i32)) -> OldFloors {
    OldFloors { axis }
  }

  /// The cell at local `u`, absolute `y` and local `v`.
  fn at(&self, u: i32, y: i32, v: i32) -> BlockPos {
    BlockPos::new(self.axis.0 + u, y, self.axis.1 + v)
  }

  /// The floor of the corner room `room` (0 front left, 1 back left, 2 back
  /// right, 3 the reward room) of the level whose staging hall has its feet
  /// at `f`: one cell for each of its 225 columns.
  pub(crate) fn room(&self, f: i32, room: usize) -> Vec<OldFoot> {
    let ((u0, v0), start, drop, down) = ROOMS[room];
    let (du, _, dv) = down.offset();
    let mut out = Vec::new();
    for v in v0..=v0 + ROOM_SPAN {
      for u in u0..=u0 + ROOM_SPAN {
        // Level before the first step, then one lower a cell, and level
        // again from the cell behind the last one.
        let k = u * du + v * dv - start;
        let feet = f - drop + 1 - k.clamp(0, STEPS);
        let step = (0..STEPS).contains(&k).then_some(down);
        out.push((self.at(u, feet, v), step));
      }
    }
    out
  }

  /// The ground round the dais, in the deep hall with its floor at `d`,
  /// without the ledge under the last flight of the Well stair, which has
  /// stayed.
  pub(crate) fn hall(&self, d: i32) -> Vec<OldFoot> {
    let (side, front) = HALL_REACH;
    let mut out = Vec::new();
    for v in -side..=front {
      for u in -side..=side {
        let ring = u.abs().max(v.abs());
        let step = step_at(u, v, ring - DAIS_HALF);
        let ledge = (-9..=-5).contains(&u) && v > 5 && step.is_none();
        if ring <= DAIS_HALF || ledge {
          continue;
        }
        let up = match step {
          Some(_) => DAIS_HALF + STEPS + 1 - ring,
          None => 0,
        };
        out.push((self.at(u, d + up, v), step));
      }
    }
    out
  }

  /// The ground before the front of the sanctuary, where the forecourt lies
  /// now, and its floor round the End portal's dais.
  pub(crate) fn sanctuary(&self) -> Vec<OldFoot> {
    let base = SANCTUARY_BASE_Y;
    let (court, apron) = COURT_REACH;
    let mut out = Vec::new();
    for u in -FLOOR_HALF..=FLOOR_HALF {
      for v in FLOOR_HALF + 1..=court {
        let up = (FLOOR_HALF + STEPS - v).max(0);
        let step = (up > 0).then_some(Direction::South);
        out.push((self.at(u, base + up, v), step));
      }
    }
    for v in -apron..=apron {
      for u in -apron..=apron {
        let ring = u.abs().max(v.abs());
        // A column of the roof stands in each corner of the ring 8.
        let column = u.abs() == apron && v.abs() == apron;
        if ring > DAIS_HALF && !column {
          // One step, against the dais, on the floor two cells up.
          let step = step_at(u, v, ring - DAIS_HALF)
            .filter(|_| ring == DAIS_HALF + 1);
          let up = 2 + i32::from(step.is_some());
          out.push((self.at(u, base + up, v), step));
        }
      }
    }
    out
  }
}

/// The way down of the step at `(u, v)`, `row` cells from a dais of
/// `DAIS_HALF`, when it lies in a lane of one of the four sides and in the
/// first `STEPS` rows.
fn step_at(u: i32, v: i32, row: i32) -> Option<Direction> {
  let lane = u.abs().min(v.abs()) <= DAIS_HALF;
  if !lane || !(1..=STEPS).contains(&row) {
    return None;
  }
  Some(match (u.abs() > v.abs(), u > 0, v > 0) {
    (true, true, _) => Direction::East,
    (true, false, _) => Direction::West,
    (false, _, true) => Direction::South,
    (false, _, false) => Direction::North,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{OldFloors, OldFoot};
  use haiku_core::{BlockPos, Direction};

  /// The steps among `floor`.
  fn steps(floor: &[OldFoot]) -> usize {
    floor.iter().filter(|(_, step)| step.is_some()).count()
  }

  #[test]
  fn r629_the_old_floors_have_the_steps_that_the_old_plan_had() {
    let old = OldFloors::round((100, -200));
    for room in 0..4 {
      let floor = old.room(54, room);
      assert_eq!(floor.len(), 15 * 15, "room {room}");
      assert_eq!(steps(&floor), 3 * 15, "3 rows of steps in {room}");
    }
    assert_eq!(steps(&old.hall(-20)), 4 * 27, "4 sides of 3 rows of 9");
    // The front of the plinth, and the four sides of the dais.
    assert_eq!(steps(&old.sanctuary()), 2 * 33 + 4 * 9);
  }

  #[test]
  fn r629_the_old_steps_stand_where_the_owners_world_has_them() {
    // Read in the owner's world, with the staging hall's floor at f: the
    // reward stair fell from f - 9 to the door, its last step in the cell
    // before that, and the dais had its steps against it.
    let old = OldFloors::round((0, 0));
    let f = 54;
    let west = Some(Direction::West);
    let reward = old.room(f, 3);
    assert!(reward.contains(&(BlockPos::new(15, f - 9, 12), None)));
    assert!(reward.contains(&(BlockPos::new(14, f - 9, 12), west)));
    assert!(reward.contains(&(BlockPos::new(12, f - 11, 26), west)));
    let left = old.room(f, 0);
    let north = Some(Direction::North);
    assert!(left.contains(&(BlockPos::new(-26, f, 17), north)));
    assert!(left.contains(&(BlockPos::new(-12, f - 3, 14), None)));
    let hall = old.hall(-20);
    assert!(hall.contains(&(BlockPos::new(-5, -17, 0), west)));
    assert!(hall.contains(&(BlockPos::new(-7, -19, 4), west)));
    assert!(hall.contains(&(BlockPos::new(-8, -20, 0), None)));
  }
}
