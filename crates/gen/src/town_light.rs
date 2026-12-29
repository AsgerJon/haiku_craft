//! The lighthouse of the harbour, on its south west mole
//! (docs/dragon_design.md, 9 and 19; R642): seven storeys, a flight from
//! each to the next round the four sides, and the room of the light, whose
//! lamp is the one light that nobody can mistake.
//!
//! It is 17 across and not 13 as in the design. The owner wants room at the
//! ends of a stair, and with 13 a flight of five steps had 3 free cells
//! before its foot and behind its head. Now it has 5. So the light stands
//! two layers higher too, or the walk round it would hide it from the cloth.
//! All measures are our own (APPROX, R642).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::town_role::TownRole;
use crate::town_rooms::KEEPER;
use crate::town_sketch::{side, step_of, TownSketch, GROUND, MOLE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The column of its middle.
const MIDDLE: (i32, i32) = (-MOLE, MOLE);

/// The storeys under the room of the light, and the layers of each: five
/// steps bring one up by five.
const STOREYS: i32 = 7;

/// See `STOREYS`.
const HIGH: i32 = 5;

/// The blocks from its middle to its wall.
const WALL: i32 = 8;

/// The two lanes of every flight, in blocks from the middle.
const LANES: [i32; 2] = [6, 7];

/// The layer of the floor of the room of the light.
const LIGHT_FLOOR: i32 = GROUND + STOREYS * HIGH;

/// The layers from that floor to the roof.
const LIGHT_HIGH: i32 = 11;

/// The cell in the middle of its lamp.
pub(crate) const LIGHT: [i32; 3] = [MIDDLE.0, LIGHT_FLOOR + 8, MIDDLE.1];

/// The dark steps of its roof.
const CAP: i32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The cell `u` east and `v` south of the middle of the tower, in the layer
/// `y`.
fn cell(u: i32, y: i32, v: i32) -> [i32; 3] {
  [MIDDLE.0 + u, y, MIDDLE.1 + v]
}

/// Raises the lighthouse.
pub(crate) fn lighthouse(town: &mut TownSketch) {
  for k in 0..=STOREYS {
    storey(town, k);
  }
  for k in 0..STOREYS {
    flight(town, k);
  }
  outside(town);
  // The door to the ground, and that to the walk.
  for t in -1..=1 {
    for h in 1..=3 {
      town.put(cell(t, GROUND + h, -WALL), TownRole::Air);
      town.put(cell(WALL, LIGHT_FLOOR + h, t), TownRole::Air);
    }
  }
  // The table of the keeper beside the column, where the stock of his barrel
  // has its cell.
  town.sign(cell(-3, GROUND + 1, 2), 't');
  town.sign(cell(-3, GROUND + 1, 3), 'h');
  town.sign(cell(-2, GROUND + 1, 3), 'b');
}

/// One storey: the floor, the walls, the column in the middle with its two
/// lamps, what the keeper left there, and the rail round the head of the
/// stair that comes up from below. The one after the last is the room of the
/// light.
fn storey(town: &mut TownSketch, k: i32) {
  let floor = GROUND + HIGH * k;
  let high = if k < STOREYS { HIGH } else { LIGHT_HIGH };
  for u in -WALL..=WALL {
    for v in -WALL..=WALL {
      if u.abs() == WALL && v.abs() == WALL {
        continue;
      }
      let wall = u.abs().max(v.abs()) == WALL;
      let ground = if wall { TownRole::Purpur } else { TownRole::Bricks };
      town.put(cell(u, floor, v), ground);
      for h in 1..high {
        town.put(cell(u, floor + h, v), inside(k, [u, h, v]));
      }
    }
  }
  if k > 0 {
    for t in -3..=1 {
      let (u, v) = side(k, t, 5);
      town.put(cell(u, floor + 1, v), TownRole::Rail);
    }
    for r in LANES {
      let (u, v) = side(k, -3, r);
      town.put(cell(u, floor + 1, v), TownRole::Rail);
    }
  }
  if k < STOREYS {
    town.put(cell(1, floor + 3, 0), TownRole::Lamp);
    town.put(cell(-1, floor + 3, 0), TownRole::Lamp);
    for (r, row) in [7, 6].into_iter().zip(KEEPER[k as usize]) {
      for (t, sign) in (-6..).zip(row.chars()) {
        let (u, v) = side(k + 3, t, r);
        town.sign(cell(u, floor + 1, v), sign);
      }
    }
  }
}

/// What the cell `u` east and `v` south of the middle is, `h` layers over
/// the floor of the storey `k`: wall, window, column, lamp or air.
fn inside(k: i32, [u, h, v]: [i32; 3]) -> TownRole {
  let light = k == STOREYS;
  let away = u.abs().max(v.abs());
  if away == WALL {
    let east_west = u.abs() == WALL;
    let t = if east_west { v.abs() } else { u.abs() };
    // The windows change their sides from storey to storey, and never lie
    // behind a stair.
    let turn = (k % 2 == 1) == east_west;
    let window = t <= 1 && (2..=3).contains(&h) && turn;
    return if t == 7 || (t == 3 && !light) {
      TownRole::Pillar
    } else if light || window {
      TownRole::Glass
    } else {
      TownRole::Bricks
    };
  }
  if away > 1 {
    return TownRole::Air;
  }
  match h {
    _ if !light => TownRole::Purpur,
    ..=6 => TownRole::Purpur,
    7..=9 => TownRole::Lamp,
    _ => TownRole::Air,
  }
}

/// The flight from the storey `k` to the next, along the middle of one side:
/// five steps, two wide, with five free cells before the first and behind
/// the last, and four over each of them.
fn flight(town: &mut TownSketch, k: i32) {
  let floor = GROUND + HIGH * k;
  for i in 0..HIGH {
    for r in LANES {
      let (u, v) = side(k + 1, i - 2, r);
      for h in 2..=5 {
        town.put(cell(u, floor + i + h, v), TownRole::Air);
      }
      town.put(cell(u, floor + i + 1, v), step_of(k + 1));
      if i > 0 {
        town.put(cell(u, floor + i, v), TownRole::Purpur);
      }
    }
  }
}

/// What is outside: a foot round the tower, a ledge, the walk round the
/// light with its bars, and the roof over all.
fn outside(town: &mut TownSketch) {
  let reach = WALL + 2;
  for u in -reach..=reach {
    for v in -reach..=reach {
      let away = u.abs().max(v.abs());
      let both = u.abs() + v.abs();
      let door = v < 0 && u.abs() <= 2;
      if away == WALL + 1 && both < 2 * away {
        if !door || v != -away {
          town.put(cell(u, GROUND + 1, v), TownRole::Purpur);
        }
        town.put(cell(u, LIGHT_FLOOR - 1, v), TownRole::Purpur);
      }
      let corner = both == 2 * WALL && away == WALL;
      if (away > WALL || corner) && both < 2 * reach {
        town.put(cell(u, LIGHT_FLOOR, v), TownRole::Purpur);
        if away == reach {
          town.put(cell(u, LIGHT_FLOOR + 1, v), TownRole::Bars);
        }
      }
      for i in 0..CAP {
        let half = WALL + 1 - 2 * i;
        if away <= half && both < 2 * half {
          let layer = LIGHT_FLOOR + LIGHT_HIGH + i;
          town.put(cell(u, layer, v), TownRole::Roof);
        }
      }
    }
  }
  let tip = LIGHT_FLOOR + LIGHT_HIGH + CAP;
  town.put(cell(0, tip, 0), TownRole::Rod);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
