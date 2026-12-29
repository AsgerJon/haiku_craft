//! The sanctuary on the Nether roof (design 13.3, 13.4; R529).
//!
//! Local `u` east, `v` south from the sanctuary axis, absolute `y`. The
//! bedrock roof of the Nether is the layer y 127, so the building stands
//! on y 128 and up. The front is south, like the stronghold's.
//!
//! APPROX: the design gives the floor (33 by 33), the roof on columns and
//! open sides, the arrival portal at the front with a straight aisle,
//! beside it 4 anchors and 2 chests, the End portal on a dais at the
//! centre (12 frames, 3 by 3 opening, corners empty, no eyes, lava under
//! the opening behind a rim) and 8 spawners 24 cells out in 3 by 3 by 3
//! shells. It gives no heights. Here the plinth is 2 cells high, the
//! roof is 9 cells above the floor and 2 thick, 16 columns carry it, the
//! dais is 2 cells high with a step on each side, and the pit is 2 deep.
//!
//! THE ENDS OF THE FLIGHTS (R629, see `builder_level.rs`): 5 free cells in
//! every lane before and behind the steps. So
//!
//! * the steps of the plinth lie between the columns and not before them,
//!   where a cheek of the plinth's height closes the flight;
//! * at the front the portal, the anchors and the chests stand 2 cells from
//!   the edge, so the plinth reaches 3 cells further there, as a forecourt
//!   in the open, and its steps lie at the edge of that;
//! * in the west there are none behind the anchors, where the staging area
//!   lies at the edge;
//! * an apron of the dais's height lies round the End portal's dais, since
//!   the frames stand 2 cells from its edge.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use haiku_core::{Axis, Direction};

use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::point_kind::PointKind;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::SANCTUARY_BASE_Y;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half the side of the raised floor: 33 by 33 (design 13.4).
const FLOOR_HALF: i32 = 16;

/// The height of the plinth in cells: its top blocks lie at `base + 1`
/// (R544).
const PLINTH: i32 = 2;

/// The layer of the floor's top cells, which a walker stands on: the
/// plinth is two cells high, so the feet stand at the base plus two.
const FEET: i32 = SANCTUARY_BASE_Y + PLINTH;

/// The free height under the roof (APPROX: the spec gives no height).
const CLEAR: i32 = 9;

/// The roof's thickness (APPROX).
const ROOF: i32 = 2;

/// The columns that carry the roof, as `u` and as `v` (APPROX: 16
/// columns on a grid of 8, leaving the aisle and the centre free).
const COLUMNS: [i32; 4] = [-16, -8, 8, 16];

/// The `v` of the arrival portal at the front.
const PORTAL_V: i32 = 14;

/// The `u` of the respawn anchors beside the arrival portal (design
/// 13.4: at least 4).
const ANCHOR_COLUMNS: [i32; 4] = [-14, -12, -10, -8];

/// The `u` of the provision chests beside the arrival portal (design
/// 13.4: 2).
const CHEST_COLUMNS: [i32; 2] = [-6, -5];

/// The cells that the plinth reaches further at the front (R629).
const FORECOURT: i32 = 3;

/// The lanes between the columns of one side, from the west or the north
/// end: the flights of the plinth lie in them (R629).
const BAYS: [(i32, i32); 3] = [(-15, -9), (-7, 7), (9, 15)];

/// Half the width of the End portal's dais (design 13.4).
const DAIS_HALF: i32 = 4;

/// Half the width of the apron round that dais: the frames stand 2 cells
/// from the axis, so 5 cells are free before the step at its edge (R629).
const APRON_HALF: i32 = 7;

/// The place number of the sanctuary among the staging places.
const SANCTUARY_PLACE: u8 = 6;

/// The radius, in cells from the axis, of the ring of spawners: the
/// building's edge is 16 out, and the ring stands 24 further (design
/// 13.4). APPROX: the ring is a circle, so with eight spawners every
/// chord is 30.6 cells and a walker crossing the ring is always within
/// 16 cells of one, a spawner's usual range.
const RING_RADIUS: f64 = 40.0;

/// The number of spawners of the ring (design 13.4).
const SPAWNERS: usize = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// The whole sanctuary: floor, steps, columns, roof, arrival portal,
  /// staging area, End portal on its dais, and the ring of spawners.
  pub(crate) fn sanctuary_building(&mut self) {
    let base = SANCTUARY_BASE_Y;
    let f = FLOOR_HALF;
    let plinth = self.bx((-f, f), (base, base + PLINTH - 1), (-f, f));
    self.fill_warded(plinth);
    let court = self.bx((-f, f), (base, FEET - 1), (f + 1, f + FORECOURT));
    self.fill_warded(court);
    self.plinth_flight(Direction::South, f + FORECOURT + 1, &BAYS);
    self.plinth_flight(Direction::North, f + 1, &BAYS);
    self.plinth_flight(Direction::East, f + 1, &BAYS);
    // None in the last bay of the west, behind the anchors.
    self.plinth_flight(Direction::West, f + 1, &BAYS[..2]);
    for &u in &COLUMNS {
      for &v in &COLUMNS {
        let column = self.bx((u, u), (FEET, FEET + CLEAR - 1), (v, v));
        self.fill_warded(column);
      }
    }
    let roof = self.bx(
      (-f - 1, f + 1),
      (FEET + CLEAR, FEET + CLEAR + ROOF - 1),
      (-f - 1, f + 1),
    );
    self.fill_warded(roof);
    let inside = self.bx((-f, f), (FEET, FEET + CLEAR - 1), (-f, f));
    self.name_box(PlanPart::Sanctuary, 0, 0, inside, (FEET, CLEAR));
    let aisle = self.bx((-1, 1), (FEET - 1, FEET - 1), (6, PORTAL_V - 1));
    self.fill(aisle, StrongholdRole::Paving);
    self.arrival_portal();
    self.staging_area();
    self.end_portal();
    self.spawner_ring();
  }

  /// The flight of the plinth on the side `side`, whose upper stair lies
  /// `ring` cells from the axis, in the lanes of `bays`, with a cheek at
  /// each end of a bay (R629).
  ///
  /// By the rule of a flight (R544, `builder_shaft.rs`) the plinth's top
  /// blocks lie at `base + 1` and the roof's under `base`, so two stairs
  /// stand at `base + 1` and `base`, with masonry under the upper one.
  fn plinth_flight(
    &mut self,
    side: Direction,
    ring: i32,
    bays: &[(i32, i32)],
  ) {
    let base = SANCTUARY_BASE_Y;
    let tall = (base, base + PLINTH - 1);
    for k in 0..PLINTH {
      let y = base + PLINTH - 1 - k;
      for &(from, to) in bays {
        for cheek in [from - 1, to + 1] {
          let post = self.ring_row(ring + k, side, (cheek, cheek), tall);
          self.fill_warded(post);
        }
        if y > base {
          let rows = (base, y - 1);
          let under = self.ring_row(ring + k, side, (from, to), rows);
          self.fill_warded(under);
        }
        let step = self.ring_row(ring + k, side, (from, to), (y, y));
        self.fill(step, StrongholdRole::Stair { facing: side });
      }
    }
  }

  /// The Nether portal at the front, with the arrival cell in the aisle
  /// before it (design 13.4: arrival).
  fn arrival_portal(&mut self) {
    let y = FEET;
    for u in -1..=1 {
      self.sanctuary_frame(u, y - 1);
      self.sanctuary_frame(u, y + 3);
    }
    for yy in y..=y + 2 {
      self.sanctuary_frame(-2, yy);
      self.sanctuary_frame(2, yy);
      for u in -1..=1 {
        let role = StrongholdRole::Portal { axis: Axis::X };
        self.fill_cell((u, yy, PORTAL_V), role);
        self.name_point(PointKind::PortalCell, (1, 0), (u, yy, PORTAL_V));
      }
    }
    self.name_point(
      PointKind::SanctuaryArrival,
      (0, 0),
      (0, y, PORTAL_V - 1),
    );
  }

  /// One frame cell of the arrival portal.
  fn sanctuary_frame(&mut self, u: i32, y: i32) {
    self.fill_cell((u, y, PORTAL_V), StrongholdRole::PortalFrame);
    self.name_point(PointKind::PortalFrame, (1, 0), (u, y, PORTAL_V));
  }

  /// Paints one cell at local `(u, y, v)` now.
  fn fill_cell(&mut self, (u, y, v): (i32, i32, i32), role: StrongholdRole) {
    let area = self.bx((u, u), (y, y), (v, v));
    self.fill(area, role);
  }

  /// Four respawn anchors and two provision chests beside the portal
  /// (design 13.4).
  fn staging_area(&mut self) {
    let y = FEET;
    let area = self.bx((-15, -4), (y, y + 3), (11, 16));
    self.name_box(PlanPart::SanctuaryStaging, 0, 0, area, (y, 4));
    for (i, &u) in ANCHOR_COLUMNS.iter().enumerate() {
      let slot = u8::try_from(i).expect("four anchors fit u8");
      self.fill_cell((u, y, PORTAL_V), StrongholdRole::Anchor);
      self.name_point(PointKind::Anchor, (0, slot), (u, y, PORTAL_V));
    }
    for (i, &u) in CHEST_COLUMNS.iter().enumerate() {
      let slot = u8::try_from(i).expect("two chests fit u8");
      let role = StrongholdRole::ProvisionChest {
        place: SANCTUARY_PLACE,
      };
      self.fill_cell((u, y, PORTAL_V), role);
      self.name_point(
        PointKind::ProvisionChest,
        (SANCTUARY_PLACE, slot),
        (u, y, PORTAL_V),
      );
    }
  }

  /// The End portal on its dais at the centre: twelve frame cells, three
  /// to a side round a three by three opening, the corners empty, no
  /// eyes, and a pit of lava under the opening behind the rim of the
  /// dais (design 13.4). An apron of the dais's height lies round it, with
  /// a step on each side (R629).
  fn end_portal(&mut self) {
    let y = FEET;
    let wide = (-APRON_HALF, APRON_HALF);
    let apron = self.bx(wide, (y, y), wide);
    self.fill_warded(apron);
    let half = (-DAIS_HALF, DAIS_HALF);
    let dais = self.bx(half, (y - 1, y), half);
    self.fill(dais, StrongholdRole::Accent);
    self.name_box(PlanPart::EndDais, 0, 0, dais, (y + 1, 0));
    for facing in Direction::HORIZONTAL {
      let step = self.ring_row(APRON_HALF + 1, facing, half, (y, y));
      self.fill(step, StrongholdRole::Stair { facing });
    }
    let pit = self.bx((-1, 1), (y - 1, y), (-1, 1));
    self.fill(pit, StrongholdRole::Lava);
    let top = y + 1;
    for i in -1..=1 {
      for (u, v) in [(-2, i), (2, i), (i, -2), (i, 2)] {
        self.fill_cell((u, top, v), StrongholdRole::EndFrame);
        self.name_point(PointKind::EndFrame, (0, 0), (u, top, v));
      }
      for j in -1..=1 {
        self.fill_cell((i, top, j), StrongholdRole::EndOpening);
        self.name_point(PointKind::EndOpening, (0, 0), (i, top, j));
      }
    }
  }

  /// The ring of eight spawners on the roof, 24 cells beyond the
  /// building's edge, each in a shell of bedrock three cells a side
  /// (design 13.4).
  fn spawner_ring(&mut self) {
    let base = SANCTUARY_BASE_Y;
    for k in 0..SPAWNERS {
      let angle = PI * k as f64 / 4.0;
      let u = (RING_RADIUS * angle.cos()).round() as i32;
      let v = (RING_RADIUS * angle.sin()).round() as i32;
      let shell = self.bx((u - 1, u + 1), (base, base + 2), (v - 1, v + 1));
      self.fill(shell, StrongholdRole::Bedrock);
      self.fill_cell((u, base + 1, v), StrongholdRole::Spawner);
      let slot = u8::try_from(k).expect("eight spawners fit u8");
      self.name_point(PointKind::Spawner, (0, slot), (u, base + 1, v));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
