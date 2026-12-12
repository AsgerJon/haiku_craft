//! Lines of sight from the windows and the parapet to the fire at the
//! foot of the Well (design 8.3, test T5; R529).
//!
//! A room wall is 6 cells from the Well, so a window sees the fire
//! only along a steep line that crosses the wall below the window, the
//! floors of the stair ring and, near the bottom, part of the deep
//! hall's ceiling. Every masonry or fill cell on such a line is made a
//! grate cell, which the eye sees through and the body cannot pass. A
//! line that meets anything else (a stair, a gate, furniture) is a
//! planning error, and the build stops.
//!
//! Two kinds of line are opened (R541). The first starts in the middle
//! of the window's cell, as the first version did (R529). The second
//! starts at the eye of a standing player, 1.62 cells over his feet, at
//! the `ViewPlace` before each window and on the parapet: that is the
//! line a person has. The place needs no balcony: its own floor, and the
//! wall and floors below it on the line, become grate, which a body
//! cannot pass and the eye sees through, so that a player who stands in
//! the middle of the cell before a window looks down through the grate
//! under his feet and sees the fire.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::cell_box::CellBox;
use crate::plan_builder::PlanBuilder;
use crate::point_kind::PointKind;
use crate::sight_line::{cells_between, cells_from_eye};
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The height of a standing player's eye over his feet, in cells.
pub(crate) const EYE_HEIGHT: f64 = 1.62;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// Opens a line from every window and from the parapet to the fire on
  /// their side of the dais.
  ///
  /// # Panics
  ///
  /// When a line meets a cell that may not become a grate.
  pub(crate) fn open_sight(&mut self) {
    let parapet = self.at(0, self.g + 1, 6);
    self.name_point(PointKind::ParapetEye, (0, 0), (0, self.g + 1, 6));
    let mut lines: Vec<(BlockPos, BlockPos, String)> = Vec::new();
    let fire_of = |b: &PlanBuilder, slot: u8| -> BlockPos {
      b.points
        .iter()
        .find(|p| p.kind == PointKind::Fire && p.slot == slot)
        .expect("the deep hall names its four fires")
        .pos
    };
    lines.push((parapet, fire_of(self, 0), "the parapet".to_string()));
    for p in self.points.clone() {
      if p.kind == PointKind::WindowEye {
        let name =
          format!("the window of level {} slot {}", p.level, p.slot);
        lines.push((p.pos, fire_of(self, p.slot), name));
      }
    }
    for (eye, fire, name) in lines {
      for cell in cells_between(eye, fire) {
        self.lines.insert(cell);
        self.open_cell(cell, &name);
      }
    }
    self.name_point(PointKind::ViewPlace, (0, 0), (0, self.g, 6));
    for p in self.points.clone() {
      if p.kind != PointKind::ViewPlace {
        continue;
      }
      let fire = fire_of(self, p.slot);
      let eye = [
        f64::from(p.pos.x) + 0.5,
        f64::from(p.pos.y) + EYE_HEIGHT,
        f64::from(p.pos.z) + 0.5,
      ];
      let name = format!(
        "the standing eye at level {} slot {}",
        p.level, p.slot
      );
      for cell in cells_from_eye(eye, fire) {
        self.lines.insert(cell);
        self.open_cell(cell, &name);
      }
    }
  }

  /// Makes `cell` see-through when it is masonry, fill or paving.
  fn open_cell(&mut self, cell: BlockPos, name: &str) {
    let role = self.grid.get(cell).unwrap_or_else(|| {
      panic!("{name}: the line leaves the plan at {cell:?}")
    });
    if role.is_see_through() {
      return;
    }
    let convertible = matches!(
      role,
      StrongholdRole::Warded { .. }
        | StrongholdRole::Fill
        | StrongholdRole::Paving
    );
    assert!(
      convertible,
      "{name}: the line to the fire meets {role:?} at {cell:?}"
    );
    let at = [cell.x, cell.y, cell.z];
    let one = CellBox::new(at, at);
    self.fill(one, StrongholdRole::Grate);
    self.sight.push(cell);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
