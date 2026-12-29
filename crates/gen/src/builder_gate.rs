//! The walls round the gates of the arenas, cleared (R698;
//! docs/challenge_gates_design.md 2, "Two things have to go").
//!
//! A gate of the challenge rooms has a frame with a crown, which stands on
//! both faces of its wall, and marks that one has to be able to count as he
//! comes. Two things of the plan stand in the way of that, and this pass
//! takes them out:
//!
//! * THE CORBELS OVER THE GATES. The relief pass (`builder_relief.rs`)
//!   hangs a corbel over 10 of the 12 gate faces of a level. The crown
//!   takes its place. A corbel in an arena ends in the stepped ceiling, and
//!   so far as it is a part of that it stays, or the ceiling had a hole.
//! * THREE COLUMNS OF PIERS. A pier of the steps (`builder_level.rs`)
//!   stands right beside the gate before the second arena, before the third
//!   and in the reward room, and hides some of the marks from him who comes
//!   down. Of these three only the foot stays: one block over the floor
//!   before the arenas, level with it in the reward room.
//!
//! WHEN: after the lamps, so that no lamp moves. The lamps are put by the
//! light that comes round corners, and land that was written before finds
//! the lamps of its arenas by the points of the plan (R544).
//!
//! THE LIGHT. Where a pier stood one can stand now, and there it is a step
//! darker than R531 allows: 7 on the foot before the second arena and, on
//! some levels, in the reward room. So each of these two rooms gets one lamp
//! more in its floor, on every level, as far off as that light needs it, so
//! that the gate itself gets hardly brighter.
//!
//! LAND FROM BEFORE. The corner rooms and the reward rooms are brought to
//! the plan by `HallMend`, which finds masonry where the plan has air. The
//! arenas are none of its parts: `crown_cells` names the cells over their
//! gates, for the block pass of the session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use crate::builder_level::LOW_CLEAR;
use crate::cell_box::CellBox;
use crate::plan_box::PlanBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The rows of an arena under its ceiling that the outer step of the ceiling
/// fills along the walls (`step_ceiling` in `builder_relief.rs`). The crown
/// of a gate reaches 2 of the 3 rows that are free between the opening and
/// this.
const CORNICE_ROWS: i32 = 2;

/// The foot of each of the three pier columns that go: its `u`, how far it
/// lies under the floor of the staging hall, and its `v`. Before the second
/// arena, before the third, and in the reward room.
const CUT_PIERS: [(i32, i32, i32); 3] =
  [(-12, 6, -17), (17, 9, -12), (17, 10, 12)];

/// The lamps that light the places of these piers, as `CUT_PIERS` has them:
/// in the floor before the second arena and in that of the reward room.
/// APPROX: R531 asks for a light of 8. Of the places that give it on every
/// level these are ones that leave the gate beside them darkest and lie 2
/// cells or more from every other lamp.
const FOOT_LAMPS: [(i32, i32, i32); 2] = [(-16, 7, -18), (18, 10, 16)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PlanBuilder {
  /// Takes away the corbels over the gates and the three pier columns that
  /// stand before them, and lights the places of the piers (see the module
  /// doc). After the lamps, so that no lamp point moves: old land finds the
  /// lamps of its arenas by these points.
  ///
  /// # Panics
  ///
  /// When a pier or the floor for a lamp is not where the plan has it.
  pub(crate) fn clear_gates(&mut self) {
    let corbels: Vec<BlockPos> = crowns(&self.boxes)
      .iter()
      .flat_map(|(_, over)| over.cells())
      .filter(|p| {
        matches!(self.grid.get(*p), Some(StrongholdRole::Relief { .. }))
      })
      .collect();
    for p in corbels {
      let at = [p.x, p.y, p.z];
      self.fill(CellBox::new(at, at), StrongholdRole::Air);
    }
    for f in self.floors.clone() {
      for (u, down, v) in CUT_PIERS {
        let foot = f - down;
        let pier = self.bx((u, u), (foot + 1, foot + LOW_CLEAR), (v, v));
        for p in pier.cells() {
          let held = self.grid.get(p);
          assert!(
            matches!(held, Some(StrongholdRole::Relief { .. })),
            "a pier of the steps has {held:?} at {p:?}"
          );
        }
        self.fill(pier, StrongholdRole::Air);
      }
      for (u, down, v) in FOOT_LAMPS {
        let at = self.at(u, f - down, v);
        let held = self.grid.get(at);
        assert!(
          matches!(held, Some(StrongholdRole::Warded { .. })),
          "the lamp by a pier meets {held:?} at {at:?}"
        );
        let cell = [at.x, at.y, at.z];
        self.fill(CellBox::new(cell, cell), StrongholdRole::Lamp);
      }
    }
  }
}

/// The cells over the gates, on the side of the arenas, that `clear_gates`
/// has made air: for the pass over old land. None in a sanctuary.
///
/// They are all cells between the opening and the stepped ceiling, three
/// columns to a gate, whether a corbel hung there or not.
pub fn crown_cells(plan: &StrongholdPlan) -> Vec<BlockPos> {
  crowns(plan.boxes())
    .iter()
    .filter(|(part, _)| is_arena_room(*part))
    .flat_map(|(_, over)| over.cells())
    .collect()
}

/// The place of the crown on both faces of every gate among `boxes`, with
/// the part of the room in which it lies: the cells before the wall over the
/// opening, up to the ceiling of the room, in an arena up to its cornice.
///
/// A corner room is taken with its higher floor, so over the ceiling of its
/// lower one the cells are masonry, but none of it is relief.
fn crowns(boxes: &[PlanBox]) -> Vec<(PlanPart, CellBox)> {
  let mut out = Vec::new();
  for gate in boxes.iter().filter(|b| b.part == PlanPart::Gate) {
    let through_x = gate.area.size()[0] == 1;
    for room in boxes.iter().filter(|b| b.level == gate.level) {
      let arena = is_arena_room(room.part);
      let beside =
        matches!(room.part, PlanPart::CornerStair | PlanPart::Reward);
      if !arena && !beside {
        continue;
      }
      let cornice = if arena { CORNICE_ROWS } else { 0 };
      let (low, high) = (gate.area.hi[1] + 1, room.area.hi[1] - cornice);
      for side in [-1, 1] {
        let (dx, dz) = if through_x { (side, 0) } else { (0, side) };
        let face = gate.area.shift(dx, 0, dz);
        if face.intersects(&room.area) {
          let over = CellBox::new(
            [face.lo[0], low, face.lo[2]],
            [face.hi[0], high, face.hi[2]],
          );
          out.push((room.part, over));
        }
      }
    }
  }
  out
}

/// Whether `part` is the room of an arena. The gates, which `is_arena`
/// counts too, are none.
fn is_arena_room(part: PlanPart) -> bool {
  matches!(
    part,
    PlanPart::FirstRank | PlanPart::SecondRank | PlanPart::Champion
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::builder_light::LAMP_MIN_LIGHT;
  use crate::stronghold_proof::{settle_light, world_of};
  use crate::stronghold_site::StrongholdSite;

  /// A site with its axis at (0, 0) for each number of levels, 5 to 3.
  fn sites() -> [StrongholdSite; 3] {
    [70, 32, 20].map(|g| StrongholdSite::new(7, 0, (0, 0), g))
  }

  #[test]
  fn r698_ten_corbels_and_three_piers_go_and_no_lamp_moves() {
    for site in sites() {
      let mut b = PlanBuilder::stronghold(&site);
      b.paint();
      let before = b.grid.clone();
      let (points, boxes) = (b.points.clone(), b.boxes.clone());
      b.clear_gates();
      assert_eq!(b.points, points, "every lamp point is where it was");
      assert_eq!(b.boxes, boxes, "and so is every room, door and window");
      let (mut freed, mut lamps) = (0, 0);
      for p in before.area().cells() {
        let (was, now) = (before.get(p), b.grid.get(p));
        if was == now {
          continue;
        }
        assert!(!b.lines.contains(&p), "a line to the fire at {p:?}");
        match (was, now) {
          (
            Some(StrongholdRole::Relief { .. }),
            Some(StrongholdRole::Air),
          ) => freed += 1,
          (
            Some(StrongholdRole::Warded { .. }),
            Some(StrongholdRole::Lamp),
          ) => lamps += 1,
          other => panic!("{other:?} at {p:?}"),
        }
      }
      // A corbel is 3 cells high without its end in the cornice, and a
      // pier is as high as the room.
      let level = 10 * 3 + 3 * LOW_CLEAR;
      let levels = i32::from(site.levels);
      assert_eq!((freed, lamps), (level * levels, 2 * levels), "{site:?}");
    }
  }

  #[test]
  fn r698_where_a_pier_stood_it_is_as_light_as_in_the_rest_of_the_room() {
    for site in sites() {
      let plan = StrongholdPlan::stronghold(&site);
      let mut world = world_of(&plan);
      settle_light(&mut world);
      for hall in plan.boxes_of(PlanPart::Staging) {
        for (u, down, v) in CUT_PIERS {
          let feet = BlockPos::new(u, hall.feet - down + 1, v);
          let light = world.block_light(feet).expect("a loaded cell");
          assert!(light >= LAMP_MIN_LIGHT, "{light} at {feet:?}");
        }
        for (u, down, v) in FOOT_LAMPS {
          let at = BlockPos::new(u, hall.feet - down, v);
          assert_eq!(plan.role_at(at), Some(StrongholdRole::Lamp));
          let over = plan.role_at(at.add(0, 1, 0));
          assert_eq!(over, Some(StrongholdRole::Air), "over {at:?}");
        }
      }
    }
  }
}
