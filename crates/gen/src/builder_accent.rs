//! The accent on the windows (design 8.3, 14.1; R541).
//!
//! "One material used nowhere else in the world marks the twelve marks of
//! the plaza, the rims of the Well windows, the shrine and the dais of
//! the End portal." The plaza and the End dais carry it since R529, the
//! dais and the shrine of the deep hall in `builder_deep.rs`. Here every
//! window of the plan gets a rim: on the face of its wall toward the
//! room, the ring of cells that touches the three by three of the grate,
//! one cell wide.
//!
//! The rim is the plan's accent role, which is no unbreakable block. A
//! window wall is two cells thick, and the rim takes the room's face
//! only, so behind every rim cell stands a plain unbreakable cell of the
//! Well's face: breaking a rim cell opens no way through.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::builder_relief::cell_at;
use crate::cell_box::CellBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// Rims every window with the accent, on the face of its wall toward
  /// the room, on the cells that are plain masonry.
  ///
  /// # Panics
  ///
  /// When a window is not two cells thick along x or z.
  pub(crate) fn window_rims(&mut self) {
    for w in self.boxes.clone() {
      if w.part != PlanPart::Window {
        continue;
      }
      let size = w.area.size();
      let axis = match (size[0], size[2]) {
        (2, _) => 0,
        (_, 2) => 2,
        other => panic!("a window is two cells thick, not {other:?}"),
      };
      let side = 2 - axis;
      let (lo, hi) = (w.area.lo, w.area.hi);
      let mid = self.axis_of(axis);
      let plane = if (lo[axis] - mid).abs() > (hi[axis] - mid).abs() {
        lo[axis]
      } else {
        hi[axis]
      };
      for t in lo[side] - 1..=hi[side] + 1 {
        for y in lo[1] - 1..=hi[1] + 1 {
          let inside = (lo[side]..=hi[side]).contains(&t)
            && (lo[1]..=hi[1]).contains(&y);
          let p = cell_at(axis, plane, t, y);
          let plain =
            matches!(self.grid.get(p), Some(StrongholdRole::Warded { .. }));
          // Only where the other face of the wall is unbreakable too.
          let other = cell_at(axis, lo[axis] + hi[axis] - plane, t, y);
          let sealed =
            self.grid.get(other).is_some_and(|r| r.is_unbreakable());
          if !inside && plain && sealed {
            let one = CellBox::new([p.x, p.y, p.z], [p.x, p.y, p.z]);
            self.fill(one, StrongholdRole::Accent);
          }
        }
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
