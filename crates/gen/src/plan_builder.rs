//! PlanBuilder: paints the plan of one site, step by step (R529).
//!
//! The builder works in local coordinates `u` east, `v` south and `y`
//! absolute, and writes world cells. It first paints the solid mass at
//! once, then collects shells, air and details, and `build` applies them
//! in that order: all shells, then all air, then the details in the
//! order they were added, so a later fill wins (R529). After them come
//! the passes that read the finished table: the lines of sight, the
//! relief of the walls, the interiors of the arenas, the rims of the
//! windows and the lamps (R541). Last the walls round the gates are cleared
//! for their crowns (R698), after the lamps, so that none of them moves.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_core::BlockPos;

use crate::cell_box::CellBox;
use crate::plan_box::PlanBox;
use crate::plan_fill::PlanFill;
use crate::plan_part::PlanPart;
use crate::plan_point::PlanPoint;
use crate::point_kind::PointKind;
use crate::role_grid::RoleGrid;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::{StrongholdSite, FIRST_DROP, LEVEL_DROP};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of a plan being built.
///
/// One type for the stronghold and the sanctuary; the phases live in the
/// `builder_*` files as further `impl` blocks of this type.
#[derive(Debug)]
pub(crate) struct PlanBuilder {
  /// The site the plan is built from.
  pub(crate) site: StrongholdSite,
  /// Whether the sanctuary is being built.
  pub(crate) sanctuary: bool,
  /// The x of the axis (the sanctuary axis for the sanctuary).
  pub(crate) ax: i32,
  /// The z of the axis.
  pub(crate) az: i32,
  /// G, the plaza level (the stronghold only).
  pub(crate) g: i32,
  /// D, the floor level of the deep hall (the stronghold only).
  pub(crate) deep: i32,
  /// The staging hall floor of every built level, top level first.
  pub(crate) floors: Vec<i32>,
  /// The level number, 1 to 5, of every built level, top first.
  pub(crate) numbers: Vec<u8>,
  /// The dense role table.
  pub(crate) grid: RoleGrid,
  /// The ordered fills painted so far.
  pub(crate) fills: Vec<PlanFill>,
  /// The named boxes.
  pub(crate) boxes: Vec<PlanBox>,
  /// The named cells.
  pub(crate) points: Vec<PlanPoint>,
  /// The cells made see-through for T5.
  pub(crate) sight: Vec<BlockPos>,
  /// Every cell on a line of sight to the fire, open air included: no
  /// relief may stand there (R541).
  pub(crate) lines: HashSet<BlockPos>,
  /// Every foot cell on a flight and of the space at its two ends: no
  /// pilaster may stand there (R629, `builder_flights.rs`).
  pub(crate) flights: HashSet<BlockPos>,
  /// Boxes that get a masonry shell, painted before the air.
  pub(crate) shells: Vec<CellBox>,
  /// Boxes that are carved to air after the shells.
  pub(crate) airs: Vec<CellBox>,
  /// Fills applied after the air, in order.
  pub(crate) details: Vec<PlanFill>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// A builder for the stronghold of `site`, with all phases queued.
  pub(crate) fn stronghold(site: &StrongholdSite) -> PlanBuilder {
    let mut b = PlanBuilder::empty(site, false);
    b.mass();
    b.plaza();
    b.tower();
    b.shaft();
    for idx in 0..b.floors.len() {
      b.level(idx);
    }
    b.deep_hall();
    b
  }

  /// A builder for the sanctuary of `site`, with all phases queued.
  pub(crate) fn sanctuary(site: &StrongholdSite) -> PlanBuilder {
    let mut b = PlanBuilder::empty(site, true);
    b.sanctuary_building();
    b
  }

  /// An empty builder with an all-air table over the plan's box.
  fn empty(site: &StrongholdSite, sanctuary: bool) -> PlanBuilder {
    assert!(
      (3..=5).contains(&site.levels),
      "a stronghold has 3 to 5 levels, not {}",
      site.levels
    );
    let (ax, az) =
      if sanctuary { site.sanctuary_axis() } else { site.axis };
    let deep = site.deep_floor();
    let area = if sanctuary {
      site.sanctuary_bounds()
    } else {
      site.bounds()
    };
    let count = i32::from(site.levels);
    let floors: Vec<i32> = (0..count)
      .map(|i| site.g - FIRST_DROP - LEVEL_DROP * i)
      .collect();
    let first = site.first_number();
    let numbers: Vec<u8> = (0..site.levels).map(|i| first + i).collect();
    let mut b = PlanBuilder {
      site: *site,
      sanctuary,
      ax,
      az,
      g: site.g,
      deep,
      floors,
      numbers,
      grid: RoleGrid::new(area, StrongholdRole::Air),
      fills: Vec::new(),
      boxes: Vec::new(),
      points: Vec::new(),
      sight: Vec::new(),
      lines: HashSet::new(),
      flights: HashSet::new(),
      shells: Vec::new(),
      airs: Vec::new(),
      details: Vec::new(),
    };
    b.fills.push(PlanFill {
      area,
      role: StrongholdRole::Air,
    });
    b
  }

  /// The world box of local `u`, absolute `y` and local `v` ranges, all
  /// inclusive.
  pub(crate) fn bx(
    &self,
    u: (i32, i32),
    y: (i32, i32),
    v: (i32, i32),
  ) -> CellBox {
    CellBox::new(
      [self.ax + u.0, y.0, self.az + v.0],
      [self.ax + u.1, y.1, self.az + v.1],
    )
  }

  /// The world cell of local `u`, absolute `y` and local `v`.
  pub(crate) fn at(&self, u: i32, y: i32, v: i32) -> BlockPos {
    BlockPos::new(self.ax + u, y, self.az + v)
  }

  /// Paints `area` with `role` now. The part of `area` outside the
  /// plan's box is dropped from the table and from the fill list alike,
  /// so that the two always agree and a query outside the box is `None`.
  pub(crate) fn fill(&mut self, area: CellBox, role: StrongholdRole) {
    let Some(area) = area.clip(&self.grid.area()) else {
      return;
    };
    self.grid.paint(&area, role);
    self.fills.push(PlanFill { area, role });
  }

  /// The share of dark brick, in percent, in the masonry at height `y`
  /// (design 14.1): see `StrongholdSite::dark_at`.
  pub(crate) fn dark_of_y(&self, y: i32) -> u8 {
    self.site.dark_at(y)
  }

  /// The runs of equal dark share inside `area`, from the bottom up, as
  /// boxes with their share.
  pub(crate) fn banded(&self, area: CellBox) -> Vec<(CellBox, u8)> {
    let mut out: Vec<(CellBox, u8)> = Vec::new();
    for y in area.lo[1]..=area.hi[1] {
      let dark = if self.sanctuary { 100 } else { self.dark_of_y(y) };
      match out.last_mut() {
        Some((b, d)) if *d == dark => b.hi[1] = y,
        _ => {
          let mut b = area;
          b.lo[1] = y;
          b.hi[1] = y;
          out.push((b, dark));
        }
      }
    }
    out
  }

  /// Paints `area` with warded brick of the share of its height, now.
  pub(crate) fn fill_warded(&mut self, area: CellBox) {
    for (b, dark) in self.banded(area) {
      self.fill(b, StrongholdRole::Warded { dark });
    }
  }

  /// Queues a masonry shell around `air`, one cell thick on every side.
  pub(crate) fn shell(&mut self, air: CellBox) {
    self.shells.push(air.expand(1));
  }

  /// Queues `area` to be carved to air after all shells.
  pub(crate) fn air(&mut self, area: CellBox) {
    self.airs.push(area);
  }

  /// Queues a fill that is applied after all air, in call order.
  pub(crate) fn detail(&mut self, area: CellBox, role: StrongholdRole) {
    self.details.push(PlanFill { area, role });
  }

  /// Queues warded brick of the share of its height, applied like a
  /// detail.
  pub(crate) fn detail_warded(&mut self, area: CellBox) {
    for (b, dark) in self.banded(area) {
      self.detail(b, StrongholdRole::Warded { dark });
    }
  }

  /// Queues a cell fill at local `(u, y, v)`.
  pub(crate) fn detail_cell(
    &mut self,
    (u, y, v): (i32, i32, i32),
    role: StrongholdRole,
  ) {
    let area = self.bx((u, u), (y, y), (v, v));
    self.detail(area, role);
  }

  /// Records a named box.
  pub(crate) fn name_box(
    &mut self,
    part: PlanPart,
    level: u8,
    slot: u8,
    area: CellBox,
    floor: (i32, i32),
  ) {
    self.boxes.push(PlanBox {
      part,
      level,
      slot,
      area,
      feet: floor.0,
      clear: floor.1,
    });
  }

  /// Records a named cell at local `(u, y, v)`.
  pub(crate) fn name_point(
    &mut self,
    kind: PointKind,
    (level, slot): (u8, u8),
    cell: (i32, i32, i32),
  ) {
    let pos = self.at(cell.0, cell.1, cell.2);
    self.points.push(PlanPoint {
      kind,
      level,
      slot,
      pos,
    });
  }

  /// Paints everything (`paint`), clears the walls round the gates (R698)
  /// and returns the finished plan.
  pub(crate) fn build(mut self) -> StrongholdPlan {
    self.paint();
    if !self.sanctuary {
      self.clear_gates();
    }
    StrongholdPlan::assemble(
      self.site,
      self.sanctuary,
      self.grid,
      self.fills,
      self.boxes,
      self.points,
      self.sight,
    )
  }

  /// Applies the queued shells, air and details, opens the sight lines of
  /// the windows, and runs the passes that read the finished table, up to
  /// the lamps.
  pub(crate) fn paint(&mut self) {
    let shells = std::mem::take(&mut self.shells);
    for s in shells {
      self.fill_warded(s);
    }
    let airs = std::mem::take(&mut self.airs);
    for a in airs {
      self.fill(a, StrongholdRole::Air);
    }
    let details = std::mem::take(&mut self.details);
    for d in details {
      self.fill(d.area, d.role);
    }
    if self.sanctuary {
      let inside = self
        .boxes
        .iter()
        .find(|b| b.part == PlanPart::Sanctuary)
        .expect("the sanctuary names its inside")
        .area;
      self.step_ceiling(inside, None);
    } else {
      self.open_sight();
      self.relief();
      self.arena_interiors();
      self.window_rims();
    }
    self.lamps();
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
