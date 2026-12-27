//! Shelters: which places are in a shelter (villager document, 16.1 and
//! 16.8; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};

use haiku_core::{BlockPos, Direction};

use crate::door_watch::DoorWatch;
use crate::nav_view::NavView;
use crate::room::Room;
use crate::stand::Stand;
use crate::step_rules::{side_between, StepRules};
use crate::walk::{open_value, same_door};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most cells that a look at one space takes (villager document, 16.1,
/// Shelter). APPROX: a larger space is no shelter, as a drop is a trap when
/// the limit is met (16.11).
const MOST_CELLS: usize = 512;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What one search has found out about the spaces that it came through. It
/// looks at each space once, however many cells of it are asked for.
pub(crate) struct Shelters<'a, 'w> {
  /// The world, as a way finder reads it.
  view: &'a NavView<'w>,
  /// The steps that lead out of a space.
  rules: StepRules,
  /// The doors that villagers have opened and that close again. They count
  /// as closed, or the house of one that has just come in would be open.
  doors: &'a [DoorWatch],
  /// The cells of what the villager fears.
  threats: Vec<BlockPos>,
  /// The answer for each cell that belongs to a space it has seen.
  known: HashMap<BlockPos, Room>,
  /// The cells that it has looked at.
  looked: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a, 'w> Shelters<'a, 'w> {
  /// Knows nothing yet about the spaces in `view`, for a body that walks by
  /// `rules` and fears what is in the cells `threats`. The villagers put the
  /// `doors` back soon.
  pub(crate) fn new(
    view: &'a NavView<'w>,
    rules: StepRules,
    doors: &'a [DoorWatch],
    threats: Vec<BlockPos>,
  ) -> Shelters<'a, 'w> {
    Shelters {
      view,
      rules: rules.enclosing(),
      doors,
      threats,
      known: HashMap::new(),
      looked: 0,
    }
  }

  /// The cells that all looks together have taken.
  pub(crate) fn looked(&self) -> usize {
    self.looked
  }

  /// What the space is like in which the place `at` lies: "A roofed cell
  /// from which every way out is closed by walls or closed doors" (villager
  /// document, 16.1). A place under the open sky costs one look at the sky.
  ///
  /// APPROX: a way out is one that leads under the open sky, and the answer
  /// holds for every cell of the space.
  pub(crate) fn room_at(&mut self, at: Stand) -> Room {
    if !self.is_roofed(at) {
      return Room::Open;
    }
    if let Some(&room) = self.known.get(&at.cell) {
      return room;
    }
    let mut seen = HashSet::from([at.cell]);
    let mut space = vec![at];
    let mut next = 0;
    let closed = loop {
      let Some(&stand) = space.get(next) else {
        break true;
      };
      let leads_out = !self.is_roofed(stand)
        || self.known.get(&stand.cell) == Some(&Room::Open);
      if next >= MOST_CELLS || leads_out {
        break false;
      }
      next += 1;
      let steps = self.rules.steps_from(self.view, stand);
      for step in steps.into_iter().flatten() {
        if !self.closes(stand, step.to) && seen.insert(step.to.cell) {
          space.push(step.to);
        }
      }
    };
    self.looked += next;
    let room = if !closed {
      Room::Open
    } else if space.iter().any(|stand| self.is_feared(stand.cell)) {
      Room::Invaded
    } else {
      Room::Safe
    };
    for stand in space {
      self.known.entry(stand.cell).or_insert(room);
    }
    room
  }

  /// Whether the cell `cell` is in or beside a space that it knows to be a
  /// shelter, about at the height of its floor.
  pub(crate) fn borders(&self, cell: BlockPos) -> bool {
    let sides = Direction::HORIZONTAL.map(|side| cell.offset(side));
    sides.into_iter().chain([cell]).any(|at| {
      let levels = [at, at.add(0, 1, 0), at.add(0, -1, 0)];
      levels.iter().any(|at| self.known.get(at) == Some(&Room::Safe))
    })
  }

  /// Whether something is over the place `at`.
  fn is_roofed(&self, at: Stand) -> bool {
    self.view.has_roof(at.cell.add(0, 1, 0))
  }

  /// Whether something that the villager fears is in the cell `cell`, or a
  /// jump over it.
  fn is_feared(&self, cell: BlockPos) -> bool {
    self.threats.iter().any(|at| {
      (at.x, at.z) == (cell.x, cell.z) && (at.y - cell.y).abs() <= 1
    })
  }

  /// Whether the step from `from` to `to` leads through a door that a
  /// villager has moved and that stands in the way once it is put back.
  pub(crate) fn closes(&self, from: Stand, to: Stand) -> bool {
    let Some(side) = side_between(from.cell, to.cell) else {
      return false;
    };
    self.doors.iter().any(|watch| {
      let side = if same_door(watch.door, from.cell) {
        side
      } else if same_door(watch.door, to.cell) {
        (side + 2) % 4
      } else {
        return false;
      };
      let moved = open_value(self.view.world(), watch.door)
        .is_some_and(|value| value != watch.was);
      let back = self.view.toggled(watch.door);
      moved && back.is_some_and(|door| door.blocks_side(side))
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::nav_block::PX;
  use crate::stand::tests::{put, room};
  use crate::step_rules::tests::put_door;
  use haiku_content::{BlockKind, RockKind, WoodType};
  use haiku_core::EntityId;
  use haiku_world::World;

  /// The block the tests build with.
  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

  /// The room without its roof but over the columns 2 to 8 along x and z,
  /// where walls make a house of it, with an oak door in the west wall in
  /// the column (2, 3) that has its panel at the outer side.
  pub(crate) fn hut() -> World {
    let mut w = room();
    for x in 0_i32..16 {
      for z in 0_i32..16 {
        let (near, far) = (x.min(z), x.max(z));
        if near < 2 || far > 8 {
          put(&mut w, (x, 70, z), BlockKind::Air);
        } else if near == 2 || far == 8 {
          for y in 64..70 {
            put(&mut w, (x, y, z), STONE);
          }
        }
      }
    }
    put_door(&mut w, 2, BlockKind::WoodDoor(WoodType::Oak), 1);
    w
  }

  /// The place on the floor in the column (`x`, `z`).
  fn floor(x: i32, z: i32) -> Stand {
    Stand::ground(x, 64 * PX, z)
  }

  /// What a careful adult thinks of the places `at`, when the villagers put
  /// back the `doors` and `threats` are in those cells. Also tells how many
  /// cells that took.
  fn rooms(
    w: &World,
    at: &[Stand],
    doors: &[DoorWatch],
    threats: Vec<BlockPos>,
  ) -> (Vec<Room>, usize) {
    let view = NavView::new(w);
    let rules = StepRules::careful(1.95);
    let mut shelters = Shelters::new(&view, rules, doors, threats);
    let found = at.iter().map(|&at| shelters.room_at(at)).collect();
    (found, shelters.looked())
  }

  #[test]
  fn r577_a_house_with_its_door_closed_is_a_shelter() {
    // Villager document 16.1, Shelter. The cell of the doorway is inside.
    let mut w = hut();
    let at = [floor(5, 5), floor(3, 3), floor(2, 3), floor(1, 3)];
    let (found, looked) = rooms(&w, &at, &[], Vec::new());
    assert_eq!(found, [Room::Safe, Room::Safe, Room::Safe, Room::Open]);
    assert_eq!(looked, 26, "5 by 5 cells and the doorway, once");
    // Open, it is none, unless a villager is about to close it.
    let door = BlockPos::new(2, 64, 3);
    assert!(w.use_switch(door));
    let (found, _) = rooms(&w, &at[..1], &[], Vec::new());
    assert_eq!(found, [Room::Open]);
    let watch = DoorWatch {
      door,
      was: 0,
      opener: EntityId(1),
      left: None,
    };
    let (found, _) = rooms(&w, &at[..1], &[watch], Vec::new());
    assert_eq!(found, [Room::Safe]);
  }

  #[test]
  fn r577_a_house_with_a_zombie_in_it_is_no_shelter() {
    let w = hut();
    for (cell, want) in [
      (BlockPos::new(6, 64, 6), Room::Invaded),
      (BlockPos::new(6, 65, 6), Room::Invaded),
      (BlockPos::new(12, 64, 6), Room::Safe),
    ] {
      let (found, _) = rooms(&w, &[floor(4, 4)], &[], vec![cell]);
      assert_eq!(found, [want], "at {cell:?}");
    }
  }

  #[test]
  fn r577_a_hole_in_the_wall_or_the_roof_ends_a_shelter() {
    let at = [floor(4, 4)];
    let mut w = hut();
    put(&mut w, (8, 64, 5), BlockKind::Air);
    let (found, _) = rooms(&w, &at, &[], Vec::new());
    assert_eq!(found, [Room::Safe], "nobody gets through one cell");
    put(&mut w, (8, 65, 5), BlockKind::Air);
    let (found, _) = rooms(&w, &at, &[], Vec::new());
    assert_eq!(found, [Room::Open]);
    let mut w = hut();
    put(&mut w, (5, 70, 5), BlockKind::Air);
    let (found, _) = rooms(&w, &at, &[], Vec::new());
    assert_eq!(found, [Room::Open], "it rains in");
  }
}
