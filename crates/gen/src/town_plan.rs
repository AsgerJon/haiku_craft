//! TownPlan: the one plan of the town round the harbour, built once and the
//! same in every world (docs/dragon_design.md, 9 and 19; R642).
//!
//! The owner asked for "Basically, what you already have, but with the rest
//! of the harbor". This is the rest: a cloth to land on, an office with a
//! log, a waiting hall, sheds, cottages, cranes, a lighthouse, an orchard,
//! moles and gates, and nobody there. It is the program of the design,
//! ported; `HarbourPlan` has what stood there before, and no cell of it is
//! drawn here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::OnceLock;

use haiku_core::Axis;

use crate::town_light::lighthouse;
use crate::town_quays::{
  bell, cranes, gate_home, gate_old, lamps, low_quay, orchard, skeleton,
  stones, GATES, OLD_GATES,
};
use crate::town_role::TownRole;
use crate::town_rooms::{
  BAGGAGE, COTTAGES, HALL, LOFT, LOOKOUT, OFFICE, YARD,
};
use crate::town_sketch::{mix, town_rock, TownSketch, GROUND};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The worn ways between the houses: the columns from and to, then the rows
/// (APPROX, R642). The last one leads to the door of the lighthouse.
const WAYS: [[i32; 4]; 11] = [
  [-56, 56, 58, 63],
  [-33, -2, 30, 32],
  [-6, -2, 43, 45],
  [-42, -40, 38, 57],
  [-41, -28, 43, 45],
  [2, 7, 48, 50],
  [28, 34, 44, 47],
  [2, 42, 18, 20],
  [-58, -2, -25, -23],
  [2, 26, -46, -42],
  [-80, -67, 67, 69],
];

/// The way from the gate home to the old gate.
const GATE_WAY: [i32; 4] = [27, 33, -45, -43];

/// The middle of the cloth, in the layer of the feet of one who lands on it.
pub(crate) const CLOTH: [i32; 3] = [-16, GROUND + 1, 44];

/// The posts round the cloth, from its middle.
const CLOTH_POSTS: [[i32; 2]; 8] = [
  [12, 0],
  [8, 8],
  [0, 12],
  [-8, 8],
  [-12, 0],
  [-8, -8],
  [0, -12],
  [8, -8],
];

/// The one of them that bears no light: one day the egg stands on it.
const BARE_POST: [i32; 2] = [0, 12];

/// The great houses with a lamp under the roof every seven columns and every
/// six rows: their columns and rows, and the layer of the lamps.
const LIT_HOUSES: [([i32; 4], i32); 3] = [
  ([7, 27, 42, 56], GROUND + 5),
  ([34, 61, 38, 52], GROUND + 6),
  ([42, 60, 8, 30], GROUND + 6),
];

/// The cells over the hoists of the cloth loft, five chains that stand in a
/// row: from here they go on up to its roof (APPROX, R642).
const HOISTS: [[i32; 3]; 5] = [
  [45, GROUND + 4, 12],
  [48, GROUND + 4, 12],
  [51, GROUND + 4, 12],
  [54, GROUND + 4, 12],
  [57, GROUND + 4, 12],
];

/// The one plan behind `TownPlan::get`.
static PLAN: OnceLock<TownPlan> = OnceLock::new();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The plan of the town: what every cell is that it draws. The rock of the
/// moles is not among them, see `mole_layers`.
pub(crate) struct TownPlan {
  /// The role of each cell, from the middle of the island.
  roles: HashMap<[i32; 3], TownRole>,
  /// The same cells by layer, then by row, then by column.
  cells: Vec<([i32; 3], TownRole)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TownPlan {
  /// The plan. It is built once, on the first call.
  pub(crate) fn get() -> &'static TownPlan {
    PLAN.get_or_init(TownPlan::built)
  }

  /// Whether it was built already (`EndPlans`).
  pub(crate) fn is_there() -> bool {
    PLAN.get().is_some()
  }

  /// What the cell is: a cell of the town, or else the rock of the island
  /// and of the moles.
  pub(crate) fn role(&self, cell: [i32; 3]) -> Option<TownRole> {
    self.roles.get(&cell).copied().or_else(|| town_rock(cell))
  }

  /// Whether the town draws this cell.
  pub(crate) fn draws(&self, cell: [i32; 3]) -> bool {
    self.roles.contains_key(&cell)
  }

  /// Every cell that the town draws, air included, layer by layer from
  /// below, each once.
  pub(crate) fn cells(&self) -> &[([i32; 3], TownRole)] {
    &self.cells
  }

  /// Builds the plan.
  fn built() -> TownPlan {
    let roles = raised().into_cells();
    let mut cells: Vec<([i32; 3], TownRole)> =
      roles.iter().map(|(&cell, &role)| (cell, role)).collect();
    cells.sort_unstable_by_key(|&([x, y, z], _)| (y, z, x));
    TownPlan { roles, cells }
  }
}

/// The whole town: `new_harbour` of the program, in its order, since what is
/// drawn later takes the place of what was there.
fn raised() -> TownSketch {
  let mut town = TownSketch::default();
  for area in WAYS {
    town.wear_way(area);
  }
  ways_to_the_moles(&mut town);
  cloth(&mut town);
  houses(&mut town);
  for ([x0, x1, z0, z1], y) in LIT_HOUSES {
    for x in (x0 + 5..x1 - 3).step_by(7) {
      for z in (z0 + 4..z1 - 2).step_by(6) {
        town.put([x, y, z], TownRole::Lamp);
        hang(&mut town, [x, y + 1, z]);
      }
    }
  }
  for cell in HOISTS {
    hang(&mut town, cell);
  }
  lighthouse(&mut town);
  cranes(&mut town);
  skeleton(&mut town);
  stones(&mut town);
  let gates = [gate_home(GATES[0]), gate_old(OLD_GATES[0])];
  for (cell, role) in gates.into_iter().flatten() {
    town.put(cell, role);
  }
  town.wear_way(GATE_WAY);
  bell(&mut town);
  orchard(&mut town);
  low_quay(&mut town);
  lamps(&mut town);
  town
}

/// A chain in the air from `cell` up to what is over it: a roof, or a lamp.
/// In the program of the design the lamps of the great houses hung from
/// nothing, and the chains of the loft ended in the air.
fn hang(town: &mut TownSketch, [x, y, z]: [i32; 3]) {
  let mut up = y;
  while town.at([x, up, z]) == Some(TownRole::Air) {
    town.put([x, up, z], TownRole::Chain);
    up += 1;
  }
}

/// The worn ways from the corners of the island out to the four moles.
fn ways_to_the_moles(town: &mut TownSketch) {
  for (a, b) in [(-1, 1), (1, 1), (1, -1), (-1, -1)] {
    for i in 44..74 {
      for j in -2..=2 {
        town.pave(a * i, b * i + j, mix(i, j));
      }
    }
  }
}

/// The cloth in the ground on which one lands, and the ring of posts round
/// it.
fn cloth(town: &mut TownSketch) {
  let [x0, _, z0] = CLOTH;
  for x in -12..=12_i32 {
    for z in -12..=12_i32 {
      // The square of the distance: rings at 1.6, 6, 7.4, 9.6 and 10.8.
      let role = match x * x + z * z {
        0..=2 | 36..=54 => TownRole::ClothMark,
        3..=92 => TownRole::Cloth,
        93..=116 => TownRole::Purpur,
        _ => continue,
      };
      town.put([x0 + x, GROUND, z0 + z], role);
    }
  }
  for [x, z] in CLOTH_POSTS {
    town.put([x0 + x, GROUND + 1, z0 + z], TownRole::Purpur);
    if [x, z] != BARE_POST {
      town.put([x0 + x, GROUND + 2, z0 + z], TownRole::Rod);
    }
  }
}

/// The houses, each with its roof.
fn houses(town: &mut TownSketch) {
  let bricks = |high: i32| (TownRole::Bricks, high);
  let purpur = |high: i32| (TownRole::Purpur, high);
  let log = TownRole::Log;
  let ground = TownRole::Bricks;
  let g = GROUND;
  town.draw([-50, g, 26], OFFICE, bricks(4), ground);
  town.draw([-50, g + 5, 26], LOOKOUT, purpur(4), log);
  town.roof([-50, -34, 26, 36], g + 10, Axis::X);
  town.draw([7, g, 42], HALL, bricks(5), TownRole::Purpur);
  town.roof([7, 27, 42, 56], g + 6, Axis::X);
  town.draw([34, g, 38], BAGGAGE, bricks(6), ground);
  town.roof([34, 61, 38, 52], g + 7, Axis::X);
  town.draw([42, g, 8], LOFT, purpur(6), log);
  town.roof([42, 60, 8, 30], g + 7, Axis::Z);
  for (x0, rows) in (-56..).step_by(13).zip(COTTAGES) {
    town.draw([x0, g, -34], rows, bricks(4), log);
    town.roof([x0, x0 + 8, -34, -27], g + 5, Axis::X);
  }
  town.draw([42, g, -58], YARD, purpur(4), log);
  town.roof([42, 52, -58, -51], g + 5, Axis::X);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
