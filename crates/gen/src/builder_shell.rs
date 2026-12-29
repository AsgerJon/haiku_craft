//! The mass, the plaza and the tower of a stronghold plan (design 7 and
//! 8.6, R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::cell_box::CellBox;
use crate::gatehouse_tower::GatehouseTower;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::point_kind::PointKind;
use crate::site_fit::PLAZA_HALF;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::{LANDING_REACH, TOP_RISE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The distance from the axis of the centre of each of the twelve marks
/// of the sign, in cells: the figure of the ritual (a 5 by 5 square,
/// three marks a side) at nine cells to the step, so that its edge lies
/// at 18 cells, between the tower (15, and 17 at its corners, where there is
/// no mark) and the plaza's edge (26).
const MARK_STEP: i32 = 9;

/// Half the side of one mark of the sign (APPROX: the spec gives only
/// that the marks read from the air; a mark is 5 by 5 cells).
const MARK_HALF: i32 = 2;

/// Cells from the axis to the doorway, in the south wall of the tower.
const DOOR_AT: i32 = 10;

/// Cells from the axis to the middle of the doorway's side.
const DOOR_HALF: i32 = 1;

/// The height of the doorway: 4 cells (R529).
const DOOR_HEIGHT: i32 = 4;

/// The rows of posts of the boat landing, south of the plaza (APPROX).
const LANDING_POSTS: [i32; 3] = [30, 33, LANDING_REACH];

/// The extra clearance above the highest sampled ground that the writer
/// cuts, for trees (APPROX).
const CLEAR_MARGIN: i32 = 24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// The solid mass of the underground structure: three layers of
  /// perimeter on all sides, under and over (design 8.6), the innermost
  /// of warded brick and the two outer of bedrock, and unbreakable fill
  /// inside, from which the rooms are later carved (R529).
  pub(crate) fn mass(&mut self) {
    let (g, d) = (self.g, self.deep);
    let outer = self.bx((-29, 29), (d - 3, g - 2), (-29, 29));
    self.fill(outer, StrongholdRole::Bedrock);
    let ward = self.bx((-27, 27), (d - 1, g - 4), (-27, 27));
    self.fill_warded(ward);
    let inner = self.bx((-26, 26), (d, g - 5), (-26, 26));
    self.fill(inner, StrongholdRole::Fill);
    self.name_box(PlanPart::Underground, 0, 0, outer, (0, 0));
  }

  /// The plaza of 53 by 53 with the sign of twelve marks, and the box
  /// the writer clears (design 7.1, 7.2).
  ///
  /// There is no box to fill: the plaza's paving lies directly on the
  /// top bedrock layer (`g - 2`) of the underground mass, which is 59 by
  /// 59 and so wider than the plaza on every side. Every cell under the
  /// plaza belongs to the mass, whatever the natural ground was; the
  /// writer replaces the natural cells with the mass and only has to
  /// clear above it (`PlazaClear`).
  ///
  /// On piers the plaza also has a landing for boats at the front.
  pub(crate) fn plaza(&mut self) {
    let g = self.g;
    let span = (-PLAZA_HALF, PLAZA_HALF);
    let plaza = self.bx(span, (g - 1, g - 1), span);
    self.fill(plaza, StrongholdRole::Paving);
    self.name_box(PlanPart::Plaza, 0, 0, plaza, (g, 0));
    let k = MARK_STEP;
    let mut centres = Vec::new();
    for a in [-k, 0, k] {
      for edge in [-2 * k, 2 * k] {
        centres.push((edge, a));
        centres.push((a, edge));
      }
    }
    for (cu, cv) in centres {
      let mark = self.bx(
        (cu - MARK_HALF, cu + MARK_HALF),
        (g - 1, g - 1),
        (cv - MARK_HALF, cv + MARK_HALF),
      );
      self.fill(mark, StrongholdRole::Accent);
    }
    let high = self.site.ground_high.max(g) + CLEAR_MARGIN;
    let clear = self.bx(
      (-PLAZA_HALF, PLAZA_HALF),
      (g, high.max(g + TOP_RISE + 1)),
      (-PLAZA_HALF, PLAZA_HALF),
    );
    self.name_box(PlanPart::PlazaClear, 0, 0, clear, (0, 0));
    if self.site.on_piers {
      self.landing();
    }
  }

  /// The boat landing of a plaza on piers: a jetty south of the plaza on
  /// posts that stand on the sea floor (design 7.2).
  fn landing(&mut self) {
    let (g, low) = (self.g, self.site.ground_low);
    let reach = (PLAZA_HALF + 1, LANDING_REACH);
    let jetty = self.bx((-2, 2), (g - 1, g - 1), reach);
    self.fill(jetty, StrongholdRole::Paving);
    for v in LANDING_POSTS {
      for u in [-2, 2] {
        let post = self.bx((u, u), (low, g - 2), (v, v));
        self.fill(post, StrongholdRole::Pier);
      }
    }
  }

  /// The tower: its rows from the plaza to the top of the plan's box, as
  /// `GatehouseTower` has them, queued as details, and the names of the
  /// doorway, 3 wide and 4 high in the south wall (design 7.1), and of the
  /// parts that lie over the plan's box (R627). The rows over the box are
  /// in no table: `StrongholdPlan::role_at` asks the tower for them.
  pub(crate) fn tower(&mut self) {
    let g = self.g;
    let doorway = self.bx(
      (-DOOR_HALF, DOOR_HALF),
      (g, g + DOOR_HEIGHT - 1),
      (DOOR_AT, DOOR_AT),
    );
    self.name_box(PlanPart::Door, 0, 0, doorway, (g, 0));
    self.name_point(PointKind::Door, (0, 0), (0, g, DOOR_AT));
    let tower = GatehouseTower::of(&self.site);
    let whole = tower.bounds();
    for y in g..=g + TOP_RISE {
      for z in whole.lo[2]..=whole.hi[2] {
        let role_at = |x: i32| {
          tower
            .role_at(BlockPos::new(x, y, z))
            .expect("a cell of the tower's box")
        };
        let mut x = whole.lo[0];
        while x <= whole.hi[0] {
          // A run of cells of one role is one fill.
          let (from, role) = (x, role_at(x));
          while x <= whole.hi[0] && role_at(x) == role {
            x += 1;
          }
          if role != StrongholdRole::Air {
            let run = CellBox::new([from, y, z], [x - 1, y, z]);
            self.detail(run, role);
          }
        }
      }
    }
    let (feet, top) = (tower.deck() + 1, whole.hi[1]);
    let shaft = self.bx((-9, 9), (g + TOP_RISE, top), (-9, 9));
    self.name_box(PlanPart::Tower, 0, 0, shaft, (0, 0));
    let mut deck = whole;
    deck.lo[1] = feet;
    self.name_box(PlanPart::Tower, 0, 1, deck, (feet, 0));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
