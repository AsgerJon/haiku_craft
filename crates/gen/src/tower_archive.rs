//! The Archive, the tower in the north west of the stage: a square, stern
//! tower in three stages, with lancet windows and shelves
//! (docs/dragon_design.md, 5 and 19; R643).
//!
//! Some went up to write. Along the two walls that the stairs leave free
//! stand the shelves, and between the well and one of them is a place for
//! those who worked there, another one on each storey. It is the port of
//! `archive` of the program, as row R643 of docs/architecture.md amends it:
//! its stages are a step apart, so that the narrowest has room at its
//! stairs, the first flight begins beside the door, and the last one ends
//! where the stair of the crown begins. The figures are our own (APPROX,
//! R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::ShipStock;

use crate::stage_cells::{floor_of, StageCells, STOREYS};
use crate::stage_role::StageRole;
use crate::tower_stone::TowerStone;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The blocks from the middle to the wall on each storey, and to the edge of
/// the gallery (APPROX, R643).
const WALLS: [i32; 13] = [11, 11, 11, 11, 11, 10, 10, 10, 10, 9, 9, 9, 9];

/// The places of those who worked here, one for each storey, with the signs
/// of `StageRole::of_sign`: three rows from the well to the wall, seven
/// cells along the wall that comes after that of the stair (APPROX, R643).
/// What stands beside a lectern is part of the plan: it leaves two free
/// cells on the side of the reader, and that is how `stage_paint.rs` finds
/// its front.
const DESKS: [[&str; 3]; 12] = [
  // The hall: what came up the grand stair and was carried no further.
  [".......", "qq...bb", "q....bb"],
  // One reads out, two write.
  [".t.e.t.", ".h...h.", "......."],
  // The long table.
  ["..h.h..", ".TtTtT.", "..h.h.."],
  // A study behind shelves.
  [".......", "BBB.BBB", "th.zzzB"],
  // Here books were bound.
  ["qq...yy", "..TTt..", "...h..."],
  // One slept beside his work.
  [".......", "th..uU.", "...zzz."],
  // The great table, for maps.
  ["..h....", ".TTTTT.", ".tTTTt."],
  // Two who did not agree, and the book between them.
  [".......", "hT...Th", ".t.e.t."],
  // The Tally, in a niche of books.
  ["..BeB..", "..zzz..", "t.zzz.t"],
  // Cloth, oil and boards for the next books.
  [".......", "yy.b.qq", "......."],
  // The last table, for two.
  [".......", ".hTtTh.", "..zzz.."],
  // Nobody writes here: one sits on the rug and looks out.
  [".......", "p.zzz.p", "..zzz.."],
];

/// The storeys at which the tower steps back, with a door to the ledge.
const LEDGES: [i32; 2] = [5, 9];

/// The storeys with a balcony, on the side that looks at the middle.
const BALCONIES: [i32; 2] = [4, 8];

/// The side on which the first flight climbs: the west, left of the door.
const FIRST_SIDE: i32 = 3;

/// What its containers hold at first: the Tally on its lectern
/// (docs/dragon_design.md, 9.2).
pub(crate) const STOCKS: &[([i32; 3], ShipStock)] =
  &[([0, 69, -5], ShipStock::Tally)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The blocks from the middle to the wall of `storey`.
fn wall_of(storey: i32) -> i32 {
  WALLS[storey as usize]
}

/// The cells of the Archive.
pub(crate) fn archive() -> StageCells {
  let stone = &TowerStone::PALE;
  let mut cells = StageCells::default();
  cells.base(-11, 11, 11, stone);
  for storey in 0..STOREYS {
    walls(&mut cells, storey);
    if storey > 0 {
      floor(&mut cells, storey);
    }
    furniture(&mut cells, storey);
    cells.shaft(storey, storey + 1);
  }
  cells.crown([8, 8], FIRST_SIDE, [2, 0], stone);
  for storey in 0..STOREYS {
    let low = wall_of(storey).min(wall_of(storey + 1));
    let lane = low - 3..=low - 1;
    cells.flight(FIRST_SIDE + storey, floor_of(storey), lane, -4, stone);
  }
  cells.pit();
  cells.doorway(11, StageRole::Purpur, StageRole::Pillar);
  for storey in LEDGES {
    for t in -1..=1 {
      for h in 1..=3 {
        let (at, r) = (floor_of(storey) + h, wall_of(storey));
        cells.sput(2, t, at, r, StageRole::Air);
      }
    }
  }
  for storey in BALCONIES {
    cells.balcony(1, storey, wall_of(storey), stone);
  }
  buttresses(&mut cells);
  cells
}

/// The four walls of a storey, with their windows, up to the band under the
/// next floor. The hall has its floor here too.
fn walls(cells: &mut StageCells, storey: i32) {
  let (f, r) = (floor_of(storey), wall_of(storey));
  for u in -r..=r {
    for v in -r..=r {
      if u.abs().max(v.abs()) < r {
        if storey == 0 {
          cells.put(u, f, v, StageRole::Bricks);
        }
        continue;
      }
      let t = if u.abs() == r { v } else { u };
      let window = t.abs() <= r - 3 && t % 4 == 0;
      for up in 1..=8 {
        let role = match up {
          8 => StageRole::Purpur,
          2..=6 if window => StageRole::Glass,
          _ if t.abs() >= r - 1 => StageRole::Pillar,
          _ => StageRole::Bricks,
        };
        cells.put(u, f + up, v, role);
      }
    }
  }
}

/// The floor of a storey over the hall, with its lamps, and the ledge where
/// the tower steps back.
fn floor(cells: &mut StageCells, storey: i32) {
  let (f, r) = (floor_of(storey), wall_of(storey));
  let below = wall_of(storey - 1);
  for u in -below..=below {
    for v in -below..=below {
      let away = u.abs().max(v.abs());
      if away >= 3 {
        let stone = if away < r {
          StageRole::Bricks
        } else {
          StageRole::Purpur
        };
        cells.put(u, f, v, stone);
      }
    }
  }
  for u in [2 - r, r - 2] {
    for v in [2 - r, r - 2] {
      cells.put(u, f, v, StageRole::Lamp);
    }
  }
  for a in [-5, 5] {
    cells.put(a, f, 0, StageRole::Lamp);
    cells.put(0, f, a, StageRole::Lamp);
  }
}

/// The shelves on the two walls that the stairs leave free, open for the
/// doors to ledges and balconies, and the place of those who worked there.
fn furniture(cells: &mut StageCells, storey: i32) {
  let (f, r) = (floor_of(storey), wall_of(storey));
  let s = FIRST_SIDE + storey;
  for (wall, with_door) in [(s + 1, false), (s + 2, true)] {
    for t in 4 - r..=r - 4 {
      if t % 4 == 0 || (with_door && t.abs() <= 1) {
        continue;
      }
      for up in 1..=3 {
        cells.sput(wall, t, f + up, r - 1, StageRole::Shelf);
      }
    }
  }
  for (r, row) in (5..).zip(DESKS[storey as usize]) {
    for (t, sign) in (-3..).zip(row.chars()) {
      for (up, &role) in (1..).zip(StageRole::of_sign(sign)) {
        cells.sput(s + 1, t, f + up, r, role);
      }
    }
  }
}

/// The buttresses at the corners, and the posts with a rod on the ledges and
/// at the corners of the gallery.
fn buttresses(cells: &mut StageCells) {
  for a in [-1, 1] {
    for b in [-1, 1] {
      for i in 10..=13_i32 {
        for j in 10..=13 {
          if i.max(j) > 11 && i + j < 26 {
            let high = 149 - 10 * i.max(j) - 6 * (i + j - 22);
            let (u, v) = (a * i, b * j);
            cells.fill(u..=u, 5..=high, v..=v, StageRole::Bricks);
          }
        }
      }
      let posts = [
        (11, floor_of(LEDGES[0]), 5),
        (10, floor_of(LEDGES[1]), 5),
        (9, floor_of(STOREYS), 2),
      ];
      for (r, f, high) in posts {
        let (u, v) = (a * r, b * r);
        cells.fill(u..=u, f + 1..=f + high, v..=v, StageRole::Pillar);
        cells.put(u, f + high + 1, v, StageRole::Rod);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stage_cells::side;
  use crate::stage_proof::{port_hash, roles_of};

  #[test]
  fn r643_the_archive_is_that_of_the_program() {
    let cells = archive();
    assert_eq!(
      roles_of(&cells),
      "bale 4 barrel 5 blanket 1 bricks 11690 brittle 25 candle 14 \
       chair 14 crate 7 glass 905 lamp 144 lectern 3 obsidian 245 \
       pillar 1424 pillow 1 pot 2 purpur 2265 rail 259 rod 14 rug 21 \
       shelf 699 table 31 up_e 88 up_n 116 up_s 72 up_w 72"
    );
    assert_eq!(port_hash(&cells, 0), "e16e1d2edcb6d327");
  }

  #[test]
  fn r643_no_two_storeys_of_the_archive_are_alike() {
    let cells = archive();
    // What stands on the floor of a storey, as one sees it from its stair.
    let room = |storey: i32| {
      let mut out = Vec::new();
      for r in 4..=7 {
        for t in -4..=4 {
          let (u, v) = side(FIRST_SIDE + storey + 1, t, r);
          let role = cells.at(u, floor_of(storey) + 1, v);
          out.push(role.filter(|&role| role != StageRole::Air));
        }
      }
      out
    };
    for storey in 0..STOREYS {
      let here = room(storey);
      let things = here.iter().flatten().count();
      assert!(things >= 5, "storey {storey} has {things} things");
      for below in 0..storey {
        assert_ne!(here, room(below), "the storeys {below} and {storey}");
      }
    }
  }

  #[test]
  fn r643_the_tally_lies_on_the_lectern_of_storey_eight() {
    let cells = archive();
    let [([u, h, v], stock)] = STOCKS else {
      panic!("the Archive holds one stock");
    };
    assert_eq!(*stock, ShipStock::Tally);
    assert_eq!(*h, floor_of(8) + 1);
    assert_eq!(cells.at(*u, *h, *v), Some(StageRole::Lectern));
  }
}
