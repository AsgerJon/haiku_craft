//! HarbourTown: the town round the harbour in one world, block by block
//! (docs/dragon_design.md, 9 and 14.3; R642).
//!
//! The plan is the same in every world (`TownPlan`); only the harbour lies
//! elsewhere. New land has the town from the generator. The session writes
//! the same cells into land that was saved before, lot by lot, over air and
//! End Stone alone, so all of them are public. No cell of `HarbourPlan` is
//! among them but the bare ground that a floor replaces, and no cell comes
//! twice.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content};
use haiku_core::{BlockPos, ChunkPos, ChunkRect, EndGate, CHUNK_WIDTH};
use haiku_world::{ChestLoot, Chunk, ChunkRegion, ShipStock};

use crate::cell_box::CellBox;
use crate::harbour::Harbour;
use crate::town_light::LIGHT;
use crate::town_paint::TownPaint;
use crate::town_plan::{TownPlan, CLOTH};
use crate::town_quays::{
  gate_home, gate_old, BELL, GATES, OLD_GATES, TWELFTH,
};
use crate::town_role::TownRole;
use crate::town_sketch::{mole_layers, GROUND};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lots of the town, in the order of the bits of `TownRecord`: the low
/// and the high corner of each, from the middle of the island. What lies in
/// none of them is a way, a lantern, or a gate.
///
/// The moles with all that stands on them (light, boats, yard, stones), the
/// cloth, the office, the waiting hall, the baggage shed, the cloth loft,
/// the three cottages, the shed of the yard, the two cranes of the south
/// quay, the bell, the orchard.
const LOT_BOXES: [[[i32; 3]; 2]; 17] = [
  [[-101, 53, 57], [-57, 123, 101]],
  [[57, 53, 57], [111, 75, 101]],
  [[57, 53, -101], [101, 88, -55]],
  [[-101, 53, -101], [-57, 75, -57]],
  [[-28, 72, 32], [-4, 74, 56]],
  [[-50, 72, 26], [-34, 84, 36]],
  [[7, 72, 42], [27, 81, 56]],
  [[34, 72, 38], [61, 82, 52]],
  [[42, 72, 8], [60, 83, 30]],
  [[-56, 72, -34], [-48, 78, -27]],
  [[-43, 72, -34], [-35, 78, -27]],
  [[-30, 72, -34], [-22, 78, -27]],
  [[42, 72, -58], [52, 78, -51]],
  [[-43, 73, 55], [-41, 88, 66]],
  [[30, 73, 55], [32, 88, 66]],
  [[4, 73, 61], [6, 76, 61]],
  [[-58, 72, -14], [-33, 77, 15]],
];

/// The lowest and the highest column of all of it, x and z: from the moles
/// in the west to the boats in the east.
const REACH: [[i32; 2]; 2] = [[-101, -101], [111, 101]];

/// The lectern of the log.
const LOG: [i32; 3] = [-36, GROUND + 6, 32];

/// The place of the Dragon Egg: on the southern post of the ring round the
/// cloth, the one that bears no light.
const EGG: [i32; 3] = [-16, GROUND + 2, 56];

/// The containers that hold something at first, with their cells: the table
/// of section 9.2 of the design (APPROX, R642).
const STOCKS: [(ShipStock, [i32; 3]); 6] = [
  (ShipStock::LoftChest, [49, GROUND + 1, 28]),
  (ShipStock::CottageChest, [-36, GROUND + 1, -28]),
  (ShipStock::UnclaimedGold, [58, GROUND + 1, 40]),
  (ShipStock::UnclaimedBread, [58, GROUND + 1, 41]),
  (ShipStock::KeeperBarrel, [-81, GROUND + 1, 82]),
  (ShipStock::HarbourLog, LOG),
];

/// How far south of the gate home one arrives, in blocks (APPROX, R642).
const ARRIVES: i32 = 7;

/// The yaw of one who looks south.
const SOUTH: f32 = 0.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The town of one world (R642).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HarbourTown {
  /// Where it lies.
  harbour: Harbour,
}

/// A cell with its block, and with what a container in it holds at first.
type Laid = (BlockPos, BlockStateId, Option<ShipStock>);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HarbourTown {
  /// The number of the lots: those with a box, and the last one, which is
  /// that of the ways and the lanterns.
  pub const LOTS: usize = LOT_BOXES.len() + 1;

  /// The town of the world with `seed`.
  pub fn of_seed(seed: i64) -> HarbourTown {
    HarbourTown::of(Harbour::of(seed))
  }

  /// The town round `harbour`.
  pub(crate) fn of(harbour: Harbour) -> HarbourTown {
    HarbourTown { harbour }
  }

  /// The chunks that hold a part of it.
  pub fn chunks(&self) -> ChunkRect {
    let [low, high] = REACH;
    ChunkRect {
      lo: self.at([low[0], GROUND, low[1]]).chunk(),
      hi: self.at([high[0], GROUND, high[1]]).chunk(),
    }
  }

  /// The cells of the town in `chunk`, each once and layer by layer from
  /// below, with the stock of a container: the rock of the moles, the houses
  /// with the air in them, and all that stands about. Empty for a chunk that
  /// it does not reach.
  ///
  /// The gate home stands in its first place, and the old gate has no portal
  /// cells yet. The 57 lamps and the twelfth candle are out.
  pub fn cells_in(
    &self,
    chunk: ChunkPos,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)> {
    if !self.chunks().contains(chunk) {
      return Vec::new();
    }
    let paint = TownPaint::new(c);
    let plan = TownPlan::get();
    let mut out = self.moles_in(chunk, plan, &paint);
    let old: Vec<[i32; 3]> = gate_old(OLD_GATES[0])
      .into_iter()
      .filter(|(_, role)| *role == TownRole::Portal)
      .map(|(cell, _)| cell)
      .collect();
    for &(cell, role) in plan.cells() {
      let at = self.at(cell);
      if at.chunk() == chunk && !old.contains(&cell) {
        let stock = STOCKS.iter().find(|(_, place)| *place == cell);
        let stock = stock.map(|(stock, _)| *stock);
        out.push((at, paint.state(cell, role), stock));
      }
    }
    out.sort_unstable_by_key(|(at, _, _)| (at.y, at.z, at.x));
    out
  }

  /// The rock of the moles in `chunk`, without the cells that the town draws
  /// in it.
  fn moles_in(
    &self,
    chunk: ChunkPos,
    plan: &TownPlan,
    paint: &TownPaint<'_>,
  ) -> Vec<Laid> {
    let centre = self.harbour.centre();
    let mut out = Vec::new();
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        let column = chunk.block(lx, centre.y, lz);
        let (x, z) = (column.x - centre.x, column.z - centre.z);
        let Some((foot, top)) = mole_layers(x, z) else {
          continue;
        };
        for y in foot..=top {
          let cell = [x, y, z];
          if let Some(role) = plan.role(cell).filter(|_| !plan.draws(cell)) {
            out.push((self.at(cell), paint.state(cell, role), None));
          }
        }
      }
    }
    out
  }

  /// The box of a lot, or `None` for the last one, that of the ways, which
  /// go cell by cell.
  ///
  /// # Panics
  ///
  /// When there is no such lot.
  pub fn lot(&self, lot: usize) -> Option<CellBox> {
    assert!(lot < HarbourTown::LOTS, "the town has no lot {lot}");
    let [low, high] = *LOT_BOXES.get(lot)?;
    let at = |cell: [i32; 3]| {
      let BlockPos { x, y, z } = self.at(cell);
      [x, y, z]
    };
    Some(CellBox::new(at(low), at(high)))
  }

  /// The lot that the cell belongs to: that whose box holds it, or else the
  /// last one.
  pub fn lot_of(&self, cell: BlockPos) -> usize {
    (0..LOT_BOXES.len())
      .find(|&lot| self.lot(lot).is_some_and(|area| area.contains(cell)))
      .unwrap_or(LOT_BOXES.len())
  }

  /// Where the feet of one come down who lands on the cloth: its middle.
  pub fn cloth(&self) -> BlockPos {
    self.at(CLOTH)
  }

  /// Where one arrives through a gate that leads to the harbour, and the yaw
  /// with which he looks to the south: before the gate home in its place
  /// `place`, from 0 to 2.
  ///
  /// # Panics
  ///
  /// When there is no such place.
  pub fn arrival(&self, place: usize) -> (BlockPos, f32) {
    let [x, z] = GATES[place];
    (self.at([x, GROUND + 1, z + ARRIVES]), SOUTH)
  }

  /// All cells of a gate in its place `place`, from 0 to 2, with its portal
  /// cells: of the one that leads home, or of the old one. The ground of its
  /// court is among them.
  ///
  /// # Panics
  ///
  /// When there is no such place, and for the gate to the harbour, which
  /// stands on the stage.
  pub fn gate(
    &self,
    gate: EndGate,
    place: usize,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId)> {
    let cells = match gate {
      EndGate::Home => gate_home(GATES[place]),
      EndGate::Old => gate_old(OLD_GATES[place]),
      EndGate::Harbour => {
        panic!("the gate to the harbour stands on the stage")
      }
    };
    let paint = TownPaint::new(c);
    cells
      .into_iter()
      .map(|(cell, role)| (self.at(cell), paint.state(cell, role)))
      .collect()
  }

  /// The bell at the south quay.
  pub fn bell(&self) -> BlockPos {
    self.at(BELL)
  }

  /// The cell in the middle of the lamp of the lighthouse.
  pub fn light(&self) -> BlockPos {
    self.at(LIGHT)
  }

  /// The 57 lamps that wait for the death of the dragon, in the order in
  /// which they come on: the great light first, from its middle outward, and
  /// then the others by their distance from it.
  pub fn sleeping_lamps(&self) -> Vec<BlockPos> {
    let light = self.light();
    let mut out: Vec<BlockPos> = TownPlan::get()
      .cells()
      .iter()
      .filter(|(_, role)| *role == TownRole::Lamp)
      .map(|(cell, _)| self.at(*cell))
      .collect();
    out.sort_by_key(|at| (at.distance_sq(light), at.y, at.z, at.x));
    out
  }

  /// The candle of the twelfth stone.
  pub fn twelfth_candle(&self) -> BlockPos {
    self.at(TWELFTH)
  }

  /// The lectern with the log.
  pub fn log(&self) -> BlockPos {
    self.at(LOG)
  }

  /// The place of the Dragon Egg, on the southern post round the cloth.
  pub fn egg(&self) -> BlockPos {
    self.at(EGG)
  }

  /// Writes the part that lies in `chunk`, a chunk of new land that has its
  /// part of `HarbourPlan`.
  pub(crate) fn write(&self, chunk: &mut Chunk, c: &Content) {
    let pos: ChunkPos = chunk.pos;
    for (at, state, _) in self.cells_in(pos, c) {
      let lx = u8::try_from(at.x - pos.min_block_x())
        .expect("a cell of the chunk has a local x");
      let lz = u8::try_from(at.z - pos.min_block_z())
        .expect("a cell of the chunk has a local z");
      chunk.set_raw(lx, at.y, lz, state, c);
    }
  }

  /// Records what the containers in the centre chunk of `region` hold, for
  /// the session to fill.
  ///
  /// Only where the container stands: land that was generated before there
  /// was a town and is decorated now gets it from the session, with its
  /// stocks.
  pub(crate) fn record_stocks(&self, region: &mut ChunkRegion) {
    if !self.chunks().contains(region.center()) {
      return;
    }
    let content = region.content();
    let paint = TownPaint::new(content);
    for (stock, cell) in STOCKS {
      let at = self.at(cell);
      let role = TownPlan::get().role(cell);
      let Some(role) = role.filter(|_| at.chunk() == region.center()) else {
        continue;
      };
      let kind = |state: BlockStateId| content.blocks.kind_of(state);
      if kind(paint.state(cell, role)) == kind(region.block(at)) {
        region.push_pending_chest(at, ChestLoot::Ship(stock));
      }
    }
  }

  /// The world cell of a cell of the plan.
  fn at(&self, [x, y, z]: [i32; 3]) -> BlockPos {
    self.harbour.centre().add(x, y - GROUND, z)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
