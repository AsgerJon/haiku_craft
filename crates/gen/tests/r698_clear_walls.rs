//! The walls round the gates of the arenas (R698): nothing hangs where the
//! crown of a gate comes to stand, and no pier hides its marks from him who
//! comes out of the arena before (docs/challenge_gates_design.md 2 and 12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_core::{BlockPos, Vec3};
use haiku_gen::{
  crown_cells, PlanBox, PlanPart, StrongholdPlan, StrongholdRole,
  StrongholdSite,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Plaza levels that give five, four and three levels (design 8.5).
const HEIGHTS: [i32; 3] = [70, 32, 20];

/// The height of a standing player's eye over his feet.
const EYE: f64 = 1.62;

/// The points at which a ray is looked at in each cell of its length.
const PER_CELL: f64 = 60.0;

/// The rows of the picture of a gate, from the top of its opening down.
const ROWS: f64 = 128.0;

/// The texels of the picture to a block.
const TEXELS: f64 = 32.0;

/// How far the marks stand before the middle of their wall, in texels.
const MARKS_BEFORE: f64 = 4.5;

/// The upright marks of each gate: their middles across the opening from the
/// left, and the rows of their heads and feet (section 3; the art files).
const MARKS: [(&[f64], f64, f64); 5] = [
  (&[48.0], 38.0, 91.0),
  (&[39.0, 57.0], 38.0, 90.0),
  (&[30.0, 48.0, 66.0], 38.0, 92.0),
  (&[21.0, 39.0, 57.0, 75.0], 38.0, 92.0),
  (&[21.0, 39.0, 57.0, 75.0], 38.0, 90.0),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The role type, shortened.
type R = StrongholdRole;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plans of a stronghold of 5, 4 and 3 levels with the axis at (0, 0).
fn plans() -> [StrongholdPlan; 3] {
  HEIGHTS.map(|g| {
    StrongholdPlan::stronghold(&StrongholdSite::new(7, 0, (0, 0), g))
  })
}

/// The rooms of all arenas of `plan`.
fn arenas(plan: &StrongholdPlan) -> Vec<PlanBox> {
  let part = |b: &&PlanBox| {
    matches!(
      b.part,
      PlanPart::FirstRank | PlanPart::SecondRank | PlanPart::Champion
    )
  };
  plan.boxes().iter().filter(part).copied().collect()
}

/// Whether the point `p` lies in something that the eye does not pass. Of a
/// stair the lower half is solid, and the upper one on the side that is away
/// from its way down.
fn blocks_sight(plan: &StrongholdPlan, p: Vec3) -> bool {
  let cell = BlockPos::containing(p);
  let role = plan.role_at(cell).expect("the ray stays in the plan");
  let R::Stair { facing } = role else {
    return !role.is_see_through();
  };
  let (dx, _, dz) = facing.offset();
  let along = (p.x - f64::from(cell.x) - 0.5) * f64::from(dx)
    + (p.z - f64::from(cell.z) - 0.5) * f64::from(dz);
  let tall = if along > 0.0 { 0.5 } else { 1.0 };
  p.y - f64::from(cell.y) < tall
}

/// Whether the eye at `eye` sees the point `to`.
fn sees(plan: &StrongholdPlan, eye: Vec3, to: Vec3) -> bool {
  let way = to - eye;
  let steps = (way.length() * PER_CELL).ceil();
  (0..steps as i32)
    .all(|k| !blocks_sight(plan, eye + way * (f64::from(k) / steps)))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r698_the_crown_of_every_gate_has_its_wall_for_itself() {
  for plan in plans() {
    let levels = i32::from(plan.site().levels);
    let crowns = crown_cells(&plan);
    let all: HashSet<BlockPos> = crowns.iter().copied().collect();
    // 6 gates a level, 3 columns to a gate, 3 rows up to the cornice.
    assert_eq!(crowns.len() as i32, 54 * levels);
    assert_eq!(all.len(), crowns.len(), "no cell is named twice");
    let rooms = arenas(&plan);
    for &p in &crowns {
      assert_eq!(plan.role_at(p), Some(R::Air), "{p:?}");
      assert!(rooms.iter().any(|b| b.area.contains(p)), "{p:?}");
    }
    for gate in plan.boxes_of(PlanPart::Gate) {
      let across = if gate.area.size()[0] == 1 { (1, 0) } else { (0, 1) };
      let mut arena_side = 0;
      for p in gate.area.cells().filter(|p| p.y == gate.area.hi[1]) {
        for side in [-1, 1] {
          let face = p.add(across.0 * side, 0, across.1 * side);
          // Over the opening the wall is bare on both faces, as high as the
          // tallest crown reaches and one cell more.
          for up in 1..=3 {
            let at = face.add(0, up, 0);
            assert_eq!(plan.role_at(at), Some(R::Air), "over {gate:?}");
            arena_side += i32::from(all.contains(&at));
          }
          // And over that the ceiling is closed.
          let ceiling = plan.role_at(face.add(0, 4, 0));
          assert!(ceiling.is_some_and(|r| r.is_solid()), "over {gate:?}");
        }
      }
      assert_eq!(arena_side, 9, "one face of {gate:?} is in its arena");
      // The frame is wider than the opening, by less than a block to each
      // side. There it is bare too, from the second row up: in the lowest
      // one the foot of a pier may stand.
      for (corner, end) in [(gate.area.lo, -1), (gate.area.hi, 1)] {
        for side in [-1, 1] {
          let floor = BlockPos::new(
            corner[0] + across.0 * side + across.1 * end,
            gate.area.lo[1],
            corner[2] + across.1 * side + across.0 * end,
          );
          for up in 1..=6 {
            let at = floor.add(0, up, 0);
            assert_eq!(plan.role_at(at), Some(R::Air), "beside {gate:?}");
          }
        }
      }
    }
  }
}

#[test]
fn r698_a_sanctuary_has_no_crowns() {
  let site = StrongholdSite::new(7, 0, (0, 0), 70);
  assert!(crown_cells(&StrongholdPlan::sanctuary(&site)).is_empty());
}

#[test]
fn r698_of_three_pier_columns_only_the_foot_is_left() {
  for plan in plans() {
    for hall in plan.boxes_of(PlanPart::Staging) {
      let f = hall.feet;
      // The foot of each, and a cell of the pier beside it, that stays.
      for (foot, beside) in [
        ((-12, f - 6, -17), (-12, f - 4, -16)),
        ((17, f - 9, -12), (16, f - 7, -12)),
        ((17, f - 10, 12), (16, f - 9, 12)),
      ] {
        let at = BlockPos::new(foot.0, foot.1, foot.2);
        let role = |up: i32| plan.role_at(at.add(0, up, 0));
        assert!(matches!(role(0), Some(R::Warded { .. })), "{at:?}");
        for up in 1..=7 {
          assert_eq!(role(up), Some(R::Air), "{up} over {at:?}");
        }
        assert!(role(8).is_some_and(|r| r.is_unbreakable()), "{at:?}");
        let pier = BlockPos::new(beside.0, beside.1, beside.2);
        let stays = plan.role_at(pier);
        assert!(matches!(stays, Some(R::Relief { .. })), "{pier:?}");
      }
    }
  }
}

#[test]
fn r698_every_mark_is_seen_from_the_way_out_of_the_arena_before() {
  // He comes out of the first arena and of the second, whose gates lie 3
  // cells higher and aslant to the next one: in the middle of that gate, at
  // its nearest corner, two blocks on, and at the head of the steps.
  let second =
    [(-17.5, -10.5), (-16.4, -11.2), (-16.0, -12.6), (-15.0, -14.0)];
  let third = [(11.5, -18.5), (11.9, -17.4), (13.0, -17.7), (14.6, -16.5)];
  let plan = &plans()[0];
  let halls: Vec<&PlanBox> = plan.boxes_of(PlanPart::Staging).collect();
  assert_eq!(halls.len(), MARKS.len(), "a hall for each gate");
  for (hall, (middles, head, foot)) in halls.iter().zip(MARKS) {
    for (arena, places, down) in [(2, second, 6), (3, third, 9)] {
      let floor = f64::from(hall.feet - down);
      let mark = |x: f64, row: f64| {
        let up = floor + (ROWS - row) / TEXELS;
        let before = -10.5 - MARKS_BEFORE / TEXELS;
        if arena == 2 {
          Vec3::new(before, up, -20.0 + x / TEXELS)
        } else {
          Vec3::new(21.0 - x / TEXELS, up, before)
        }
      };
      for (i, (u, v)) in places.into_iter().enumerate() {
        let eye = Vec3::new(u, floor + 3.0 + EYE, v);
        for &x in middles {
          let name = format!("L{} arena {arena}, {u}, {v}", hall.level);
          let middle = (ROWS / 2.0, "middle");
          for (row, what) in [(head, "head"), middle, (foot, "foot")] {
            // The edge of the floor he stands on hides the feet until he
            // has gone two blocks on.
            if what == "foot" && i < 2 {
              continue;
            }
            let seen = sees(plan, eye, mark(x, row));
            assert!(seen, "{name}: the {what} of the mark at {x}");
          }
        }
      }
    }
  }
}
