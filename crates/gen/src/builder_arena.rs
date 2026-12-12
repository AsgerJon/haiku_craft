//! The interiors of the arenas (design 9.2, 9.3, 14.1; R541).
//!
//! Each of the 15 arenas of a stronghold is dressed with the interior its
//! theme and its drawn variant give (`ArenaLayout`), in the materials of
//! its theme (`ArenaTheme`), under a stepped ceiling of the same
//! material. The frame stays the common masonry: the shell, the
//! pilasters of the walls (`builder_relief.rs`) and the floor.
//!
//! The sketch of an interior is in the arena's own coordinates, `a` along
//! its long side from gate to gate and `b` across, and lies on the floor:
//! a cell of the sketch is the column of cells over one floor cell. The
//! frame here turns those coordinates into the cells of the plan, for the
//! three places an arena can stand: the first rank arena and the
//! champion arena are long along z, the second rank arena along x.
//!
//! The places where defenders may stand are named as plan points
//! (`PointKind::DefenderPlace`) for the code that places them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, Direction};

use crate::arena_layout::ArenaLayout;
use crate::arena_sketch::{LONG, WIDE};
use crate::cell_box::CellBox;
use crate::plan_box::PlanBox;
use crate::plan_builder::PlanBuilder;
use crate::plan_part::PlanPart;
use crate::plan_point::PlanPoint;
use crate::point_kind::{PointKind, ARENA_PLACE_SLOTS};
use crate::sketch_cell::SketchCell;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How the sketch of an arena lies on its room.
#[derive(Clone, Copy)]
struct Frame {
  /// The low corner of the room's floor, `[x, y, z]`.
  lo: [i32; 3],
  /// Whether the long side runs along x.
  long_x: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Frame {
  /// The frame of the arena box `b`.
  ///
  /// # Panics
  ///
  /// When the box is not 21 by 15 on the floor.
  fn of(b: &PlanBox) -> Frame {
    let size = b.area.size();
    let long_x = size[0] == LONG;
    let (long, wide) = if long_x { (0, 2) } else { (2, 0) };
    assert!(
      size[long] == LONG && size[wide] == WIDE,
      "an arena is {LONG} by {WIDE}, not {size:?}"
    );
    Frame {
      lo: b.area.lo,
      long_x,
    }
  }

  /// The column `(x, z)` of the sketch cell `(a, b)`.
  fn column(&self, a: i32, b: i32) -> (i32, i32) {
    if self.long_x {
      (self.lo[0] + a, self.lo[2] + b)
    } else {
      (self.lo[0] + b, self.lo[2] + a)
    }
  }

  /// The horizontal direction of the step `(da, db)` of the sketch.
  fn direction(&self, (da, db): (i8, i8)) -> Direction {
    let (along, across) = if self.long_x {
      (Direction::East, Direction::South)
    } else {
      (Direction::South, Direction::East)
    };
    match (da, db) {
      (1, 0) => along,
      (-1, 0) => along.opposite(),
      (0, 1) => across,
      (0, -1) => across.opposite(),
      other => panic!("{other:?} is no step of a sketch"),
    }
  }
}

impl PlanBuilder {
  /// Dresses every arena of the stronghold with its interior and its
  /// stepped ceiling, and names its defender places.
  pub(crate) fn arena_interiors(&mut self) {
    for b in self.boxes.clone() {
      let arena = match b.part {
        PlanPart::FirstRank => 0,
        PlanPart::SecondRank => 1,
        PlanPart::Champion => 2,
        _ => continue,
      };
      self.dress_arena(&b, arena);
    }
  }

  /// One cell of the interior at `(x, y, z)`, which must be free.
  fn dress_cell(
    &mut self,
    (x, y, z): (i32, i32, i32),
    role: StrongholdRole,
  ) {
    let at = BlockPos::new(x, y, z);
    let held = self.grid.get(at);
    assert!(
      held == Some(StrongholdRole::Air),
      "the interior meets {held:?} at {at:?}"
    );
    self.fill(CellBox::new([x, y, z], [x, y, z]), role);
  }

  /// Dresses the arena `b` of rank `arena`.
  fn dress_arena(&mut self, b: &PlanBox, arena: u8) {
    let level = b.level;
    let variant = self.site.arena_variant(level, arena);
    let sketch = ArenaLayout::sketch(level, arena, variant);
    let frame = Frame::of(b);
    let feet = b.feet;
    for a in 0..LONG {
      for lane in 0..WIDE {
        let (x, z) = frame.column(a, lane);
        match sketch.cell(a, lane) {
          SketchCell::Free => {}
          SketchCell::Solid { h, tone } => {
            for y in feet..feet + i32::from(h) {
              let role = StrongholdRole::Dress { theme: level, tone };
              self.dress_cell((x, y, z), role);
            }
          }
          SketchCell::Ramp { da, db } => {
            let facing = frame.direction((da, db));
            let role = StrongholdRole::Stair { facing };
            self.dress_cell((x, feet, z), role);
          }
          SketchCell::Water => {
            self.dress_cell((x, feet, z), StrongholdRole::Water);
          }
          SketchCell::Lava => {
            self.dress_cell((x, feet, z), StrongholdRole::Lava);
          }
        }
        if sketch.cell(a, lane).is_liquid() {
          let under = BlockPos::new(x, feet - 1, z);
          let floor = self.grid.get(under);
          assert!(
            floor.is_some_and(|r| r.is_unbreakable() && r.is_floor()),
            "a liquid has no sealed floor at {under:?}: {floor:?}"
          );
        }
      }
    }
    for (n, &(a, lane, dy)) in sketch.places().iter().enumerate() {
      let (x, z) = frame.column(a, lane);
      let slot = arena * ARENA_PLACE_SLOTS
        + u8::try_from(n).expect("a few places fit u8");
      self.points.push(PlanPoint {
        kind: PointKind::DefenderPlace,
        level,
        slot,
        pos: BlockPos::new(x, feet + i32::from(dy), z),
      });
    }
    self.vault_arena(b);
  }

  /// The stepped ceiling of the arena `b`, in the material of its theme.
  fn vault_arena(&mut self, b: &PlanBox) {
    self.step_ceiling(b.area, Some(b.level));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::Frame;
  use haiku_core::Direction;

  #[test]
  fn r541_the_frame_turns_the_sketch_onto_the_room() {
    let along_z = Frame {
      lo: [-26, 10, -10],
      long_x: false,
    };
    assert_eq!(along_z.column(0, 7), (-19, -10));
    assert_eq!(along_z.column(20, 7), (-19, 10));
    assert_eq!(along_z.direction((1, 0)), Direction::South);
    assert_eq!(along_z.direction((0, -1)), Direction::West);
    let along_x = Frame {
      lo: [-10, 10, -26],
      long_x: true,
    };
    assert_eq!(along_x.column(0, 7), (-10, -19));
    assert_eq!(along_x.direction((-1, 0)), Direction::West);
    assert_eq!(along_x.direction((0, 1)), Direction::South);
  }
}
