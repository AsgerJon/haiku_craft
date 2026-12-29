//! The Stack, the tower in the south west of the stage: twelve houses, each
//! a quarter turn on from the one below (docs/dragon_design.md, 5 and 19;
//! R643).
//!
//! Some went up to cook for the others, and they moved in: one climbs
//! through other people's rooms. Each house stands out over the one below on
//! two sides and leaves its roof free on the two others, as a ledge with a
//! door. It is the port of `stack` of the program, as row R643 of
//! docs/architecture.md amends it: nothing stands over the holes of the
//! stairs, both long walls have windows, over each door to a ledge is a
//! light as wide as the door, the corner beside it is lived in, and the
//! ledges have a rail at their ends too. The figures are our own (APPROX,
//! R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::ShipStock;

use crate::stage_cells::{floor_of, turn, StageCells, STOREYS};
use crate::stage_role::StageRole;
use crate::tower_stone::TowerStone;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The west and the east wall of a house before it is turned, and the row of
/// its south wall, which is as far from the middle as the north one (APPROX,
/// R643).
const HOUSE: (i32, i32, i32) = (-12, 6, 9);

/// What the walls of the houses are built of, six in turn from the lowest
/// up (APPROX, R643).
const WALLS: [StageRole; 6] = [
  StageRole::Plank,
  StageRole::Bricks,
  StageRole::Purpur,
  StageRole::Plank,
  StageRole::Dark,
  StageRole::Bricks,
];

/// The rooms, one for each house, with the signs of `StageRole::of_sign`:
/// from the column -11 to the column -5, and from the row -1 to the row 8
/// (APPROX, R643). The last two signs of the first two rows stay free, since
/// the stair from below comes up there.
const ROOMS: [[&str; 10]; 12] = [
  // Boots and lanterns.
  [
    ".......", "h......", "h......", "h......", "qq....p", "q.....p",
    ".......", "b.....q", "bb....q", "b..*...",
  ],
  // The kitchen.
  [
    ".......", "k......", "k......", "k..TT..", "p..Tt..", "b..TT..",
    "b......", "b......", "BB.....", "BB..*..",
  ],
  // The long table.
  [
    ".......", "..h.h..", ".TTtTT.", "..h.h..", ".......", "..h.h..",
    ".TTtTT.", "....h..", ".......", "p..*..p",
  ],
  // Eight bunks.
  [
    ".......", "Uu.....", ".......", "Uu...uU", ".......", "Uu...uU",
    ".......", "Uu...uU", ".......", "Uu.*.pt",
  ],
  // The children.
  [
    ".......", "Uu.....", "....zzz", "Uu..zzz", "....zpz", "Uu..zzz",
    ".......", "B..hT..", "B...t..", "B..*...",
  ],
  // The wing maker.
  [
    ".......", "yy.....", "y...TT.", "....Tt.", "y...TT.", "y...h..",
    ".......", "qBBB...", "q......", "...*..p",
  ],
  // Oil and wicks.
  [
    ".......", ".......", "bb..bb.", "bb..bb.", ".......", "bb..bb.",
    "bb..bb.", "c......", "c......", "...*...",
  ],
  // The school.
  [
    ".......", "TTTTT..", ".......", "h.h.h..", ".......", "h.h.h..",
    ".......", "B.....B", "B.....B", "B..*..B",
  ],
  // One who was ill.
  [
    ".......", ".......", ".......", "pUu....", ".Uu.h..", ".......",
    "...T...", "...t...", ".......", "p..*...",
  ],
  // Two who sang.
  [
    ".......", "Uu.....", "Uu.....", "....h..", "....T..", "p...t..",
    "....h..", ".......", "BB.....", "...*...",
  ],
  // The watch.
  [
    ".......", "th.....", ".......", ".......", ".......", ".......",
    "th.TTT.", "...TtT.", "...h...", "B..*..B",
  ],
  // Empty and swept.
  [
    ".......", ".......", ".......", ".......", "...e...", ".......",
    ".......", ".......", "p......", ".......",
  ],
];

/// The corner of each house beside the door to the ledge, drawn as `ROOMS`
/// is: from the column 2 to the column 5, and from the row 4 to the row 8
/// (APPROX, R643).
const NOOKS: [[&str; 5]; 12] = [
  ["....", "...q", "...q", "...b", "..bb"],
  ["....", "....", ".hTh", ".hth", "...."],
  ["....", "...T", "...T", "...b", "..Bb"],
  ["....", "...h", "...h", "....", ".B.B"],
  ["....", "..zz", "..zz", "...q", "..qp"],
  ["....", "...y", "..yy", "....", "qTTt"],
  ["....", "..bb", "..bb", "....", "...."],
  ["....", "..BB", "....", "..hT", "...t"],
  ["....", "...b", "...T", "...t", "...."],
  ["....", ".zzz", ".zhz", ".zzz", "...B"],
  ["....", "...q", "..ht", "....", "..qq"],
  ["....", "....", "....", "....", "...."],
];

/// What its containers hold at first: the rule of the house in the room that
/// is empty and swept, and two chests of arrows among the oil
/// (docs/dragon_design.md, 9.2).
pub(crate) const STOCKS: &[([i32; 3], ShipStock)] = &[
  ([3, 93, 8], ShipStock::HouseRule),
  ([11, 53, -7], ShipStock::OilLeft),
  ([11, 53, -6], ShipStock::OilRight),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cells of the Stack.
pub(crate) fn stack() -> StageCells {
  let stone = &TowerStone::PALE;
  let (west, east, south) = HOUSE;
  let mut cells = StageCells::default();
  cells.base(west, east, south, stone);
  for storey in 0..STOREYS {
    shell(&mut cells, storey);
    well(&mut cells, storey);
    furnish(&mut cells, storey, &ROOMS[storey as usize], [-11, -1]);
    furnish(&mut cells, storey, &NOOKS[storey as usize], [2, 4]);
    if storey > 0 {
      ledge(&mut cells, storey);
    }
  }
  cells.crown([8, 8], 0, [3, 2], stone);
  roof(&mut cells);
  for storey in 0..STOREYS {
    cells.flight(storey, floor_of(storey), 4..=6, -3, stone);
  }
  cells.pit();
  cells.doorway(south, StageRole::Log, StageRole::Log);
  mast(&mut cells);
  cells
}

/// Puts `role` into the cell `[u, h, v]` of the house on `storey`: `h` over
/// its floor, `u` and `v` before the house is turned. Each is turned by one
/// quarter more than the one below.
fn set(
  cells: &mut StageCells,
  storey: i32,
  [u, h, v]: [i32; 3],
  role: StageRole,
) {
  let (u, v) = turn(u, v, storey);
  cells.put(u, floor_of(storey) + h, v, role);
}

/// Floor, walls with their windows and ceiling of the house on `storey`, and
/// the walls round the well.
fn shell(cells: &mut StageCells, storey: i32) {
  let wall = WALLS[(storey % 6) as usize];
  let boards = if wall == StageRole::Plank {
    StageRole::Bricks
  } else {
    StageRole::Log
  };
  let (west, east, south) = HOUSE;
  for u in west..=east {
    for v in -south..=south {
      let long = u == west || u == east;
      let short = v.abs() == south;
      let away = u.abs().max(v.abs());
      if away >= 3 || storey == 0 {
        let floor = if long || short {
          StageRole::Purpur
        } else {
          boards
        };
        set(cells, storey, [u, 0, v], floor);
      }
      let window = (long && matches!(v, -5 | -4 | 0 | 1 | 5 | 6))
        || (short && matches!(u, -9 | -8 | 0 | 1));
      for h in 1..=7 {
        let role = match h {
          _ if long && short => StageRole::Log,
          3..=5 if window => StageRole::Glass,
          _ if long || short => wall,
          _ if away == 3 => StageRole::Bricks,
          _ => StageRole::Air,
        };
        set(cells, storey, [u, h, v], role);
      }
      if away >= 3 {
        let roof = if long || short {
          StageRole::Purpur
        } else {
          StageRole::Log
        };
        set(cells, storey, [u, 8, v], roof);
      }
    }
  }
}

/// The door to the well on `storey`, or in the hall all four of them, and
/// the lamps in its corners.
fn well(cells: &mut StageCells, storey: i32) {
  for t in -1..=1 {
    for h in 1..=3 {
      set(cells, storey, [-3, h, t], StageRole::Air);
      if storey == 0 {
        for (u, v) in [(t, 3), (t, -3), (3, t)] {
          set(cells, storey, [u, h, v], StageRole::Air);
        }
      }
    }
  }
  for u in [-3, 3] {
    for v in [-3, 3] {
      set(cells, storey, [u, 4, v], StageRole::Lamp);
    }
  }
}

/// Puts what `drawn` shows on the floor of the house on `storey`. Its first
/// sign lies in the column and the row `corner`.
fn furnish(
  cells: &mut StageCells,
  storey: i32,
  drawn: &[&str],
  corner: [i32; 2],
) {
  let [west, north] = corner;
  for (v, row) in (north..).zip(drawn) {
    for (u, sign) in (west..).zip(row.chars()) {
      for (h, &role) in (1..).zip(StageRole::of_sign(sign)) {
        set(cells, storey, [u, h, v], role);
      }
    }
  }
}

/// The ledge on two sides of the house on `storey`, which is the roof of the
/// house below: its rail, with a gap before the door, and the door with the
/// light over it, which takes the place of the window in that wall.
fn ledge(cells: &mut StageCells, storey: i32) {
  for u in -9..=9_i32 {
    for v in -6..=12 {
      let outside = v > 9 || u > 6;
      let edge = v == -6 || v == 12 || u.abs() == 9;
      if outside && edge && u.abs() > 1 {
        set(cells, storey, [u, 1, v], StageRole::Rail);
      }
    }
  }
  for u in -1..=1 {
    for h in 1..=5 {
      let role = if h <= 3 {
        StageRole::Air
      } else {
        StageRole::Glass
      };
      set(cells, storey, [u, h, 9], role);
    }
  }
}

/// The roof of the last house in the south of the gallery: a ledge with a
/// rail, over which the plank of that side reaches.
fn roof(cells: &mut StageCells) {
  let f = floor_of(STOREYS);
  for u in -9..=9_i32 {
    for v in 10..=12 {
      if (v == 12 || u.abs() == 9) && u.abs() > 1 {
        cells.put(u, f + 1, v, StageRole::Rail);
      }
    }
  }
  cells.fill(-1..=1, f..=f, 13..=14, StageRole::Purpur);
}

/// A mast at the edge of the gallery, and a rag on it.
fn mast(cells: &mut StageCells) {
  let f = floor_of(STOREYS);
  cells.fill(7..=7, f + 1..=114, -8..=-8, StageRole::Log);
  cells.put(7, 115, -8, StageRole::Rod);
  cells.fill(2..=6, 114..=114, -8..=-8, StageRole::Log);
  cells.fill(2..=6, 112..=113, -8..=-8, StageRole::Cloth);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stage_proof::{port_hash, roles_of};

  #[test]
  fn r643_the_stack_is_that_of_the_program() {
    let cells = stack();
    assert_eq!(
      roles_of(&cells),
      "bale 8 barrel 33 blanket 15 bricks 6218 brittle 25 candle 16 \
       chair 33 chest 2 cloth 10 crate 15 dark 814 glass 724 lamp 56 \
       lectern 1 log 3098 obsidian 245 pillar 70 pillow 15 plank 1589 \
       pot 13 purpur 3166 rail 502 rod 14 rug 23 shelf 78 stove 3 \
       table 54 up_e 88 up_n 100 up_s 88 up_w 72"
    );
    assert_eq!(port_hash(&cells, 0), "c111c063a045e686");
  }

  #[test]
  fn r643_the_stocks_of_the_stack_lie_in_its_chests_and_on_its_lectern() {
    let cells = stack();
    for ([u, h, v], stock) in STOCKS {
      let (storey, holder) = match stock {
        ShipStock::HouseRule => (11, StageRole::Lectern),
        ShipStock::OilLeft | ShipStock::OilRight => (6, StageRole::Chest),
        _ => panic!("{stock:?} does not lie in the Stack"),
      };
      assert_eq!(*h, floor_of(storey) + 1, "{stock:?}");
      assert_eq!(cells.at(*u, *h, *v), Some(holder), "{stock:?}");
    }
  }

  #[test]
  fn r643_over_each_door_to_a_ledge_is_a_light_as_wide_as_the_door() {
    let cells = stack();
    for storey in 1..STOREYS {
      let row = |h: i32| {
        [-2, -1, 0, 1, 2].map(|u| {
          let (u, v) = turn(u, 9, storey);
          cells.at(u, floor_of(storey) + h, v)
        })
      };
      let wall = Some(WALLS[(storey % 6) as usize]);
      let (air, pane) = (Some(StageRole::Air), Some(StageRole::Glass));
      for h in 1..=3 {
        let door = [wall, air, air, air, wall];
        assert_eq!(row(h), door, "storey {storey}, {h} over its floor");
      }
      for h in 4..=5 {
        let light = [wall, pane, pane, pane, wall];
        assert_eq!(row(h), light, "storey {storey}, {h} over its floor");
      }
      assert_eq!(row(6), [wall; 5], "storey {storey}, the wall over it");
    }
  }

  #[test]
  fn r643_every_piece_of_furniture_in_the_stack_stands_on_a_floor() {
    let cells = stack();
    for storey in 0..STOREYS {
      let rooms = &ROOMS[storey as usize][..];
      let nooks = &NOOKS[storey as usize][..];
      for (drawn, west, north) in [(rooms, -11, -1), (nooks, 2, 4)] {
        for (v, row) in (north..).zip(drawn) {
          for (u, sign) in (west..).zip(row.chars()) {
            if sign == '.' {
              continue;
            }
            let (x, z) = turn(u, v, storey);
            let floor = cells.at(x, floor_of(storey), z);
            assert!(
              floor.is_some_and(StageRole::is_cube),
              "storey {storey}: {sign:?} at {u} {v} stands on {floor:?}"
            );
          }
        }
      }
    }
  }
}
