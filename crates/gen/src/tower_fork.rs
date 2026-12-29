//! The Fork, the tower in the north east of the stage: two dark blades, and
//! between them a nave of violet glass from the ground to the crown, with
//! eleven bridges (docs/dragon_design.md, 5 and 19; R643).
//!
//! Some went up to sing, and it has the shape of what gives a choir its
//! note. It is the port of `fork` of the program, as row R643 of
//! docs/architecture.md amends it: the gallery reaches to the ends of the
//! blades, the horns stand on it, the door is as wide as its stair, and in
//! both blades, at the end that lies away from the bridge, are the rooms of
//! those who sang there. The figures are our own (APPROX, R643).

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

/// The inner and the outer wall of a blade, in blocks from the middle, and
/// half its length without the middle row (APPROX, R643).
const BLADE: (i32, i32, i32) = (5, 11, 10);

/// The highest cell of the horns, one under the rods (APPROX, R643).
const HORN_TOP: i32 = 120;

/// The rooms, with the signs of `StageRole::of_sign`: five rows from the
/// stairs to the end of a blade, five cells from the nave outward (APPROX,
/// R643). One book for three; two beds; a rug and the notes; a table at the
/// window; and what a choir leaves in a corner.
const ROOMS: [[&str; 5]; 5] = [
  [".....", "..h..", ".heh.", ".....", "p...p"],
  [".....", ".....", "Uu...", ".....", "Uu..B"],
  [".....", ".zzz.", ".zzz.", ".zzz.", "B.B.B"],
  [".....", ".....", "..h..", ".hTh.", "..t.."],
  [".....", "q....", ".....", "h...p", "T.Bqq"],
];

/// What its containers hold at first: nothing.
pub(crate) const STOCKS: &[([i32; 3], ShipStock)] = &[];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cells of the Fork.
pub(crate) fn fork() -> StageCells {
  let stone = &TowerStone::DARK;
  let mut cells = StageCells::default();
  cells.base(-11, 11, 11, stone);
  for storey in 0..STOREYS {
    blades(&mut cells, storey);
    nave(&mut cells, storey);
    if storey > 0 {
      bridge(&mut cells, storey);
    }
    doors_and_lamps(&mut cells, storey);
  }
  let (inner, outer, long) = BLADE;
  for a in [-1, 1] {
    for i in inner..=outer {
      let u = a * i;
      let roof = floor_of(STOREYS);
      cells.fill(u..=u, roof..=roof, -long..=long, StageRole::Dark);
    }
  }
  cells.crown([8, 9], 0, [2, 0], stone);
  horns(&mut cells);
  rooms(&mut cells);
  cells.balcony(3, 4, outer, stone);
  cells.balcony(1, 9, outer, stone);
  for storey in 0..STOREYS {
    // West and east in turn, each time in the inner half of a blade.
    let s = if storey % 2 == 0 { 1 } else { 3 };
    cells.flight(s, floor_of(storey), -8..=-6, -3, stone);
  }
  cells.pit();
  cells.doorway(8, StageRole::Dark, StageRole::Pillar);
  cells
}

/// The row of the middle of the bridge of a storey: north and south in turn.
fn bridge_row(storey: i32) -> i32 {
  if storey % 2 == 0 {
    -5
  } else {
    5
  }
}

/// The walls of both blades on one storey, with their windows, and the floor
/// between them.
fn blades(cells: &mut StageCells, storey: i32) {
  let f = floor_of(storey);
  let (inner, outer, long) = BLADE;
  for v in -long..=long {
    for i in inner..=outer {
      let side = i == inner || i == outer;
      let end = v.abs() == long;
      for a in [-1, 1] {
        if !side && !end {
          cells.put(a * i, f, v, StageRole::Dark);
          continue;
        }
        for up in 1..=8 {
          let window = match up {
            2..=5 if i == outer => matches!(v.abs(), 2 | 6),
            2..=6 if i == inner => v.abs() <= 1,
            2..=6 => end && i == 8,
            _ => false,
          };
          let role = if window {
            StageRole::Glass
          } else if side && end {
            StageRole::DarkEdge
          } else {
            StageRole::Dark
          };
          cells.put(a * i, f + up, v, role);
        }
      }
    }
  }
}

/// The two walls of violet glass between the blades, with a beam and its
/// lamps under each floor. The hall has its floor here too.
fn nave(cells: &mut StageCells, storey: i32) {
  let f = floor_of(storey);
  for u in -4..=4 {
    let post = u % 4 == 0;
    for v in [-8, 8] {
      let (wall, beam) = if post {
        (StageRole::Pillar, StageRole::Lamp)
      } else {
        (StageRole::Violet, StageRole::BeamX)
      };
      cells.fill(u..=u, f + 1..=f + 7, v..=v, wall);
      cells.put(u, f + 8, v, beam);
    }
  }
  if storey == 0 {
    cells.fill(-4..=4, f..=f, -9..=9, StageRole::Dark);
  }
}

/// The bridge of a storey from blade to blade, with its rails, open toward
/// the well.
fn bridge(cells: &mut StageCells, storey: i32) {
  let (f, z) = (floor_of(storey), bridge_row(storey));
  for u in -5..=5_i32 {
    for j in -2..=2_i32 {
      let (v, edge) = (z + j, j.abs() == 2);
      let stone = if edge {
        StageRole::BeamX
      } else {
        StageRole::Purpur
      };
      cells.put(u, f, v, stone);
      let gap = u.abs() <= 1 && v.abs() == 3;
      if edge && u.abs() < 5 && !gap {
        cells.put(u, f + 1, v, StageRole::Rail);
      }
    }
  }
}

/// The doors at both ends of the bridge, and the lamps of a storey.
fn doors_and_lamps(cells: &mut StageCells, storey: i32) {
  let (f, z) = (floor_of(storey), bridge_row(storey));
  for a in [-1, 1] {
    cells.fill(5 * a..=5 * a, f + 1..=f + 3, z - 1..=z + 1, StageRole::Air);
    for v in [-9, 9] {
      cells.put(10 * a, f + 7, v, StageRole::Lamp);
    }
    for (u, v) in [(6, 0), (9, 5), (9, -5)] {
      cells.put(a * u, f, v, StageRole::Lamp);
    }
  }
  if storey > 0 {
    cells.put(0, f, z, StageRole::Lamp);
  }
}

/// The two horns, in which the blades go on from the gallery to the top.
fn horns(cells: &mut StageCells) {
  let f = floor_of(STOREYS);
  let (_, outer, long) = BLADE;
  for i in outer - 2..=outer {
    let inward = outer - i;
    for h in f + 1..=HORN_TOP - 3 * inward {
      let slope = 0.35 + 0.15 * f64::from(inward);
      let reach = 10.0 - f64::from(h - f) * slope;
      for v in -long..=long {
        if f64::from(v.abs()) <= reach {
          for a in [-1, 1] {
            cells.put(a * i, h, v, StageRole::Dark);
          }
        }
      }
    }
  }
  for a in [-1, 1] {
    cells.put(a * outer, HORN_TOP, 0, StageRole::Rod);
  }
}

/// The rooms at the ends of both blades, on the side away from the bridge:
/// another pair on each storey, five pairs in turn.
fn rooms(cells: &mut StageCells) {
  for storey in 0..STOREYS {
    let f = floor_of(storey);
    let away = -bridge_row(storey).signum();
    for (a, room) in [(-1, storey), (1, storey + 2)] {
      let drawn = ROOMS[room.rem_euclid(5) as usize];
      for (v, row) in (5..).zip(drawn) {
        for (u, sign) in (6..).zip(row.chars()) {
          for (up, &role) in (1..).zip(StageRole::of_sign(sign)) {
            cells.put(a * u, f + up, away * v, role);
          }
        }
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
  use crate::stage_proof::{port_hash, roles_of};

  #[test]
  fn r643_the_fork_is_that_of_the_program() {
    let cells = fork();
    assert_eq!(
      roles_of(&cells),
      "beam_x 374 blanket 10 brittle 25 candle 5 chair 34 crate 12 \
       dark 14974 dark_edge 827 glass 994 lamp 194 lectern 5 obsidian 245 \
       pillar 496 pillow 10 pot 14 purpur 352 rail 165 rail_dark 44 rod 4 \
       rug 45 shelf 72 table 14 up_e_dark 16 up_n_dark 172 up_s_dark 160 \
       violet 972"
    );
    assert_eq!(port_hash(&cells, 0), "44b3110094b5a8e4");
  }

  #[test]
  fn r643_no_two_storeys_of_the_fork_in_a_row_are_alike() {
    let cells = fork();
    let room = |storey: i32, a: i32| {
      let (f, away) = (floor_of(storey), -bridge_row(storey).signum());
      let mut out = Vec::new();
      for v in 5..=9 {
        for u in 6..=10 {
          out.push(cells.at(a * u, f + 1, away * v));
        }
      }
      out
    };
    for storey in 1..STOREYS {
      let (here, below) = (room(storey, -1), room(storey - 1, -1));
      assert_ne!(here, below, "the west of storey {storey}");
      assert_ne!(here, room(storey, 1), "both sides of storey {storey}");
    }
  }
}
