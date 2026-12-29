//! StrongholdPlan: the exact geometry of one stronghold or sanctuary as
//! a pure function of its site (design 7, 8, 13 and 14, R529).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::cell_box::CellBox;
use crate::gatehouse_tower::GatehouseTower;
use crate::plan_box::PlanBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_fill::PlanFill;
use crate::plan_part::PlanPart;
use crate::plan_point::PlanPoint;
use crate::point_kind::{PointKind, ARENA_PLACE_SLOTS};
use crate::role_grid::RoleGrid;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::StrongholdSite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The plan of one stronghold, or of the sanctuary of one site, without
/// a chunk (R529).
///
/// A plan answers the role of any cell, and names its boxes and its
/// points. It is the ordered list of box fills `fills` (a later fill wins)
/// and the same answer painted into a dense table, which `role_at` reads.
/// Nothing in a plan depends on a chunk: it is a function of the site.
/// Writes no block; a later writer turns it into blocks.
#[derive(Clone, Debug)]
pub struct StrongholdPlan {
  /// The site the plan was built from.
  site: StrongholdSite,
  /// Whether this is the sanctuary of the site, in the Nether.
  sanctuary: bool,
  /// The dense table of roles over the plan's main box.
  grid: RoleGrid,
  /// The ordered box fills; a later fill wins over an earlier one.
  fills: Vec<PlanFill>,
  /// The named boxes.
  boxes: Vec<PlanBox>,
  /// The named cells.
  points: Vec<PlanPoint>,
  /// The cells made see-through so that every window sees the fire.
  sight: Vec<BlockPos>,
  /// The tower of the Gatehouse, whose rows over the table are asked for
  /// cell by cell; a sanctuary has none (R627).
  tower: Option<GatehouseTower>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdPlan {
  /// The plan of the underground stronghold, the Gatehouse and the plaza
  /// of `site`, in Overworld coordinates.
  ///
  /// # Panics
  ///
  /// When a see-through line to the fire cannot be made (R529).
  pub fn stronghold(site: &StrongholdSite) -> StrongholdPlan {
    PlanBuilder::stronghold(site).build()
  }

  /// The plan of the sanctuary of `site`, in Nether coordinates.
  pub fn sanctuary(site: &StrongholdSite) -> StrongholdPlan {
    PlanBuilder::sanctuary(site).build()
  }

  /// Assembles a plan from the parts of a finished builder.
  pub(crate) fn assemble(
    site: StrongholdSite,
    sanctuary: bool,
    grid: RoleGrid,
    fills: Vec<PlanFill>,
    boxes: Vec<PlanBox>,
    points: Vec<PlanPoint>,
    sight: Vec<BlockPos>,
  ) -> StrongholdPlan {
    StrongholdPlan {
      site,
      sanctuary,
      grid,
      fills,
      boxes,
      points,
      sight,
      tower: (!sanctuary).then(|| GatehouseTower::of(&site)),
    }
  }

  /// The site the plan was built from.
  pub fn site(&self) -> &StrongholdSite {
    &self.site
  }

  /// Whether this is the sanctuary plan (Nether) and not the stronghold.
  pub fn is_sanctuary(&self) -> bool {
    self.sanctuary
  }

  /// The box of cells the plan's table covers: the site's box (`bounds` of
  /// the site, `sanctuary_bounds` for a sanctuary), the boat landing on
  /// piers included. The tower goes on over it, see `tower_over` (R627).
  pub fn bounds(&self) -> CellBox {
    self.grid.area()
  }

  /// The role of the cell `p`, or `None` where the plan has no say. In
  /// `bounds` it is one table lookup, never a scan of the fills; over them
  /// the tower answers for the cells of its own box (R627).
  pub fn role_at(&self, p: BlockPos) -> Option<StrongholdRole> {
    self
      .grid
      .get(p)
      .or_else(|| self.tower.as_ref().and_then(|t| t.role_at(p)))
  }

  /// The tower of the Gatehouse, or `None` for a sanctuary (R627).
  pub fn tower(&self) -> Option<&GatehouseTower> {
    self.tower.as_ref()
  }

  /// The cells of the tower that lie over `bounds`: the rest of its box up
  /// to the top layer of the world. `None` for a sanctuary, and where the
  /// plaza lies so high that the whole tower is in the table (R627).
  pub fn tower_over(&self) -> Option<CellBox> {
    let mut over = self.tower.as_ref()?.bounds();
    over.lo[1] = self.bounds().hi[1] + 1;
    (over.lo[1] <= over.hi[1]).then_some(over)
  }

  /// Whether the cell `p` belongs to the plan: to its table or to the box of
  /// the tower over it (R627).
  pub fn holds(&self, p: BlockPos) -> bool {
    self.bounds().contains(p)
      || self.tower_over().is_some_and(|over| over.contains(p))
  }

  /// The role of `p` read from the ordered fill list: the last fill that
  /// holds `p`. `role_at` agrees with this everywhere in `bounds`, and this
  /// scans the whole list: it is the oracle of the tests, not a query for a
  /// writer.
  pub fn role_from_fills(&self, p: BlockPos) -> Option<StrongholdRole> {
    self
      .fills
      .iter()
      .rev()
      .find(|f| f.area.contains(p))
      .map(|f| f.role)
  }

  /// The ordered box fills, earliest first; a later fill wins.
  pub fn fills(&self) -> &[PlanFill] {
    &self.fills
  }

  /// Every named box.
  pub fn boxes(&self) -> &[PlanBox] {
    &self.boxes
  }

  /// The named boxes of one part.
  pub fn boxes_of(&self, part: PlanPart) -> impl Iterator<Item = &PlanBox> {
    self.boxes.iter().filter(move |b| b.part == part)
  }

  /// Every named cell.
  pub fn points(&self) -> &[PlanPoint] {
    &self.points
  }

  /// The named cells of one kind.
  pub fn points_of(
    &self,
    kind: PointKind,
  ) -> impl Iterator<Item = &PlanPoint> {
    self.points.iter().filter(move |p| p.kind == kind)
  }

  /// The cells that were made see-through (grate) so that the fire at the
  /// foot of the Well can be seen from every window (T5).
  pub fn sight_cells(&self) -> &[BlockPos] {
    &self.sight
  }

  /// The doorway cell of the Gatehouse that the compass points at.
  ///
  /// # Panics
  ///
  /// When this is a sanctuary plan, which has no Gatehouse.
  pub fn door(&self) -> BlockPos {
    assert!(!self.sanctuary, "a sanctuary has no Gatehouse door");
    self
      .points_of(PointKind::Door)
      .next()
      .expect("every stronghold plan names its door")
      .pos
  }

  /// The interior variant, 0 to 2, of one arena of this stronghold
  /// (design 9.3, 14.4): a function of the world seed, the site, the
  /// level number and the arena (0 first rank, 1 second rank, 2
  /// champion).
  pub fn arena_variant(&self, level: u8, arena: u8) -> u8 {
    self.site.arena_variant(level, arena)
  }

  /// The cells where the defenders of the arena `arena` (0 first rank,
  /// 1 second rank, 2 champion) of level `level` may stand at the start
  /// of a wave, for the interior variant this stronghold drew for it
  /// (design 9.3; R541). Every cell is a feet cell: on the floor, in
  /// shallow water, or on top of a one-cell ledge, at least three cells
  /// of free height over it, and a creature that cannot jump reaches it
  /// on foot from either gate.
  pub fn defender_places(&self, level: u8, arena: u8) -> Vec<BlockPos> {
    assert!(arena < 3, "an arena is 0, 1 or 2, not {arena}");
    self
      .points_of(PointKind::DefenderPlace)
      .filter(|p| {
        p.level == level && p.slot / ARENA_PLACE_SLOTS == arena
      })
      .map(|p| p.pos)
      .collect()
  }

  /// Every box where no hostile creature may appear (10.1, 11.4).
  pub fn safe_boxes(&self) -> Vec<CellBox> {
    self
      .boxes
      .iter()
      .filter(|b| b.part.is_safe())
      .map(|b| b.area)
      .collect()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
