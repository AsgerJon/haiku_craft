//! ShipPlan: the one plan that all great End ships share, built once
//! (docs/end_ship_design.md, 7.3, 12.5 and 14; R600).
//!
//! The owner asked for a ship much larger than that of R567, with a way
//! through her to a bridge and to a machine that makes wings. The plan is
//! the program of the design, section 19, ported in `ship_form.rs`,
//! `ship_decks.rs` and `ship_cells.rs`; all of it is our own (APPROX,
//! R600). Its cells are those of a ship that heads east.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;
use std::sync::OnceLock;

use haiku_world::ShipStock;

use crate::ship_cells::{branch, conduit, ShipCells, LOW, SIZE};
use crate::ship_change::ShipChange;
use crate::ship_change_kind::ShipChangeKind;
use crate::ship_decks::lane;
use crate::ship_role::ShipRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The containers that hold something at first, with their cells: the table
/// of section 14 of the design (APPROX, R600).
const STOCKS: [(ShipStock, [i32; 3]); 15] = [
  (ShipStock::Fruit, [105, 34, 18]),
  (ShipStock::WornWings, [105, 34, 14]),
  (ShipStock::Chart, [104, 21, 9]),
  (ShipStock::Master, [6, 21, 25]),
  (ShipStock::SailLocker, [8, 15, 16]),
  (ShipStock::Letters, [84, 15, 9]),
  (ShipStock::Cook, [77, 15, 23]),
  (ShipStock::GalleyBread, [25, 15, 28]),
  (ShipStock::GalleyCarrot, [37, 15, 28]),
  (ShipStock::Stores, [47, 15, 12]),
  (ShipStock::HoldPearls, [63, 9, 5]),
  (ShipStock::HoldDiamonds, [87, 9, 27]),
  (ShipStock::GardenFull, [131, 15, 8]),
  (ShipStock::GardenHalf, [131, 15, 24]),
  (ShipStock::ShipBook, [8, 21, 7]),
];

/// The column of the lamps on the front of the loft, which light last.
const SIGN_COLUMN: i32 = 102;

/// The one plan behind `ShipPlan::get`.
static PLAN: OnceLock<ShipPlan> = OnceLock::new();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The plan of the great End ship: what every cell is while she sleeps, and
/// what changes when she wakes.
pub struct ShipPlan {
  /// The roles of the cells, and the sails.
  cells: ShipCells,
  /// The changes of the awakening, in their order.
  changes: Vec<ShipChange>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShipPlan {
  /// The lowest cell of the plan. The rows -6 to -1 hold nothing but the
  /// gangway.
  pub const LOW: [i32; 3] = LOW;

  /// The cells of the plan along each axis, from `LOW` on.
  pub const SIZE: [i32; 3] = SIZE;

  /// The highest cell of the hull box, which begins at (0, 0, 0).
  pub const HULL: [i32; 3] = [159, 74, 32];

  /// The cell of the Wing Loom.
  pub const LOOM: [i32; 3] = [105, 34, 16];

  /// The middle of the Heart.
  pub const HEART: [i32; 3] = [112, 14, 16];

  /// The middle of the gate, the gap in the rail.
  pub const GATE: [i32; 3] = [36, 21, 0];

  /// The middle cells of the two wing gates of the castle, in its after and
  /// its forward wall (R632). Each is three cells wide, across the ship, and
  /// three high. They are in no `changes`, since they open and shut by
  /// themselves (`GreatShip::wing_gates`).
  pub const WING_GATES: [[i32; 3]; 2] = [[100, 22, 16], [146, 22, 16]];

  /// The cell on deck, behind the gate, in which `ship board` sets a player
  /// down.
  pub const DECK_START: [i32; 3] = [36, 21, 4];

  /// The two halves of the door of the master's cabin, the lower one first.
  /// It opens at the quay and is in no `changes`.
  pub const CABIN_DOOR: [[i32; 3]; 2] = [[22, 21, 16], [22, 22, 16]];

  /// The plan. It is built once, on the first call.
  pub fn get() -> &'static ShipPlan {
    PLAN.get_or_init(ShipPlan::built)
  }

  /// Whether it was built already (`EndPlans`).
  pub(crate) fn is_there() -> bool {
    PLAN.get().is_some()
  }

  /// The changes of the awakening in the order of their ticks: 550 lamps,
  /// 756 sail cells and 7 gate cells. Within a tick come the gate, then the
  /// lamps and the sails, each by cell.
  pub fn changes(&self) -> &[ShipChange] {
    &self.changes
  }

  /// The role of a cell while the ship sleeps; `None` where the plan writes
  /// nothing.
  pub(crate) fn role(&self, cell: [i32; 3]) -> Option<ShipRole> {
    let [x, y, z] = cell;
    self.cells.at(x, y, z)
  }

  /// The stock of the container in `cell`, if it holds one.
  pub(crate) fn stock(cell: [i32; 3]) -> Option<ShipStock> {
    STOCKS
      .iter()
      .find(|(_, at)| *at == cell)
      .map(|(stock, _)| *stock)
  }

  /// Builds the plan.
  ///
  /// # Panics
  ///
  /// When a stock of section 14 names a cell without a container, which
  /// would be a fault in the tables above.
  fn built() -> ShipPlan {
    let cells = ShipCells::built();
    for (stock, [x, y, z]) in STOCKS {
      let role = cells.at(x, y, z);
      assert!(
        matches!(
          role,
          Some(ShipRole::Chest | ShipRole::Barrel | ShipRole::Lectern)
        ),
        "{stock:?} has no container at ({x}, {y}, {z}) but {role:?}"
      );
    }
    let changes = changes_of(&cells);
    ShipPlan { cells, changes }
  }
}

/// The changes of the awakening: `changes` of the program, by the ticks of
/// section 12.5 of the design (APPROX, R600).
fn changes_of(cells: &ShipCells) -> Vec<ShipChange> {
  // The vein, one lamp a tick; its second branch, one row a tick; the lane
  // of the map, one lamp every three ticks.
  let mut lamps: Vec<(u32, [i32; 3])> = (40..).zip(conduit()).collect();
  for (tick, row) in (200..).zip(branch()) {
    lamps.extend(row.into_iter().map(|cell| (tick, cell)));
  }
  for (tick, (x, z)) in (320..).step_by(3).zip(lane()) {
    lamps.push((tick, [x, 20, z]));
  }
  let named: HashSet<[i32; 3]> = lamps.iter().map(|&(_, at)| at).collect();
  let mut rest = cells.of_role(ShipRole::Lamp);
  rest.retain(|cell| !named.contains(cell));
  // The wings of lamps on the loft, four a tick, and every other lamp in a
  // wave from the Heart outward.
  let (sign, wave): (Vec<[i32; 3]>, Vec<[i32; 3]>) =
    rest.into_iter().partition(|cell| cell[0] == SIGN_COLUMN);
  lamps.extend((0..).zip(sign).map(|(i, cell)| (410 + i / 4, cell)));
  let heart = ShipPlan::HEART[0];
  lamps.extend(
    wave.into_iter().map(|cell| (200 + cell[0].abs_diff(heart), cell)),
  );
  let of = |kind: ShipChangeKind| {
    move |(tick, cell): (u32, [i32; 3])| ShipChange { cell, tick, kind }
  };
  let mut out: Vec<ShipChange> =
    lamps.into_iter().map(of(ShipChangeKind::Lamp)).collect();
  // The row right under a yard is there already, furled.
  let falling = cells
    .sails()
    .iter()
    .filter(|(_, row)| *row > 0)
    .map(|&(cell, row)| (300 + 6 * row.unsigned_abs(), cell));
  out.extend(falling.map(of(ShipChangeKind::Sail)));
  let [_, y, z] = ShipPlan::GATE;
  let gate = (33..=39).map(|x| (520, [x, y, z]));
  out.extend(gate.map(of(ShipChangeKind::Gate)));
  out.sort_unstable_by_key(|c| (c.tick, c.kind.rank(), c.cell));
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashMap;

  use super::*;

  /// The number of cells of each role in the ship asleep, in the order of
  /// the roles: the table of section 12.5 of the design.
  const COUNTS: [usize; 49] = [
    80_501, 130, 82, 7, 2, 193, 85, 245, 35, 2, 11_999, 19, 51, 7, 24, 16,
    389, 182, 10, 77, 57, 78, 3, 782, 2, 1, 2, 550, 1, 1, 1_775, 813, 35,
    9, 21, 14_132, 261, 29, 543, 74, 243, 9, 210, 5, 13, 83, 48, 18, 1,
  ];

  /// The hash of the finished table: section 12.5 of the design.
  const PORT_HASH: u64 = 0xb41e_f6a4_ab28_c09c;

  /// Every cell of the plan, by layer, then by row, then by column.
  fn cells() -> impl Iterator<Item = [i32; 3]> {
    let ([x0, y0, z0], [w, h, d]) = (ShipPlan::LOW, ShipPlan::SIZE);
    (y0..y0 + h).flat_map(move |y| {
      (z0..z0 + d)
        .flat_map(move |z| (x0..x0 + w).map(move |x| [x, y, z]))
    })
  }

  /// The letter of a role: `CODES` of the program, a blank for no role.
  fn letter(role: Option<ShipRole>) -> u8 {
    match role {
      None => b' ',
      Some(role) if (role as u8) < 26 => b'A' + role as u8,
      Some(role) => b'a' + (role as u8 - 26),
    }
  }

  #[test]
  fn r600_the_plan_has_the_cells_of_each_role_that_the_design_counts() {
    let plan = ShipPlan::get();
    let mut counts = [0_usize; 49];
    for cell in cells() {
      if let Some(role) = plan.role(cell) {
        counts[role as usize] += 1;
      }
    }
    for (role, (got, want)) in
      ShipRole::ALL.into_iter().zip(counts.into_iter().zip(COUNTS))
    {
      assert_eq!(got, want, "{role:?}");
    }
  }

  #[test]
  fn r600_the_plan_has_the_hash_of_the_program_of_the_design() {
    let plan = ShipPlan::get();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for cell in cells() {
      hash ^= u64::from(letter(plan.role(cell)));
      hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    assert_eq!(hash, PORT_HASH, "got {hash:016x}: a cell is wrong");
  }

  #[test]
  fn r600_the_awakening_changes_1313_cells_in_the_order_of_their_ticks() {
    let changes = ShipPlan::get().changes();
    let count = |kind: ShipChangeKind| {
      changes.iter().filter(|c| c.kind == kind).count()
    };
    assert_eq!(count(ShipChangeKind::Lamp), 550);
    // R632: the gates of the castle move by themselves.
    assert_eq!(count(ShipChangeKind::Door), 0);
    assert_eq!(count(ShipChangeKind::Sail), 756);
    assert_eq!(count(ShipChangeKind::Gate), 7);
    assert_eq!(changes.len(), 1313);
    assert!(changes.windows(2).all(|two| two[0].tick <= two[1].tick));
    let cells: HashSet<[i32; 3]> = changes.iter().map(|c| c.cell).collect();
    assert_eq!(cells.len(), changes.len(), "no cell changes twice");
    let mut busy: HashMap<u32, usize> = HashMap::new();
    for change in changes {
      *busy.entry(change.tick).or_insert(0) += 1;
    }
    assert_eq!(busy.values().max(), Some(&76), "the most in one tick");
    assert_eq!(busy[&306], 76, "as the first rows of all sails fall");
  }

  #[test]
  fn r600_each_change_has_the_tick_of_the_design() {
    let changes = ShipPlan::get().changes();
    let tick = |x: i32, y: i32, z: i32| {
      changes
        .iter()
        .find(|c| c.cell == [x, y, z])
        .map(|c| (c.tick, c.kind))
    };
    let lamp = |tick: u32| Some((tick, ShipChangeKind::Lamp));
    // The vein: from the wall over the loom to the well of the Heart.
    assert_eq!(tick(104, 37, 16), lamp(40));
    assert_eq!(tick(104, 31, 16), lamp(46));
    assert_eq!(tick(134, 19, 16), lamp(88));
    assert_eq!(tick(113, 19, 16), lamp(109));
    // Its second branch: past the player to the front window.
    assert_eq!(tick(106, 33, 14), lamp(200));
    assert_eq!(tick(108, 33, 18), lamp(202));
    assert_eq!(tick(145, 38, 12), lamp(244));
    // The lane of the map, the loft, the wave, the bow.
    assert_eq!(tick(108, 20, 18), lamp(320));
    assert_eq!(tick(128, 20, 16), lamp(392));
    assert_eq!(tick(102, 39, 15), lamp(410));
    assert_eq!(tick(148, 45, 12), lamp(236));
    // Doors, sails and gate.
    assert_eq!(tick(100, 21, 15), None, "the wing gates move themselves");
    assert_eq!(tick(146, 23, 17), None);
    assert_eq!(tick(22, 21, 16), None, "the master's cabin stays shut");
    assert_eq!(tick(74, 63, 15), None, "furled under the yard");
    let sail = Some((306, ShipChangeKind::Sail));
    assert_eq!(tick(74, 62, 15), sail);
    assert_eq!(tick(36, 21, 0), Some((520, ShipChangeKind::Gate)));
    assert_eq!(changes[0].tick, 40);
    assert_eq!(changes[changes.len() - 1].tick, 520);
  }

  #[test]
  fn r600_every_container_aboard_has_a_stock_and_every_stock_its_own() {
    let plan = ShipPlan::get();
    let mut stocks = HashSet::new();
    for cell in cells() {
      let kept = matches!(
        plan.role(cell),
        Some(ShipRole::Chest | ShipRole::Barrel | ShipRole::Lectern)
      );
      let stock = ShipPlan::stock(cell);
      assert_eq!(stock.is_some(), kept, "{cell:?} holds {stock:?}");
      if let Some(stock) = stock {
        assert!(stocks.insert(stock), "{stock:?} lies in two places");
      }
    }
    assert_eq!(stocks.len(), 15);
  }

  #[test]
  fn r600_no_lamp_and_no_sail_touches_a_chorus_tree() {
    // A change beside a tree would ask it whether it can stand, and only
    // its lowest stem stands on End Stone.
    let plan = ShipPlan::get();
    let changed: HashSet<[i32; 3]> =
      plan.changes().iter().map(|c| c.cell).collect();
    let mut trees = 0;
    for cell in cells() {
      let role = plan.role(cell);
      if !matches!(role, Some(ShipRole::Chorus | ShipRole::ChorusFlower)) {
        continue;
      }
      trees += 1;
      for axis in 0..3 {
        for step in [-1, 1] {
          let mut next = cell;
          next[axis] += step;
          assert!(!changed.contains(&next), "{next:?} beside {cell:?}");
        }
      }
    }
    assert_eq!(trees, 40);
  }

  #[test]
  fn r600_the_named_cells_are_what_their_names_say() {
    let plan = ShipPlan::get();
    assert_eq!(plan.role(ShipPlan::LOOM), Some(ShipRole::Loom));
    assert_eq!(plan.role(ShipPlan::HEART), Some(ShipRole::Froglight));
    assert_eq!(plan.role(ShipPlan::GATE), Some(ShipRole::Air));
    for [x, y, z] in [ShipPlan::GATE, ShipPlan::DECK_START] {
      assert_eq!(plan.role([x, y + 1, z]), Some(ShipRole::Air));
      let floor = plan.role([x, y - 1, z]);
      assert!(floor.is_some_and(|r| r != ShipRole::Air), "a deck");
    }
    for half in ShipPlan::CABIN_DOOR {
      assert_eq!(plan.role(half), Some(ShipRole::IronDoor));
    }
    for heart in ShipPlan::WING_GATES {
      assert_eq!(plan.role(heart), Some(ShipRole::WingGate));
    }
  }
}
