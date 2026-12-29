//! The Well, the Well stair and its wards (design 8.2, 8.3, 8.4, R529).
//!
//! THE RULE OF A FLIGHT (R544, the owner's words: "if horizontal blocks
//! are at y == 69, and a staircase is going down to level 60, the top
//! stair is at y == 69 and the bottom at y == 61"). A flight that leads
//! from a floor whose blocks are at y = a down to a floor whose blocks
//! are at y = b has `a - b` stair blocks: the top one at y = a, in the
//! layer of the upper floor, so that the walker steps half a block down
//! onto it from the floor beside it, and one block lower to each cell
//! down to y = b + 1, the bottom one, which stands ON the lower floor.
//! Every flight and step of the plan (here, in `builder_level.rs`,
//! `builder_deep.rs` and `builder_sanctuary.rs`) obeys it; the arena
//! ramps of `builder_arena.rs` already did (a ramp stands on the floor
//! beside a one-block ledge: a = b + 1). A cell of a flight that has
//! solid under it is filled with masonry down to the lower floor.
//!
//! The stair winds in the ring `6..=9` around the Well, in straight
//! flights of one cell of fall to a cell, with a flat landing at every
//! corner. Its path goes south side first (westward), then west
//! (northward), north (eastward) and east (southward), and arrives again
//! at the south side one turn lower.
//!
//! APPROX: the design gives the Well (11 by 11), the ring (4 wide), the
//! drops (16, then 12 a turn) and that the Well is closed to the body by
//! gratings. It does not say where the gratings stand. Here the Well's
//! four sides are the outermost cells of its 11 by 11 (grate cells from
//! the deep hall's ceiling to two cells above the plaza), with one grate
//! layer across the open 9 by 9 at the floor of every level and the last
//! one in the deep hall's ceiling. A flight falls one cell to a cell, a
//! side is 4 or 3 flights long (the first turn falls 4 a side, so 16 in
//! all), the landings are the corners, with one cell more on three sides
//! (R629, `FOOT_ROOM`), and the first 8 cells of the south
//! side, and the ward of a level is a plane across the east end of that
//! landing, 4 wide and 11 high: it fills the whole channel up to the
//! floor of the turn above, since a plane of 4 would let a player who
//! places blocks walk over it. The last warded flight is the south side of
//! one more turn, 11 steps long, so that the fall of 23 from the last
//! landing to the camp is 12 for the turn and 11 for the flight.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Direction;

use crate::gatehouse_tower::GatehouseTower;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::LEVEL_DROP;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Cells of fall per side of the first turn: 4 a side, 16 in all, from
/// the plaza to the first landing (design 8.1).
const FIRST_TURN_FALL: i32 = 4;

/// Cells of fall per side of every later turn: 3 a side, 12 in all
/// (design 8.2).
const TURN_FALL: i32 = 3;

/// The height of the ward of a landing, in cells above its floor: the
/// whole channel of the stair up to the underside of the floor of the
/// turn above, which lies `LEVEL_DROP` higher, so that a player who
/// stacks blocks cannot climb over it (design 8.4, T12).
const LEVEL_WARD_HEIGHT: i32 = LEVEL_DROP - 1;

/// The height of the ward before the last flight: the cap of its alcove
/// closes the channel four cells above the floor.
const FINAL_WARD_HEIGHT: i32 = 4;

/// The height of the rails beside the last flight, in cells: too high to
/// jump over.
const RAIL_HEIGHT: i32 = 2;

/// The `y`, above the deep hall's floor, of the top stair of the last
/// flight: the floor blocks of the ring's last corner lie there (R544).
const FINAL_FLIGHT_TOP: i32 = 13;

/// The stairs of the last flight: the fall from the corner's floor
/// blocks (13 above the hall floor) to the terrace's blocks (2 above
/// it) is 11 cells, and a flight has one stair for each (R544).
const FINAL_FLIGHT_LEN: i32 = 11;

/// The free cells over a stair block of the last flight's alcove.
const ALCOVE_CLEAR: i32 = 4;

/// The flat cells between the bottom step of a flight and the corner of
/// the ring on the west, north and east side (R629): with the 4 cells of
/// the corner that is 5 free cells behind the flight. The south side has
/// none and keeps the 4 cells of its corner, since a step one cell further
/// east stands in a line of sight from a window to the front fire
/// (`builder_sight.rs`), and in the first turn before the doorway.
const FOOT_ROOM: i32 = 1;

/// The deepest fall in cells that hurts nobody. A step of the last flight
/// that lies higher over the ground of the deep hall has a rail on both
/// sides (R629).
const SAFE_FALL: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// The Well, its grate sides and layers, the ring and its turns, the
  /// wards, and the last warded flight down to the camp.
  pub(crate) fn shaft(&mut self) {
    let (g, d) = (self.g, self.deep);
    let shell = self.bx((-10, 10), (d + 13, g - 2), (-10, 10));
    self.shells.push(shell);
    let cavity = self.bx((-9, 9), (d + 14, g + 23), (-9, 9));
    self.air(cavity);
    let stair = self.bx((-9, 9), (d + 14, g - 1), (-9, 9));
    self.name_box(PlanPart::WellStair, 0, 0, stair, (0, 0));
    let tower = self.bx((-9, 9), (g, g + 23), (-9, 9));
    self.name_box(PlanPart::Gatehouse, 0, 0, tower, (g, 0));
    // The platform in the south-east corner, from which the Well stair goes
    // down and the stair of the tower goes up: it reaches under the bottom
    // stair of that one, and a lamp lies in its middle as in every corner
    // of the stair (R627).
    let edge = GatehouseTower::of(&self.site).platform_edge();
    let platform = self.bx((6, 9), (g - 1, g - 1), (edge, 9));
    self.detail(platform, StrongholdRole::Paving);
    self.detail_cell((8, g - 1, 8), StrongholdRole::Lamp);
    for turn in 0..=self.floors.len() {
      let (start, fall) = if turn == 0 {
        (g, FIRST_TURN_FALL)
      } else {
        (self.floors[turn - 1], TURN_FALL)
      };
      self.ring_turn(start, fall);
    }
    self.well();
    self.wards();
    self.final_flight();
  }

  /// One flat or stepped floor strip of the ring at `feet`: a flat
  /// strip is a floor block at `feet - 1`, a strip of steps is a stair
  /// block at `feet` (the rule of a flight, see the module doc).
  fn ring_floor(
    &mut self,
    u: (i32, i32),
    v: (i32, i32),
    feet: i32,
    facing: Option<Direction>,
  ) {
    if let Some(facing) = facing {
      let step = self.bx(u, (feet, feet), v);
      self.detail(step, StrongholdRole::Stair { facing });
      return;
    }
    let area = self.bx(u, (feet - 1, feet - 1), v);
    if feet == self.g {
      self.detail(area, StrongholdRole::Paving);
    } else {
      self.detail_warded(area);
    }
  }

  /// The floors of one turn of the ring, from the south side at `start`
  /// round to the south corner again `4 * fall` lower.
  fn ring_turn(&mut self, start: i32, fall: i32) {
    // South side, going west: u from 5 down to -5.
    self.ring_floor((fall - 5, 5), (6, 9), start, None);
    for k in 1..=fall {
      let u = fall - 5 - k;
      self.ring_floor((u, u), (6, 9), start - k, Some(Direction::West));
    }
    let s1 = start - fall;
    self.ring_floor((-9, -6), (6, 9), s1, None);
    // The other three sides are alike: a flat strip, the steps, and the
    // foot room before the next corner (R629).
    let (first, room) = (fall - 5 + FOOT_ROOM, FOOT_ROOM);
    // West side, going north: v from 5 down to -5.
    self.ring_floor((-9, -6), (first, 5), s1, None);
    for k in 1..=fall {
      let v = first - k;
      self.ring_floor((-9, -6), (v, v), s1 - k, Some(Direction::North));
    }
    let s2 = s1 - fall;
    self.ring_floor((-9, -6), (-9, room - 6), s2, None);
    // North side, going east: u from -5 up to 5.
    self.ring_floor((-5, -first), (-9, -6), s2, None);
    for k in 1..=fall {
      let u = k - first;
      self.ring_floor((u, u), (-9, -6), s2 - k, Some(Direction::East));
    }
    let s3 = s2 - fall;
    self.ring_floor((6 - room, 9), (-9, -6), s3, None);
    // East side, going south: v from -5 up to 5.
    self.ring_floor((6, 9), (-5, -first), s3, None);
    for k in 1..=fall {
      let v = k - first;
      self.ring_floor((6, 9), (v, v), s3 - k, Some(Direction::South));
    }
    let end = s3 - fall;
    self.ring_floor((6, 9), (6 - room, 9), end, None);
  }

  /// The Well: grate sides from the deep hall's ceiling up to a
  /// parapet two cells above the plaza, a grate layer at every level and
  /// the last grating in the deep hall's ceiling (design 8.2, 8.6). The
  /// rail that kept a walker from the drop beside the platform is gone: the
  /// first flight of the tower's stair stands there (R627).
  fn well(&mut self) {
    let (g, d) = (self.g, self.deep);
    let top = g + 1;
    for (u, v) in [
      ((-5, 5), (5, 5)),
      ((-5, 5), (-5, -5)),
      ((5, 5), (-4, 4)),
      ((-5, -5), (-4, 4)),
    ] {
      let wall = self.bx(u, (d + 14, top), v);
      self.detail(wall, StrongholdRole::Grate);
    }
    let last = self.bx((-5, 5), (d + 13, d + 13), (-5, 5));
    self.detail(last, StrongholdRole::Grate);
    for f in self.floors.clone() {
      let layer = self.bx((-4, 4), (f, f), (-4, 4));
      self.detail(layer, StrongholdRole::Grate);
    }
    let well = self.bx((-5, 5), (d + 13, top), (-5, 5));
    self.name_box(PlanPart::Well, 0, 0, well, (0, 0));
  }

  /// The wards of the Well stair: one across the south side before the
  /// landing of each level after the first, passing holders of the
  /// credit of the champion above, and one before the last flight
  /// (design 8.4).
  fn wards(&mut self) {
    for idx in 1..self.floors.len() {
      let (f, n) = (self.floors[idx], self.numbers[idx]);
      self.ward_plane(f, (n - 1, n), LEVEL_WARD_HEIGHT);
    }
    let last = self.numbers[self.numbers.len() - 1];
    let deep = self.deep + FINAL_FLIGHT_TOP + 1;
    self.ward_plane(deep, (last, last + 1), FINAL_WARD_HEIGHT);
  }

  /// A ward across the ring's south side at its east end, `height` cells
  /// from `feet` up, that passes holders of the credit `credit` (the
  /// first of `(credit, level)`).
  fn ward_plane(
    &mut self,
    feet: i32,
    (credit, level): (u8, u8),
    height: i32,
  ) {
    let area = self.bx((5, 5), (feet, feet + height - 1), (6, 9));
    self.detail(area, StrongholdRole::Ward { credit });
    self.name_box(PlanPart::Ward, level, credit, area, (feet, 0));
  }

  /// The last warded flight (design 8.4): the ring's last turn arrives at
  /// the south corner, whose floor blocks lie at `deep + 13`, and from
  /// there `FINAL_FLIGHT_LEN` steps run west along the south side down to
  /// the camp's terrace, whose blocks lie at `deep + 2`: by the rule of a
  /// flight (module doc) the top stair stands at `deep + 13` and the
  /// bottom one at `deep + 3`, ten cells lower, eleven stairs in all.
  /// The first four steps pass through an alcove in the deep hall's
  /// ceiling, closed above by a cap, so that the alcove opens into the
  /// deep hall only and the ward at its east end is the one way in from
  /// the ring.
  ///
  /// Below the ceiling the flight crosses the open hall. A rail of grate
  /// stands on both sides of it as far as a fall onto the apron or the
  /// terrace would hurt (R629), so that the hall stays in view.
  fn final_flight(&mut self) {
    let d = self.deep;
    for t in 0..FINAL_FLIGHT_LEN {
      let u = 5 - t;
      let y = d + FINAL_FLIGHT_TOP - t;
      let alcove = self.bx((u, u), (y + 1, y + ALCOVE_CLEAR), (6, 9));
      self.air(alcove);
      if y + ALCOVE_CLEAR >= d + FINAL_FLIGHT_TOP {
        let over = y + ALCOVE_CLEAR + 1;
        let cap = self.bx((u, u), (over, over), (6, 9));
        self.detail_warded(cap);
      }
      let step = self.bx((u, u), (y, y), (6, 9));
      let facing = Direction::West;
      self.detail(step, StrongholdRole::Stair { facing });
      // One stands at `d + 3` on the ground on both sides. In the layer of
      // the ceiling and above it the alcove has its walls.
      let feet = y + 1;
      let ceiling = d + FINAL_FLIGHT_TOP;
      if feet < ceiling && feet - (d + 3) > SAFE_FALL {
        let high = (feet + RAIL_HEIGHT - 1).min(ceiling - 1);
        for v in [5, 10] {
          let rail = self.bx((u, u), (feet, high), (v, v));
          self.detail(rail, StrongholdRole::Grate);
        }
      }
    }
    let top = d + FINAL_FLIGHT_TOP + ALCOVE_CLEAR + 1;
    let flight = self.bx((-5, 5), (d + 3, top - 1), (6, 9));
    self.name_box(PlanPart::FinalFlight, 0, 0, flight, (d + 3, 4));
    // The ledge under the last step and beyond it, so that the bottom
    // stair stands on masonry as the rule of a flight says (R544; the
    // terrace holds the cells of the stair's two back lanes).
    let ledge = self.bx((-9, -5), (d, d + 2), (6, 7));
    self.detail_warded(ledge);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
