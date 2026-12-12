//! The deep hall, the camp, the dais, the closed shrine and the stair
//! from the last reward room (design 8.2, 13.1; R529).
//!
//! APPROX: the design gives the hall (33 by 33 by 13), the camp (33 by 9,
//! 3 up), the dais (9 by 9, 3 high, steps on four sides), a closed shrine
//! on the dais with a fire before it, and a stair that arrives at the
//! camp. Here the steps are three rows on each side (R544: one stair for
//! each of the three cells of rise, the top one in the layer of the
//! dais's top blocks), the shrine is
//! 7 by 5 outside with an upright Nether portal of 3 by 3 cells (frame
//! extending along x, no corners), the single fire of the design is four
//! fires, one on the dais edge on each side (the one on the front side
//! is the one before the shrine), so that a window on any side can see
//! one, and the stair from the last reward room is 3 wide.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Axis, Direction};

use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::point_kind::PointKind;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the side of the deep hall: 33 by 33 (design 13.1).
const HALL_HALF: i32 = 16;

/// The free height of the deep hall: 13 (design 13.1).
const HALL_CLEAR: i32 = 13;

/// The height of the camp terrace and of the dais above the hall floor:
/// 3 (design 8.2, 13.1).
const RISE: i32 = 3;

/// The beds of the camp, as their `u` (design 13.1: at least 4).
const CAMP_BEDS: [i32; 4] = [-14, -12, -10, -8];

/// The provision chests of the camp, as their `u` (design 13.1).
const CAMP_CHESTS: [i32; 2] = [8, 10];

/// The place number of the camp among the staging places (design 10.1).
const CAMP_PLACE: u8 = 5;

/// The cells of the tunnel between the door plane and the landing: `u`
/// 1 to 10 (R544).
const TUNNEL_RUN: i32 = 10;

/// The free cells over a stair block of the tunnel.
const TUNNEL_CLEAR: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// The deep hall with its camp, dais, shrine, fires, and the stair
  /// from the last reward room.
  pub(crate) fn deep_hall(&mut self) {
    let d = self.deep;
    let h = HALL_HALF;
    let hall = self.bx((-h, h), (d, d + HALL_CLEAR - 1), (-h, h));
    self.shell(hall);
    self.air(hall);
    self.name_box(PlanPart::DeepHall, 0, 0, hall, (d, HALL_CLEAR));
    let terrace = self.bx((-h, h), (d, d + RISE - 1), (8, h));
    self.detail_warded(terrace);
    let camp = self.bx((-h, h), (d + RISE, d + HALL_CLEAR - 1), (8, h));
    self.name_box(PlanPart::Camp, 0, 0, camp, (d + RISE, 10));
    self.dais();
    self.shrine();
    self.camp_furniture();
    self.tunnel();
  }

  /// The dais of 9 by 9 and 3 high under the Well, with steps on its four
  /// sides, and the four fires on its edge (design 13.1).
  fn dais(&mut self) {
    let d = self.deep;
    let dais = self.bx((-4, 4), (d, d + RISE - 1), (-4, 4));
    self.detail_warded(dais);
    // The accent rims the dais: the outer ring of its top (design 14.1).
    for (u, v) in [
      ((-4, 4), (4, 4)),
      ((-4, 4), (-4, -4)),
      ((-4, -4), (-3, 3)),
      ((4, 4), (-3, 3)),
    ] {
      let rim = self.bx(u, (d + RISE - 1, d + RISE - 1), v);
      self.detail(rim, StrongholdRole::Accent);
    }
    self.name_box(PlanPart::Dais, 0, 0, dais, (d + RISE, 0));
    // The flight on each side (R544, the rule of a flight in
    // `builder_shaft.rs`): the dais's top blocks lie at `d + RISE - 1`
    // and the hall's floor blocks under `d`, so three stairs stand at
    // `d + 2`, `d + 1` and `d`, in the rings 5, 6 and 7 from the axis,
    // with masonry under each down to the floor.
    for k in 0..RISE {
      let ring = 5 + k;
      let y = d + RISE - 1 - k;
      for (u, v, facing) in [
        ((-4, 4), (ring, ring), Direction::South),
        ((-4, 4), (-ring, -ring), Direction::North),
        ((ring, ring), (-4, 4), Direction::East),
        ((-ring, -ring), (-4, 4), Direction::West),
      ] {
        if y > d {
          let under = self.bx(u, (d, y - 1), v);
          self.detail_warded(under);
        }
        let step = self.bx(u, (y, y), v);
        self.detail(step, StrongholdRole::Stair { facing });
      }
    }
    // Slot 0 is the front (south), then west, back (north) and east.
    // R544: the front fire stands three cells west of the middle of the
    // edge. The last flight (design 8.4) runs along the front, over the
    // ring's south side, and its stairs now lie one cell higher (the
    // rule of a flight): the line from the front window of the last
    // level to a fire at the middle of the edge grazes the stair at
    // `u` 0, and a line may not meet a stair (`builder_sight.rs`). West
    // of the middle the stairs lie lower and the line clears them.
    for (slot, (u, v)) in
      [(-3, 4), (-4, 0), (0, -4), (4, 0)].into_iter().enumerate()
    {
      self.detail_cell((u, d + RISE, v), StrongholdRole::Fire);
      let slot = u8::try_from(slot).expect("four fires fit u8");
      self.name_point(PointKind::Fire, (0, slot), (u, d + RISE, v));
    }
  }

  /// The closed shrine on the dais, with an upright Nether portal in it
  /// (design 13.1, 13.2). The portal's frame extends along x.
  fn shrine(&mut self) {
    let d = self.deep;
    let top = d + RISE;
    let walls = self.bx((-3, 3), (top, top + 4), (-2, 2));
    self.detail(walls, StrongholdRole::ShrineWall);
    // The accent marks the shrine at its four corner posts: a post
    // touches the inside only at an edge, so the walls stay closed
    // (design 14.1; R541).
    for (u, v) in [(-3, -2), (-3, 2), (3, -2), (3, 2)] {
      let post = self.bx((u, u), (top, top + 4), (v, v));
      self.detail(post, StrongholdRole::Accent);
    }
    self.name_box(PlanPart::Shrine, 0, 0, walls, (top, 0));
    let inside = self.bx((-2, 2), (top, top + 3), (-1, 1));
    self.detail(inside, StrongholdRole::Air);
    for (u, y) in [(-1, top - 1), (0, top - 1), (1, top - 1)] {
      self.frame_cell(u, y);
    }
    for u in -1..=1 {
      self.frame_cell(u, top + 3);
    }
    for y in top..=top + 2 {
      self.frame_cell(-2, y);
      self.frame_cell(2, y);
    }
    for y in top..=top + 2 {
      for u in -1..=1 {
        let role = StrongholdRole::Portal { axis: Axis::X };
        self.detail_cell((u, y, 0), role);
        self.name_point(PointKind::PortalCell, (0, 0), (u, y, 0));
      }
    }
    self.name_point(PointKind::DeepArrival, (0, 0), (0, top, 1));
  }

  /// One frame cell of the shrine's portal at `(u, y)` on its plane.
  fn frame_cell(&mut self, u: i32, y: i32) {
    self.detail_cell((u, y, 0), StrongholdRole::PortalFrame);
    self.name_point(PointKind::PortalFrame, (0, 0), (u, y, 0));
  }

  /// The camp's beds and provision chests along its front wall (design
  /// 13.1: at least 4 beds and 2 chests).
  fn camp_furniture(&mut self) {
    let top = self.deep + RISE;
    for (i, &u) in CAMP_BEDS.iter().enumerate() {
      let slot = u8::try_from(i).expect("a few beds fit u8");
      let facing = Direction::South;
      self.detail_cell((u, top, 16), StrongholdRole::BedHead { facing });
      self.detail_cell((u, top, 15), StrongholdRole::BedFoot { facing });
      self.name_point(PointKind::BedHead, (CAMP_PLACE, slot), (u, top, 16));
      self.name_point(PointKind::BedFoot, (CAMP_PLACE, slot), (u, top, 15));
    }
    for (i, &u) in CAMP_CHESTS.iter().enumerate() {
      let slot = u8::try_from(i).expect("a few chests fit u8");
      let place = CAMP_PLACE;
      let chest = StrongholdRole::ProvisionChest { place };
      self.detail_cell((u, top, 16), chest);
      let at = (u, top, 16);
      self.name_point(PointKind::ProvisionChest, (place, slot), at);
    }
  }

  /// The longer stair from the last reward room down to the camp: it runs
  /// west through the solid under the last staging hall, outside the
  /// deep hall's footprint, and turns north through the hall's front wall
  /// onto the camp (design 8.1 step 6).
  ///
  /// By the rule of a flight (`builder_shaft.rs`) the stair of the reward
  /// room, the step in the door plane and the cells of the tunnel are one
  /// flight from the reward room's floor blocks (`deep + 16` on the last
  /// level) down to the landing's blocks (`deep + 2`): stair blocks at
  /// `deep + 16` down to `deep + 3`, one for each cell from `u` 14 to 1.
  /// Here are the cells from the door plane (`u` 11) to the landing.
  fn tunnel(&mut self) {
    let d = self.deep;
    for u in 1..=TUNNEL_RUN {
      let y = d + 2 + u;
      let run = self.bx((u, u), (y + 1, y + TUNNEL_CLEAR), (18, 20));
      self.shell(run);
      self.air(run);
      let step = self.bx((u, u), (y, y), (18, 20));
      self.detail(
        step,
        StrongholdRole::Stair {
          facing: Direction::West,
        },
      );
    }
    // The first step stands in the door plane of the reward room.
    let door_y = d + 2 + TUNNEL_RUN + 1;
    let door_step = self.bx((11, 11), (door_y, door_y), (18, 20));
    self.detail(
      door_step,
      StrongholdRole::Stair {
        facing: Direction::West,
      },
    );
    let landing = self.bx((-2, 0), (d + 3, d + 6), (18, 20));
    self.shell(landing);
    self.air(landing);
    let gate = self.bx((-2, 0), (d + 3, d + 6), (17, 17));
    self.air(gate);
    self.name_box(PlanPart::Door, 0, 3, gate, (d + 3, 0));
    let top = d + 2 + TUNNEL_RUN + TUNNEL_CLEAR;
    let whole = self.bx((-2, TUNNEL_RUN), (d + 3, top), (18, 20));
    self.name_box(PlanPart::Tunnel, 0, 0, whole, (d + 3, 4));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
