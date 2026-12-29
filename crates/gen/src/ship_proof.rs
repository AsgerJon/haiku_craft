//! The proofs of the plan of the great End ship: one can walk through her
//! on every heading and past both ends of every flight, and one sees and
//! feels her awakening (docs/end_ship_design.md, 12.1, 13, 15 and 19, "the
//! checks"; R600, R630).
//!
//! Only tests. The walk goes over the finished blocks, turned with the
//! ship, and reads their shapes, so a stair that faces the wrong way stops
//! it. Light and sight go over the blocks of a ship that heads east.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet, VecDeque};

use haiku_content::{BlockKind, BlockStateId, Content, PropertyKey};
use haiku_core::{gate_cells, BlockPos, ChunkPos, Direction};

use crate::great_ship::GreatShip;
use crate::great_ship_plan::ShipPlan;
use crate::harbour::Harbour;
use crate::ship_role::ShipRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of the ships of these tests.
const SEED: i64 = 7;

/// The highest top of a block that one walks through, in blocks: a carpet.
const CARPET: f64 = 1.0 / 16.0;

/// The cell behind the gate in which the walk begins.
const START: [i32; 3] = [36, 21, 1];

/// The places of section 13 of the design, but for the master's cabin.
const ROOMS: [(&str, [i32; 3]); 28] = [
  ("open deck", [36, 21, 5]),
  ("quarterdeck", [12, 27, 16]),
  ("stair hall", [63, 15, 16]),
  ("cabin P1", [67, 15, 7]),
  ("cabin P2", [75, 15, 10]),
  ("cabin P3", [81, 15, 6]),
  ("cabin S1", [67, 15, 22]),
  ("cabin S2", [74, 15, 22]),
  ("cabin S3", [81, 15, 23]),
  ("mess", [92, 15, 16]),
  ("gallery", [102, 15, 16]),
  ("foot of the Heart", [105, 9, 16]),
  ("hold", [72, 9, 16]),
  ("stores", [47, 15, 16]),
  ("galley", [31, 15, 16]),
  ("sail locker", [15, 15, 16]),
  ("garden", [131, 15, 16]),
  ("bow post", [148, 15, 16]),
  ("chart hall", [120, 21, 9]),
  ("aft gallery", [103, 27, 14]),
  ("sleepers' room", [140, 27, 16]),
  ("bridge", [128, 33, 16]),
  ("helm", [140, 34, 16]),
  ("front window", [145, 33, 16]),
  ("port wing", [132, 33, 1]),
  ("store", [115, 33, 16]),
  ("loom", [106, 34, 16]),
  ("fruit chest", [106, 34, 20]),
];

/// The flights of the ship: the layer in which one stands at the foot, the
/// column of the first step, the way it rises along the ship, and its first
/// and last row.
const FLIGHTS: [(i32, i32, i32, i32, i32); 10] = [
  (9, 50, -1, 26, 28),
  (9, 111, -1, 5, 6),
  (15, 59, -1, 13, 19),
  (15, 135, 1, 14, 18),
  (21, 28, -1, 1, 3),
  (21, 28, -1, 29, 31),
  (21, 111, -1, 2, 4),
  (21, 111, -1, 28, 30),
  (27, 118, 1, 4, 6),
  (27, 118, 1, 26, 28),
];

/// The single steps of the ship, which lead up to the loom and to the helm,
/// in the same form.
const STEPS: [(i32, i32, i32, i32, i32); 2] =
  [(33, 109, -1, 10, 22), (33, 137, 1, 14, 18)];

/// The free cells that every row of a flight has before its foot and behind
/// its head (the owner, 27 December 2026; the number APPROX, R613, R630).
/// No flight of the ship is an exception.
const LANDING: i32 = 5;

/// How deep the way past an end of a flight is, in cells along the flight,
/// and how many rows beside the flight are looked at. So many cells lie on
/// top of a single step too, before the thing that it leads to (APPROX,
/// R630).
const PASSAGE: i32 = 3;

/// The free cells over every step (R544).
const HEADROOM: i32 = 4;

/// As far as this, in cells, the room before a foot is compared with the
/// room behind the flight (APPROX, R630).
const ROOM: i32 = 12;

/// A cell of the master's cabin.
const CABIN: [i32; 3] = [18, 21, 16];

/// A cell of the deck before the castle, behind its wing gates.
const FOREDECK: [i32; 3] = [150, 21, 16];

/// The eye of a player who stands before the loom, and of one at the helm.
const LOOM_EYE: [f64; 3] = [107.0, 35.62, 16.5];

/// See `LOOM_EYE`.
const HELM_EYE: [f64; 3] = [140.2, 35.62, 16.5];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The finished blocks of one ship, in the docks.
struct Built {
  /// The ship.
  ship: GreatShip,
  /// The state of every cell that she writes.
  states: HashMap<BlockPos, BlockStateId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A ship of `SEED` for each of the four headings.
fn four_ships() -> Vec<GreatShip> {
  let harbour = Harbour::of(SEED);
  let mut out: Vec<GreatShip> = Vec::new();
  for z in -6..=6 {
    for x in -6..=6 {
      let id = ChunkPos::new(x, z);
      if let Some(ship) = GreatShip::in_group(SEED, &harbour, id) {
        if out.iter().all(|known| known.heading() != ship.heading()) {
          out.push(ship);
        }
      }
    }
  }
  assert_eq!(out.len(), 4, "a ship for each heading");
  out
}

/// Whether a cell of this role belongs to a wall or lies outside the ship,
/// so that it ends a row and does not stand in it.
fn is_wall(role: Option<ShipRole>) -> bool {
  matches!(
    role,
    None
      | Some(
        ShipRole::Bricks
          | ShipRole::Glass
          | ShipRole::Lamp
          | ShipRole::Obsidian
          | ShipRole::Pillar
          | ShipRole::Purpur
      )
  )
}

/// Whether light passes the block.
fn is_clear(state: BlockStateId) -> bool {
  Content::get().blocks.info(state).opacity == 0
}

impl Built {
  /// The blocks of `ship` asleep.
  fn asleep(ship: GreatShip) -> Built {
    let c = Content::get();
    let mut states = HashMap::new();
    for chunk in ship.chunks().positions() {
      for (at, state, _) in ship.cells_in(chunk, c) {
        assert_eq!(at.chunk(), chunk, "{at:?} belongs to another chunk");
        assert_eq!(states.insert(at, state), None, "{at:?} came twice");
      }
    }
    Built { ship, states }
  }

  /// Makes every change of the awakening, and opens the two wing gates, as
  /// they do for one who comes near (R632).
  fn wake(&mut self) {
    let c = Content::get();
    for change in ShipPlan::get().changes() {
      let at = self.ship.dock_cell(change.cell);
      let asleep = self.ship.change_state(change, false, c);
      let awake = self.ship.change_state(change, true, c);
      assert_ne!(asleep, awake, "{change:?} changes nothing");
      let old = self.states.insert(at, awake);
      assert_eq!(old, Some(asleep), "{change:?} finds another block");
    }
    for (heart, along) in self.ship.wing_gates() {
      for at in gate_cells(heart, along) {
        let shut = self.states[&at];
        assert_eq!(c.blocks.kind_of(shut), BlockKind::WingGate);
        let open = c.blocks.with_value(shut, PropertyKey::Open, 1);
        self.states.insert(at, open);
      }
    }
  }

  /// Opens the door of the master's cabin.
  fn open_cabin(&mut self) {
    let blocks = &Content::get().blocks;
    for half in ShipPlan::CABIN_DOOR {
      let at = self.ship.dock_cell(half);
      let shut = self.states[&at];
      let open = blocks.with_value(shut, PropertyKey::Open, 1);
      self.states.insert(at, open);
    }
  }

  /// The state of a dock cell; air where the ship writes nothing.
  fn state(&self, at: BlockPos) -> BlockStateId {
    self.states.get(&at).copied().unwrap_or(BlockStateId::AIR)
  }

  /// The highest layer of the block's collision within its cell, 0 for one
  /// without.
  fn top(&self, at: BlockPos) -> f64 {
    let blocks = &Content::get().blocks;
    let shape = blocks.info(self.state(at)).collision;
    blocks.shape(shape).iter().map(|b| b.max.y).fold(0.0, f64::max)
  }

  /// Whether a body passes through the cell: air, a carpet, a candle, a
  /// wooden door, which a hand opens, and an iron door or a wing gate that
  /// stands open.
  fn is_free(&self, at: BlockPos) -> bool {
    let blocks = &Content::get().blocks;
    let state = self.state(at);
    match blocks.kind_of(state) {
      BlockKind::WoodDoor(_) => true,
      BlockKind::IronDoor => {
        blocks.value(state, PropertyKey::Open) == Some(1)
      }
      _ => self.top(at) <= CARPET,
    }
  }

  /// Whether a player can stand in the cell, with two cells of room.
  fn stands(&self, at: BlockPos) -> bool {
    self.top(at.add(0, -1, 0)) == 1.0
      && self.is_free(at)
      && self.is_free(at.add(0, 1, 0))
  }

  /// The free cells of the plan in one line, from the given one on and at
  /// most `most`: toward the bow for a `way` of 1, toward the stern for one
  /// of -1.
  fn run(&self, [x, y, z]: [i32; 3], way: i32, most: i32) -> i32 {
    let free = |n: i32| {
      let cell = [x + n * way, y, z];
      self.stands(self.ship.dock_cell(cell))
    };
    (0..most).find(|&n| !free(n)).unwrap_or(most)
  }

  /// Whether one can walk past an end of a flight in a row beside it, given
  /// as its first cell: `PASSAGE` cells lie free there along `way`, the way
  /// out of the flight. Where the end lies in a doorway they are counted
  /// from behind the wall on. `Ok(false)` when a wall closes the row.
  ///
  /// # Errors
  ///
  /// With the first cell of the plan that is in the way.
  fn walks_past(
    &self,
    [x, y, z]: [i32; 3],
    way: i32,
  ) -> Result<bool, [i32; 3]> {
    let cell = |n: i32| [x + n * way, y, z];
    let free = |n: i32| self.stands(self.ship.dock_cell(cell(n)));
    let first = (0..PASSAGE).find(|&n| free(n));
    let plan = ShipPlan::get();
    let thing =
      (0..first.unwrap_or(PASSAGE)).find(|&n| !is_wall(plan.role(cell(n))));
    let narrow =
      first.and_then(|n| (n..n + PASSAGE).find(|&deep| !free(deep)));
    match thing.or(narrow) {
      Some(n) => Err(cell(n)),
      None => Ok(first.is_some()),
    }
  }

  /// The cells where one has to squeeze along the rail round the opening
  /// over a flight, given as in `FLIGHTS`: free next to the rail, and not
  /// free one cell farther from it (R630).
  fn squeezes(
    &self,
    (y, x, way, z0, z1): (i32, i32, i32, i32, i32),
  ) -> Vec<[i32; 3]> {
    let plan = ShipPlan::get();
    let free = |cell: [i32; 3]| self.stands(self.ship.dock_cell(cell));
    let (last, floor) = (x + 5 * way, y + 6);
    let mut out = Vec::new();
    for a in x.min(last) - LANDING..=x.max(last) + LANDING {
      for b in z0 - 1..=z1 + 1 {
        if plan.role([a, floor, b]) != Some(ShipRole::Rail) {
          continue;
        }
        for (p, q) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
          let beside = [a + p, floor, b + q];
          if free(beside) && !free([a + 2 * p, floor, b + 2 * q]) {
            out.push(beside);
          }
        }
      }
    }
    out
  }

  /// What is wrong at the flights, a line for each fault, by the rule of
  /// section 12.1 of the design (R630): somebody who comes from the side can
  /// walk past every end, and nothing stands there; the foot looks into the
  /// room and not at the nearest wall; there is room over every step; no way
  /// along the rail over a flight is one cell wide. `LANDING` has a test of
  /// its own.
  fn faults(&self) -> Vec<String> {
    let mut out = Vec::new();
    for flight in FLIGHTS {
      let (y, x, way, z0, z1) = flight;
      for cell in self.squeezes(flight) {
        out.push(format!("{cell:?} is one cell wide beside a rail"));
      }
      let foot = (x - way, y, -way);
      let head = (x + 6 * way, y + 6, way);
      for (from, layer, out_of) in [foot, head] {
        for (side, edge) in [(-1, z0), (1, z1)] {
          for n in 1..=PASSAGE {
            let row = [from, layer, edge + n * side];
            match self.walks_past(row, out_of) {
              Ok(true) => {}
              Ok(false) => break,
              Err(cell) => out.push(format!("{cell:?} is in the way")),
            }
          }
        }
      }
      let room = |from: i32, way: i32| -> i32 {
        (z0..=z1).map(|z| self.run([from, y, z], way, ROOM)).sum()
      };
      if room(x - way, -way) <= room(x + 6 * way, way) {
        out.push(format!("the foot at column {x} looks at a wall"));
      }
      for z in z0..=z1 {
        for n in 0..6 {
          for up in 1..=HEADROOM {
            let cell = [x + n * way, y + n + up, z];
            if !self.is_free(self.ship.dock_cell(cell)) {
              out.push(format!("{cell:?} is too low over a step"));
            }
          }
        }
      }
    }
    out
  }

  /// Whether the block at `at` is a stair that rises toward `d`.
  fn rises(&self, at: BlockPos, d: Direction) -> bool {
    let blocks = &Content::get().blocks;
    let state = self.state(at);
    matches!(blocks.kind_of(state), BlockKind::RockStairs(_))
      && blocks
        .value(state, PropertyKey::HorizontalFacing)
        .is_some_and(|side| Direction::HORIZONTAL[usize::from(side)] == d)
  }

  /// The place after one step from `at` toward `d` without a jump: on the
  /// level, up a stair that rises that way, or one layer down.
  fn step(&self, at: BlockPos, d: Direction) -> Option<BlockPos> {
    let next = at.offset(d);
    if self.rises(next, d) {
      let up = next.add(0, 1, 0);
      return (self.is_free(at.add(0, 2, 0)) && self.stands(up))
        .then_some(up);
    }
    if !self.is_free(next) || !self.is_free(next.add(0, 1, 0)) {
      return None;
    }
    [next, next.add(0, -1, 0)].into_iter().find(|&q| self.stands(q))
  }

  /// Every cell of the plan that one reaches on foot from `start`, without
  /// setting foot in `barred`.
  fn walk(
    &self,
    start: [i32; 3],
    barred: &dyn Fn([i32; 3]) -> bool,
  ) -> HashSet<[i32; 3]> {
    let start = self.ship.dock_cell(start);
    assert!(self.stands(start), "the walk begins on a floor");
    let mut seen = HashSet::from([start]);
    let mut line = VecDeque::from([start]);
    while let Some(at) = line.pop_front() {
      for d in Direction::HORIZONTAL {
        let Some(next) = self.step(at, d) else {
          continue;
        };
        let open = self.ship.plan_cell(next).is_some_and(|p| !barred(p));
        if open && seen.insert(next) {
          line.push_back(next);
        }
      }
    }
    seen
      .into_iter()
      .filter_map(|at| self.ship.plan_cell(at))
      .collect()
  }

  /// The block light of the ship: a lamp gives its light, which falls by
  /// one from cell to cell and stops at an opaque block. Only the cells
  /// that the ship writes are lit.
  fn light(&self) -> HashMap<BlockPos, u8> {
    let blocks = &Content::get().blocks;
    let mut line = VecDeque::new();
    let mut got: HashMap<BlockPos, u8> = HashMap::new();
    for (&at, &state) in &self.states {
      let light = blocks.info(state).emission;
      if light > 0 {
        got.insert(at, light);
        line.push_back(at);
      }
    }
    while let Some(at) = line.pop_front() {
      let light = got[&at];
      for d in Direction::ALL {
        let next = at.offset(d);
        let Some(&state) = self.states.get(&next) else {
          continue;
        };
        let known = got.get(&next).copied().unwrap_or(0);
        if light > known + 1 && is_clear(state) {
          got.insert(next, light - 1);
          line.push_back(next);
        }
      }
    }
    got
  }

  /// The mean light on the floor of deck 5 between two columns.
  fn floor_light(&self, x0: i32, x1: i32) -> f64 {
    let light = self.light();
    let mut sum = 0_u32;
    let mut cells = 0_u32;
    for x in x0..=x1 {
      for z in 0..=ShipPlan::HULL[2] {
        let at = self.ship.dock_cell([x, 33, z]);
        if self.states.contains_key(&at) && self.stands(at) {
          sum += u32::from(light.get(&at).copied().unwrap_or(0));
          cells += 1;
        }
      }
    }
    assert!(cells > 100, "only {cells} cells of floor");
    f64::from(sum) / f64::from(cells)
  }
}

/// Whether a ray from `eye` reaches the point `goal`, which lies on a face
/// of the cell `last`: `sees` of the program.
fn sees(eye: [f64; 3], goal: [f64; 3], last: [i32; 3]) -> bool {
  let plan = ShipPlan::get();
  let far = (0..3)
    .map(|a| (eye[a] - goal[a]).abs())
    .fold(0.0_f64, f64::max);
  let steps = 6 + (4.0 * far) as i32;
  for i in 1..=steps {
    let part = f64::from(i);
    let cell = [0, 1, 2].map(|a| {
      let way = (goal[a] - eye[a]) * part / f64::from(steps);
      (eye[a] + way).floor() as i32
    });
    if cell == last {
      return true;
    }
    let clear = matches!(
      plan.role(cell),
      None
        | Some(
          ShipRole::Air
            | ShipRole::Glass
            | ShipRole::WingMount
            | ShipRole::Runner
            | ShipRole::Rug
        )
    );
    if !clear {
      return false;
    }
  }
  true
}

/// How many of the changes of the awakening are seen from `eye`, by a ray
/// to each face that looks toward it: `in_sight` of the program.
fn in_sight(eye: [f64; 3]) -> usize {
  let shown = |cell: [i32; 3]| {
    let middle = cell.map(|v| f64::from(v) + 0.5);
    Direction::ALL.into_iter().any(|d| {
      let (dx, dy, dz) = d.offset();
      let out = [dx, dy, dz].map(f64::from);
      let toward: f64 =
        (0..3).map(|a| (eye[a] - middle[a]) * out[a]).sum();
      let face = [0, 1, 2].map(|a| middle[a] + 0.51 * out[a]);
      toward > 0.5 && sees(eye, face, cell)
    })
  };
  let changes = ShipPlan::get().changes();
  changes.iter().filter(|c| shown(c.cell)).count()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// No cell is barred.
  fn free(_: [i32; 3]) -> bool {
    false
  }

  #[test]
  fn r600_every_room_is_reached_on_foot_from_the_gate_on_all_headings() {
    for ship in four_ships() {
      let heading = ship.heading();
      let mut built = Built::asleep(ship);
      let reached = built.walk(START, &free);
      for (name, cell) in ROOMS {
        assert!(reached.contains(&cell), "{name}, heading {heading:?}");
      }
      assert!(!reached.contains(&CABIN), "the cabin is shut {heading:?}");
      assert!(!reached.contains(&FOREDECK), "as is the castle");
      built.open_cabin();
      let reached = built.walk(START, &free);
      assert!(reached.contains(&CABIN), "the cabin is open {heading:?}");
      assert!(!reached.contains(&FOREDECK), "the castle is not");
    }
  }

  #[test]
  fn r613_no_flight_begins_or_ends_at_a_wall() {
    let plan = ShipPlan::get();
    let mut steps = 0;
    for ship in four_ships() {
      let built = Built::asleep(ship);
      steps = 0;
      for (y, x, way, z0, z1) in FLIGHTS {
        for z in z0..=z1 {
          for n in 0..6 {
            let step = [x + n * way, y + n, z];
            assert_eq!(plan.role(step), Some(ShipRole::Stair), "{step:?}");
            steps += 1;
          }
          for n in 0..LANDING {
            let foot = [x - (n + 1) * way, y, z];
            let head = [x + (n + 6) * way, y + 6, z];
            for cell in [foot, head] {
              let at = built.ship.dock_cell(cell);
              assert!(built.stands(at), "no room at {cell:?}");
            }
          }
        }
      }
    }
    // No flight is missing from the list.
    let [low, size] = [ShipPlan::LOW, ShipPlan::SIZE];
    let mut all = 0;
    for x in low[0]..low[0] + size[0] {
      for y in low[1]..low[1] + size[1] {
        for z in low[2]..low[2] + size[2] {
          all += i32::from(plan.role([x, y, z]) == Some(ShipRole::Stair));
        }
      }
    }
    assert_eq!(steps, all);
  }

  #[test]
  fn r630_one_walks_past_both_ends_of_every_flight() {
    let plan = ShipPlan::get();
    for ship in four_ships() {
      let heading = ship.heading();
      let built = Built::asleep(ship);
      assert_eq!(built.faults(), Vec::<String>::new(), "{heading:?}");
      // Behind the hatch stair, before the door of the stores, the way is
      // four cells deep, two of them under the upper steps.
      for z in 11..=21 {
        assert_eq!(built.run([52, 15, z], 1, 4), 4, "behind it, row {z}");
      }
      for (y, x, way, z0, z1) in STEPS {
        for z in z0..=z1 {
          let step = match way {
            1 => ShipRole::StairE,
            _ => ShipRole::StairW,
          };
          assert_eq!(plan.role([x, y, z]), Some(step), "row {z}");
          let foot = built.run([x - way, y, z], -way, LANDING);
          assert_eq!(foot, LANDING, "before the step at {x}, row {z}");
          // The loom and the helm stand on top: that is what it leads to.
          let head = built.run([x + way, y + 1, z], way, PASSAGE);
          assert_eq!(head, PASSAGE, "on the step at {x}, row {z}");
        }
      }
    }
  }

  #[test]
  fn r630_the_rule_sees_what_the_owner_saw() {
    let mut built = Built::asleep(four_ships()[0]);
    let block = |built: &Built, cell: [i32; 3]| {
      built.state(built.ship.dock_cell(cell))
    };
    // A light rod beside the foot of the hatch stair.
    let rod = block(&built, [57, 15, 11]);
    let there = built.ship.dock_cell([60, 15, 20]);
    let free = built.states.insert(there, rod).expect("a cell of the hall");
    assert_eq!(built.faults(), ["[60, 15, 20] is in the way"]);
    built.states.insert(there, free);
    // A wall one cell before it, but for the doorway: six rows see it.
    let wall = block(&built, [64, 15, 12]);
    for z in (2..=12).chain(20..=30) {
      let at = built.ship.dock_cell([61, 15, z]);
      built.states.insert(at, wall);
    }
    assert_eq!(built.faults().len(), 6);
  }

  #[test]
  fn r630_the_rule_sees_a_gap_of_one_cell_beside_a_rail() {
    let mut built = Built::asleep(four_ships()[0]);
    // Two gaps between a rail and the hull, over the stair from the hold and
    // over the one to the Heart. The plan fills the first with crates and
    // the second with a wall.
    let gaps: Vec<[i32; 3]> = (45..=50)
      .map(|x| [x, 15, 30])
      .chain([[111, 15, 3], [112, 15, 3]])
      .collect();
    for &[x, y, z] in &gaps {
      let low = built.ship.dock_cell([x, y, z]);
      assert!(!built.is_free(low), "the plan fills {x}, {z}");
      for at in [low, low.add(0, 1, 0)] {
        built.states.insert(at, BlockStateId::AIR);
      }
    }
    let told: Vec<String> = gaps
      .iter()
      .map(|cell| format!("{cell:?} is one cell wide beside a rail"))
      .collect();
    assert_eq!(built.faults(), told);
  }

  #[test]
  fn r600_asleep_the_only_way_forward_is_the_hatch() {
    let built = Built::asleep(four_ships()[0]);
    // The seven steps wide flight from deck 3 down to deck 2.
    let hatch = |[x, y, z]: [i32; 3]| {
      (54..=59).contains(&x) && (13..=19).contains(&z) && y > 14
    };
    let reached = built.walk(START, &hatch);
    for (name, cell) in ROOMS {
      let outside = matches!(name, "open deck" | "quarterdeck");
      assert_eq!(reached.contains(&cell), outside, "{name}");
    }
  }

  #[test]
  fn r600_awake_the_castle_is_open_and_the_gate_is_shut() {
    for ship in four_ships() {
      let heading = ship.heading();
      let mut built = Built::asleep(ship);
      built.wake();
      let reached = built.walk([106, 34, 16], &free);
      assert!(reached.contains(&FOREDECK), "the bow, {heading:?}");
      assert!(reached.contains(&START), "to the gate, {heading:?}");
      assert!(!reached.contains(&[36, 21, -1]), "and no farther");
      assert!(!reached.contains(&CABIN), "the cabin waits for the quay");
    }
  }

  #[test]
  fn r600_the_awakening_lights_the_store_and_the_bridge() {
    let mut built = Built::asleep(four_ships()[0]);
    let dark = (built.floor_light(109, 123), built.floor_light(125, 145));
    assert!(dark.0 < 2.0, "the store is dark: {}", dark.0);
    assert!(dark.1 < 8.0, "a few candles on the bridge: {}", dark.1);
    built.wake();
    let lit = (built.floor_light(109, 123), built.floor_light(125, 145));
    assert!(lit.0 >= 11.0, "the store: {}", lit.0);
    assert!(lit.1 >= 11.0, "the bridge: {}", lit.1);
  }

  #[test]
  fn r600_the_awakening_is_seen_from_the_loom_and_from_the_helm() {
    let loom = in_sight(LOOM_EYE);
    let helm = in_sight(HELM_EYE);
    assert!(loom >= 100, "only {loom} changes are seen from the loom");
    assert!(helm >= 140, "only {helm} changes are seen from the helm");
  }

  #[test]
  fn r600_the_wings_are_seen_from_the_middle_line_of_the_bridge() {
    let hook = [104, 42, 16];
    assert_eq!(ShipPlan::get().role(hook), Some(ShipRole::WingMount));
    for x in 124..=137 {
      let eye = [f64::from(x) + 0.5, 34.62, 16.5];
      assert!(sees(eye, [104.5, 42.5, 16.5], hook), "from column {x}");
    }
  }
}
